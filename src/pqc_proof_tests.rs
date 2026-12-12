use super::*;
use crate::{
    backend::Provider,
    mode::PqcMode,
    suite::{Suite, SuiteId, Version},
    traits::CryptoProvider,
};

fn pqc_on_policy() -> DeploymentCryptoPolicy {
    DeploymentCryptoPolicy {
        version: Version::V1,
        deployment_id: "zkfmi-pqc-test".to_owned(),
        mode: PqcMode::On,
    }
}

fn pqc_off_policy() -> DeploymentCryptoPolicy {
    DeploymentCryptoPolicy {
        version: Version::V1,
        deployment_id: "zkfmi-pqc-test".to_owned(),
        mode: PqcMode::Off,
    }
}

#[test]
fn range_proof_verifies_and_rejects_out_of_range_or_tampered() {
    let policy = pqc_on_policy();
    let ctx = [0x11; 32];
    let witness = AmountOpening::generate(42).unwrap();
    let comm = witness.commit(&policy, &ctx).unwrap();
    let stmt = RangeStatement {
        policy: policy.clone(),
        target: CommittedValue::new(ctx, comm),
        bit_width: 8,
    };

    let proof = prove_range(Level::L128, &stmt, &witness).unwrap();
    verify_range(Level::L128, &stmt, &proof).unwrap();

    // Flipping a bit in the proof must fail verification.
    let mut bad_proof = proof.clone();
    bad_proof[0] ^= 0x01;
    assert!(verify_range(Level::L128, &stmt, &bad_proof).is_err());

    // Binding to a different context must fail verification.
    let mut wrong_stmt = stmt.clone();
    wrong_stmt.target.object_context = [0x12; 32];
    assert!(verify_range(Level::L128, &wrong_stmt, &proof).is_err());

    // Value >= 2^bit_width must fail proving.
    let over = AmountOpening::generate(256).unwrap();
    let over_stmt = RangeStatement {
        policy: policy.clone(),
        target: CommittedValue::new(ctx, over.commit(&policy, &ctx).unwrap()),
        bit_width: 8,
    };
    assert!(prove_range(Level::L128, &over_stmt, &over).is_err());

    // PqcMode::Off must be refused by require_proof_security.
    let off_stmt = RangeStatement {
        policy: pqc_off_policy(),
        target: CommittedValue::new(ctx, comm),
        bit_width: 8,
    };
    assert!(verify_range(Level::L128, &off_stmt, &proof).is_err());
}

#[test]
fn difference_proof_checks_exact_subtraction_without_borrow() {
    let policy = pqc_on_policy();
    let (c_before, c_delta, c_after) = ([0x21; 32], [0x22; 32], [0x23; 32]);
    let w_before = AmountOpening::generate(100).unwrap();
    let w_delta = AmountOpening::generate(37).unwrap();
    let w_after = AmountOpening::generate(63).unwrap();

    let stmt = DifferenceStatement {
        policy: policy.clone(),
        before: CommittedValue::new(c_before, w_before.commit(&policy, &c_before).unwrap()),
        delta: CommittedValue::new(c_delta, w_delta.commit(&policy, &c_delta).unwrap()),
        after: CommittedValue::new(c_after, w_after.commit(&policy, &c_after).unwrap()),
    };
    let witness = DifferenceWitness {
        before: w_before,
        delta: w_delta,
        after: w_after,
    };

    let proof = prove_difference(Level::L128, &stmt, &witness).unwrap();
    verify_difference(Level::L128, &stmt, &proof).unwrap();

    // Underflow (before < delta) must fail proving.
    let u_before = AmountOpening::generate(10).unwrap();
    let u_delta = AmountOpening::generate(11).unwrap();
    let u_after = AmountOpening::generate(u64::MAX).unwrap();
    let bad_stmt = DifferenceStatement {
        policy: policy.clone(),
        before: CommittedValue::new(c_before, u_before.commit(&policy, &c_before).unwrap()),
        delta: CommittedValue::new(c_delta, u_delta.commit(&policy, &c_delta).unwrap()),
        after: CommittedValue::new(c_after, u_after.commit(&policy, &c_after).unwrap()),
    };
    let bad_witness = DifferenceWitness {
        before: u_before,
        delta: u_delta,
        after: u_after,
    };
    assert!(prove_difference(Level::L128, &bad_stmt, &bad_witness).is_err());
}

#[test]
fn balance_and_equality_proofs_work_through_provider_registry() {
    let policy = pqc_on_policy();
    let in1 = AmountOpening::generate(70).unwrap();
    let in2 = AmountOpening::generate(30).unwrap();
    let out1 = AmountOpening::generate(64).unwrap();
    let out2 = AmountOpening::generate(36).unwrap();

    let bal_stmt = BalanceStatement {
        policy: policy.clone(),
        inputs: vec![
            CommittedValue::new([0x31; 32], in1.commit(&policy, &[0x31; 32]).unwrap()),
            CommittedValue::new([0x32; 32], in2.commit(&policy, &[0x32; 32]).unwrap()),
        ],
        outputs: vec![
            CommittedValue::new([0x33; 32], out1.commit(&policy, &[0x33; 32]).unwrap()),
            CommittedValue::new([0x34; 32], out2.commit(&policy, &[0x34; 32]).unwrap()),
        ],
    };
    let bal_proof = prove_balance(
        DEFAULT_PQC_PROOF_LEVEL,
        &bal_stmt,
        &BalanceWitness {
            inputs: vec![in1, in2],
            outputs: vec![out1, out2],
        },
    )
    .unwrap();

    let provider = Provider::rustcrypto().unwrap();
    let verifier = provider
        .proof_verifier(Suite::new(SuiteId::VoleIthShake256V1))
        .unwrap();
    let encoded_bal = PqcStatement::Balance(bal_stmt).encode().unwrap();
    verifier.verify_proof(&encoded_bal, &bal_proof).unwrap();

    // Equality proof across two distinct contexts.
    let secret_payload = b"subject-identity-payload-v1".to_vec();
    let o_left = HashOpening::generate().unwrap();
    let o_right = HashOpening::generate().unwrap();
    let c_left = HashCommitment::commit(&policy, &[0x41; 32], &secret_payload, &o_left).unwrap();
    let c_right = HashCommitment::commit(&policy, &[0x42; 32], &secret_payload, &o_right).unwrap();
    let eq_stmt = EqualityStatement {
        policy,
        left: CommittedValue::new([0x41; 32], c_left),
        right: CommittedValue::new([0x42; 32], c_right),
        value_len: secret_payload.len() as u32,
    };
    let eq_proof = prove_equality(
        DEFAULT_PQC_PROOF_LEVEL,
        &eq_stmt,
        &EqualityWitness::new(secret_payload, o_left, o_right),
    )
    .unwrap();
    let encoded_eq = PqcStatement::Equality(eq_stmt).encode().unwrap();
    verifier.verify_proof(&encoded_eq, &eq_proof).unwrap();
}
