//! Post-quantum zero-knowledge proof relations over salted SHA-512 [`HashCommitment`]s,
//! backed by [`zkfmi_voleith`] (VOLE-in-the-head + QuickSilver over SHAKE256).
//!
//! All relations bind the exact [`DeploymentCryptoPolicy`] bytes inside the SHA-512
//! commitment preimage and require [`PqcMode::On`] via `require_proof_security`.

use crate::{
    commitment::{HashCommitment, HashOpening, HASH_COMMITMENT_BYTES, OPENING_SALT_BYTES},
    error::{CryptoError, Result},
    mode::{DeploymentCryptoPolicy, ProofSecurity},
    suite::{Suite, SuiteId},
    traits::ProofVerifier,
};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;
use zkfmi_voleith::{
    circuit::{Bit, Circuit, Core, Relation},
    gadgets::{
        arith,
        bytes::{self, Byte},
        sha512::sha512,
    },
    Level,
};

#[cfg(test)]
#[path = "pqc_proof_tests.rs"]
mod tests;

/// Default post-quantum soundness level (192-bit tags / seeds over SHAKE256).
pub const DEFAULT_PQC_PROOF_LEVEL: Level = Level::L192;

const COMMITMENT_DOMAIN: &[u8] = b"ZKFMI:SALTED-COMMITMENT:SHA512:v1";
const MAX_EQUALITY_BYTES: usize = 1024;
const MAX_BALANCE_TERMS: usize = 64;

/// A secret 64-bit unsigned amount together with its commitment salt.
pub struct AmountOpening {
    value: u64,
    opening: HashOpening,
}

impl AmountOpening {
    pub fn new(value: u64, opening: HashOpening) -> Self {
        Self { value, opening }
    }

    pub fn generate(value: u64) -> Result<Self> {
        Ok(Self {
            value,
            opening: HashOpening::generate()?,
        })
    }

    pub fn value(&self) -> u64 {
        self.value
    }

    pub fn opening(&self) -> &HashOpening {
        &self.opening
    }

    pub fn commit(
        &self,
        policy: &DeploymentCryptoPolicy,
        object_context: &[u8; 32],
    ) -> Result<HashCommitment> {
        HashCommitment::commit(
            policy,
            object_context,
            &self.value.to_be_bytes(),
            &self.opening,
        )
    }
}

/// Public commitment entry (context + 64-byte SHA-512 digest) for serialization.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommittedValue {
    pub object_context: [u8; 32],
    pub commitment: Vec<u8>,
}

impl CommittedValue {
    pub fn new(object_context: [u8; 32], commitment: HashCommitment) -> Self {
        Self {
            object_context,
            commitment: commitment.0.to_vec(),
        }
    }

    pub fn hash_commitment(&self) -> Result<HashCommitment> {
        if self.object_context == [0; 32] {
            return Err(CryptoError::InvalidEncoding);
        }
        let arr: [u8; HASH_COMMITMENT_BYTES] = self
            .commitment
            .as_slice()
            .try_into()
            .map_err(|_| CryptoError::InvalidEncoding)?;
        Ok(HashCommitment(arr))
    }
}

fn map_vole_err(err: zkfmi_voleith::Error) -> CryptoError {
    match err {
        zkfmi_voleith::Error::Entropy => CryptoError::Randomness,
        zkfmi_voleith::Error::MissingWitness | zkfmi_voleith::Error::Unsatisfied => {
            CryptoError::InvalidProof
        }
        zkfmi_voleith::Error::Malformed { .. }
        | zkfmi_voleith::Error::Inconsistent
        | zkfmi_voleith::Error::Access
        | zkfmi_voleith::Error::Disagreement => CryptoError::InvalidEncoding,
        zkfmi_voleith::Error::Rejected => CryptoError::InvalidProof,
    }
}

/// Synthesize a `HashCommitment` check inside a VOLE-in-the-head Boolean circuit.
/// Returns the secret value bytes as circuit wires.
fn constrain_hash_commitment<C: Core>(
    circuit: &mut Circuit<C>,
    policy_bytes: &[u8],
    object_context: &[u8; 32],
    expected_commitment: &[u8; HASH_COMMITMENT_BYTES],
    value_len: usize,
    secret_value: Option<&[u8]>,
    secret_salt: Option<&[u8; OPENING_SALT_BYTES]>,
) -> Vec<Byte<C::Wire>> {
    let value_wires = bytes::secret(circuit, value_len, secret_value);
    let salt_wires = bytes::secret(
        circuit,
        OPENING_SALT_BYTES,
        secret_salt.map(|s| s.as_slice()),
    );

    let mut preimage = Vec::with_capacity(
        COMMITMENT_DOMAIN.len() + policy_bytes.len() + 32 + 8 + value_len + OPENING_SALT_BYTES,
    );
    preimage.extend(bytes::constant(COMMITMENT_DOMAIN));
    preimage.extend(bytes::constant(policy_bytes));
    preimage.extend(bytes::constant(object_context));
    preimage.extend(bytes::constant(&(value_len as u64).to_be_bytes()));
    preimage.extend_from_slice(&value_wires);
    preimage.extend_from_slice(&salt_wires);

    let digest = sha512(circuit, &preimage);
    let expected_wires = bytes::constant(expected_commitment);
    bytes::assert_equal(circuit, &digest, &expected_wires);
    value_wires
}

fn constrain_amount<C: Core>(
    circuit: &mut Circuit<C>,
    policy_bytes: &[u8],
    object_context: &[u8; 32],
    expected_commitment: &[u8; HASH_COMMITMENT_BYTES],
    witness: Option<&AmountOpening>,
) -> Vec<Bit<C::Wire>> {
    let value_be = witness.map(|w| w.value.to_be_bytes());
    let salt = witness.map(|w| w.opening.secret_bytes());
    let value_wires = constrain_hash_commitment(
        circuit,
        policy_bytes,
        object_context,
        expected_commitment,
        8,
        value_be.as_ref().map(|b| b.as_slice()),
        salt,
    );
    arith::from_be_bytes(&value_wires)
}

// ---------------------------------------------------------------------------
// 1. Range Proof: 0 <= value < 2^bit_width with HashCommitment opening
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RangeStatement {
    pub policy: DeploymentCryptoPolicy,
    pub target: CommittedValue,
    pub bit_width: u8,
}

impl RangeStatement {
    fn validate(&self) -> Result<(Vec<u8>, HashCommitment)> {
        self.policy
            .require_proof_security(ProofSecurity::PostQuantum)?;
        if self.bit_width == 0 || self.bit_width > 64 {
            return Err(CryptoError::InvalidEncoding);
        }
        let policy_bytes = self.policy.encode()?;
        let comm = self.target.hash_commitment()?;
        Ok((policy_bytes, comm))
    }
}

struct RangeRelation {
    policy_bytes: Vec<u8>,
    object_context: [u8; 32],
    commitment: [u8; HASH_COMMITMENT_BYTES],
    bit_width: usize,
}

impl Relation for RangeRelation {
    type Witness = AmountOpening;

    fn statement(&self) -> Vec<u8> {
        let mut out = b"ZKFMI:VOLEITH:RANGE:v1".to_vec();
        out.extend_from_slice(&(self.policy_bytes.len() as u32).to_be_bytes());
        out.extend_from_slice(&self.policy_bytes);
        out.extend_from_slice(&self.object_context);
        out.extend_from_slice(&self.commitment);
        out.push(self.bit_width as u8);
        out
    }

    fn synthesize<C: Core>(&self, circuit: &mut Circuit<C>, witness: Option<&Self::Witness>) {
        let bits = constrain_amount(
            circuit,
            &self.policy_bytes,
            &self.object_context,
            &self.commitment,
            witness,
        );
        for bit in bits.iter().skip(self.bit_width) {
            circuit.assert_zero(*bit);
        }
    }
}

pub fn prove_range(
    level: Level,
    statement: &RangeStatement,
    witness: &AmountOpening,
) -> Result<Vec<u8>> {
    let (policy_bytes, comm) = statement.validate()?;
    let rel = RangeRelation {
        policy_bytes,
        object_context: statement.target.object_context,
        commitment: comm.0,
        bit_width: usize::from(statement.bit_width),
    };
    zkfmi_voleith::prove(level, &rel, witness).map_err(map_vole_err)
}

pub fn verify_range(level: Level, statement: &RangeStatement, proof: &[u8]) -> Result<()> {
    let (policy_bytes, comm) = statement.validate()?;
    let rel = RangeRelation {
        policy_bytes,
        object_context: statement.target.object_context,
        commitment: comm.0,
        bit_width: usize::from(statement.bit_width),
    };
    zkfmi_voleith::verify(level, &rel, proof).map_err(map_vole_err)
}

// ---------------------------------------------------------------------------
// 2. Difference Proof: before - delta == after (with before >= delta, no borrow)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DifferenceStatement {
    pub policy: DeploymentCryptoPolicy,
    pub before: CommittedValue,
    pub delta: CommittedValue,
    pub after: CommittedValue,
}

pub struct DifferenceWitness {
    pub before: AmountOpening,
    pub delta: AmountOpening,
    pub after: AmountOpening,
}

impl DifferenceStatement {
    fn validate(&self) -> Result<(Vec<u8>, HashCommitment, HashCommitment, HashCommitment)> {
        self.policy
            .require_proof_security(ProofSecurity::PostQuantum)?;
        let policy_bytes = self.policy.encode()?;
        let before = self.before.hash_commitment()?;
        let delta = self.delta.hash_commitment()?;
        let after = self.after.hash_commitment()?;
        Ok((policy_bytes, before, delta, after))
    }
}

struct DifferenceRelation {
    policy_bytes: Vec<u8>,
    before_ctx: [u8; 32],
    before_comm: [u8; HASH_COMMITMENT_BYTES],
    delta_ctx: [u8; 32],
    delta_comm: [u8; HASH_COMMITMENT_BYTES],
    after_ctx: [u8; 32],
    after_comm: [u8; HASH_COMMITMENT_BYTES],
}

impl Relation for DifferenceRelation {
    type Witness = DifferenceWitness;

    fn statement(&self) -> Vec<u8> {
        let mut out = b"ZKFMI:VOLEITH:DIFFERENCE:v1".to_vec();
        out.extend_from_slice(&(self.policy_bytes.len() as u32).to_be_bytes());
        out.extend_from_slice(&self.policy_bytes);
        out.extend_from_slice(&self.before_ctx);
        out.extend_from_slice(&self.before_comm);
        out.extend_from_slice(&self.delta_ctx);
        out.extend_from_slice(&self.delta_comm);
        out.extend_from_slice(&self.after_ctx);
        out.extend_from_slice(&self.after_comm);
        out
    }

    fn synthesize<C: Core>(&self, circuit: &mut Circuit<C>, witness: Option<&Self::Witness>) {
        let before_bits = constrain_amount(
            circuit,
            &self.policy_bytes,
            &self.before_ctx,
            &self.before_comm,
            witness.map(|w| &w.before),
        );
        let delta_bits = constrain_amount(
            circuit,
            &self.policy_bytes,
            &self.delta_ctx,
            &self.delta_comm,
            witness.map(|w| &w.delta),
        );
        let after_bits = constrain_amount(
            circuit,
            &self.policy_bytes,
            &self.after_ctx,
            &self.after_comm,
            witness.map(|w| &w.after),
        );
        let (diff, borrow) = arith::sub(circuit, &before_bits, &delta_bits);
        circuit.assert_zero(borrow);
        arith::assert_equal(circuit, &diff, &after_bits);
    }
}

pub fn prove_difference(
    level: Level,
    statement: &DifferenceStatement,
    witness: &DifferenceWitness,
) -> Result<Vec<u8>> {
    let (policy_bytes, before, delta, after) = statement.validate()?;
    let rel = DifferenceRelation {
        policy_bytes,
        before_ctx: statement.before.object_context,
        before_comm: before.0,
        delta_ctx: statement.delta.object_context,
        delta_comm: delta.0,
        after_ctx: statement.after.object_context,
        after_comm: after.0,
    };
    zkfmi_voleith::prove(level, &rel, witness).map_err(map_vole_err)
}

pub fn verify_difference(
    level: Level,
    statement: &DifferenceStatement,
    proof: &[u8],
) -> Result<()> {
    let (policy_bytes, before, delta, after) = statement.validate()?;
    let rel = DifferenceRelation {
        policy_bytes,
        before_ctx: statement.before.object_context,
        before_comm: before.0,
        delta_ctx: statement.delta.object_context,
        delta_comm: delta.0,
        after_ctx: statement.after.object_context,
        after_comm: after.0,
    };
    zkfmi_voleith::verify(level, &rel, proof).map_err(map_vole_err)
}

// ---------------------------------------------------------------------------
// 3. Balance Conservation Proof: sum(inputs) == sum(outputs)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BalanceStatement {
    pub policy: DeploymentCryptoPolicy,
    pub inputs: Vec<CommittedValue>,
    pub outputs: Vec<CommittedValue>,
}

pub struct BalanceWitness {
    pub inputs: Vec<AmountOpening>,
    pub outputs: Vec<AmountOpening>,
}

struct BalanceRelation {
    policy_bytes: Vec<u8>,
    inputs: Vec<([u8; 32], [u8; HASH_COMMITMENT_BYTES])>,
    outputs: Vec<([u8; 32], [u8; HASH_COMMITMENT_BYTES])>,
}

impl BalanceStatement {
    fn to_relation(&self) -> Result<BalanceRelation> {
        self.policy
            .require_proof_security(ProofSecurity::PostQuantum)?;
        if self.inputs.is_empty()
            || self.outputs.is_empty()
            || self.inputs.len() > MAX_BALANCE_TERMS
            || self.outputs.len() > MAX_BALANCE_TERMS
        {
            return Err(CryptoError::InvalidEncoding);
        }
        let policy_bytes = self.policy.encode()?;
        let inputs = self
            .inputs
            .iter()
            .map(|c| Ok((c.object_context, c.hash_commitment()?.0)))
            .collect::<Result<Vec<_>>>()?;
        let outputs = self
            .outputs
            .iter()
            .map(|c| Ok((c.object_context, c.hash_commitment()?.0)))
            .collect::<Result<Vec<_>>>()?;
        Ok(BalanceRelation {
            policy_bytes,
            inputs,
            outputs,
        })
    }
}

impl Relation for BalanceRelation {
    type Witness = BalanceWitness;

    fn statement(&self) -> Vec<u8> {
        let mut out = b"ZKFMI:VOLEITH:BALANCE:v1".to_vec();
        out.extend_from_slice(&(self.policy_bytes.len() as u32).to_be_bytes());
        out.extend_from_slice(&self.policy_bytes);
        out.extend_from_slice(&(self.inputs.len() as u32).to_be_bytes());
        for (ctx, comm) in &self.inputs {
            out.extend_from_slice(ctx);
            out.extend_from_slice(comm);
        }
        out.extend_from_slice(&(self.outputs.len() as u32).to_be_bytes());
        for (ctx, comm) in &self.outputs {
            out.extend_from_slice(ctx);
            out.extend_from_slice(comm);
        }
        out
    }

    fn synthesize<C: Core>(&self, circuit: &mut Circuit<C>, witness: Option<&Self::Witness>) {
        let mut in_terms = Vec::with_capacity(self.inputs.len());
        for (i, (ctx, comm)) in self.inputs.iter().enumerate() {
            let w = witness.and_then(|all| all.inputs.get(i));
            in_terms.push(constrain_amount(circuit, &self.policy_bytes, ctx, comm, w));
        }
        let mut out_terms = Vec::with_capacity(self.outputs.len());
        for (i, (ctx, comm)) in self.outputs.iter().enumerate() {
            let w = witness.and_then(|all| all.outputs.get(i));
            out_terms.push(constrain_amount(circuit, &self.policy_bytes, ctx, comm, w));
        }
        let in_sum = arith::sum(circuit, &in_terms);
        let out_sum = arith::sum(circuit, &out_terms);
        arith::assert_equal(circuit, &in_sum, &out_sum);
    }
}

pub fn prove_balance(
    level: Level,
    statement: &BalanceStatement,
    witness: &BalanceWitness,
) -> Result<Vec<u8>> {
    if witness.inputs.len() != statement.inputs.len()
        || witness.outputs.len() != statement.outputs.len()
    {
        return Err(CryptoError::InvalidEncoding);
    }
    let rel = statement.to_relation()?;
    zkfmi_voleith::prove(level, &rel, witness).map_err(map_vole_err)
}

pub fn verify_balance(level: Level, statement: &BalanceStatement, proof: &[u8]) -> Result<()> {
    let rel = statement.to_relation()?;
    zkfmi_voleith::verify(level, &rel, proof).map_err(map_vole_err)
}

// ---------------------------------------------------------------------------
// 4. Secret Equality Proof: two commitments open to the exact same secret bytes
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EqualityStatement {
    pub policy: DeploymentCryptoPolicy,
    pub left: CommittedValue,
    pub right: CommittedValue,
    pub value_len: u32,
}

pub struct EqualityWitness {
    value: Zeroizing<Vec<u8>>,
    left_opening: HashOpening,
    right_opening: HashOpening,
}

impl EqualityWitness {
    pub fn new(value: Vec<u8>, left_opening: HashOpening, right_opening: HashOpening) -> Self {
        Self {
            value: Zeroizing::new(value),
            left_opening,
            right_opening,
        }
    }
}

struct EqualityRelation {
    policy_bytes: Vec<u8>,
    left_ctx: [u8; 32],
    left_comm: [u8; HASH_COMMITMENT_BYTES],
    right_ctx: [u8; 32],
    right_comm: [u8; HASH_COMMITMENT_BYTES],
    value_len: usize,
}

impl EqualityStatement {
    fn to_relation(&self) -> Result<EqualityRelation> {
        self.policy
            .require_proof_security(ProofSecurity::PostQuantum)?;
        let value_len =
            usize::try_from(self.value_len).map_err(|_| CryptoError::InvalidEncoding)?;
        if value_len == 0 || value_len > MAX_EQUALITY_BYTES {
            return Err(CryptoError::InvalidEncoding);
        }
        Ok(EqualityRelation {
            policy_bytes: self.policy.encode()?,
            left_ctx: self.left.object_context,
            left_comm: self.left.hash_commitment()?.0,
            right_ctx: self.right.object_context,
            right_comm: self.right.hash_commitment()?.0,
            value_len,
        })
    }
}

impl Relation for EqualityRelation {
    type Witness = EqualityWitness;

    fn statement(&self) -> Vec<u8> {
        let mut out = b"ZKFMI:VOLEITH:EQUALITY:v1".to_vec();
        out.extend_from_slice(&(self.policy_bytes.len() as u32).to_be_bytes());
        out.extend_from_slice(&self.policy_bytes);
        out.extend_from_slice(&self.left_ctx);
        out.extend_from_slice(&self.left_comm);
        out.extend_from_slice(&self.right_ctx);
        out.extend_from_slice(&self.right_comm);
        out.extend_from_slice(&(self.value_len as u32).to_be_bytes());
        out
    }

    fn synthesize<C: Core>(&self, circuit: &mut Circuit<C>, witness: Option<&Self::Witness>) {
        let left_val = constrain_hash_commitment(
            circuit,
            &self.policy_bytes,
            &self.left_ctx,
            &self.left_comm,
            self.value_len,
            witness.map(|w| w.value.as_slice()),
            witness.map(|w| w.left_opening.secret_bytes()),
        );
        let right_val = constrain_hash_commitment(
            circuit,
            &self.policy_bytes,
            &self.right_ctx,
            &self.right_comm,
            self.value_len,
            witness.map(|w| w.value.as_slice()),
            witness.map(|w| w.right_opening.secret_bytes()),
        );
        for (l, r) in left_val.iter().zip(&right_val) {
            for bit in 0..8 {
                circuit.assert_equal(l[bit], r[bit]);
            }
        }
    }
}

pub fn prove_equality(
    level: Level,
    statement: &EqualityStatement,
    witness: &EqualityWitness,
) -> Result<Vec<u8>> {
    if witness.value.len() != statement.value_len as usize {
        return Err(CryptoError::InvalidEncoding);
    }
    let rel = statement.to_relation()?;
    zkfmi_voleith::prove(level, &rel, witness).map_err(map_vole_err)
}

pub fn verify_equality(level: Level, statement: &EqualityStatement, proof: &[u8]) -> Result<()> {
    let rel = statement.to_relation()?;
    zkfmi_voleith::verify(level, &rel, proof).map_err(map_vole_err)
}

// ---------------------------------------------------------------------------
// 5. Generic ProofVerifier adapter registered on CryptoProvider
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PqcStatement {
    Range(RangeStatement),
    Difference(DifferenceStatement),
    Balance(BalanceStatement),
    Equality(EqualityStatement),
}

impl PqcStatement {
    pub fn encode(&self) -> Result<Vec<u8>> {
        serde_json::to_vec(self).map_err(|_| CryptoError::InvalidEncoding)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        serde_json::from_slice(bytes).map_err(|_| CryptoError::InvalidEncoding)
    }
}

pub struct VoleIthProofVerifier {
    level: Level,
}

impl Default for VoleIthProofVerifier {
    fn default() -> Self {
        Self {
            level: DEFAULT_PQC_PROOF_LEVEL,
        }
    }
}

impl VoleIthProofVerifier {
    pub fn with_level(level: Level) -> Self {
        Self { level }
    }
}

impl ProofVerifier for VoleIthProofVerifier {
    fn suite(&self) -> Suite {
        Suite::new(SuiteId::VoleIthShake256V1)
    }

    fn verify_proof(&self, statement: &[u8], proof: &[u8]) -> Result<()> {
        match PqcStatement::decode(statement)? {
            PqcStatement::Range(s) => verify_range(self.level, &s, proof),
            PqcStatement::Difference(s) => verify_difference(self.level, &s, proof),
            PqcStatement::Balance(s) => verify_balance(self.level, &s, proof),
            PqcStatement::Equality(s) => verify_equality(self.level, &s, proof),
        }
    }
}
