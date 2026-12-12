//! Functions evaluated on shares against the same functions evaluated on the values.

use rand_core::RngCore;
use sha2::{Digest, Sha512};

use super::tests::{dealt_bits, rng, ACCESSES, SEVEN};
use super::{derive, evaluate, function_inputs, keys, open, prove, Access, Party};
use crate::circuit::{Bit, Circuit, Core, Function};
use crate::gadgets::{bytes, sha512::sha512};
use crate::tests::{pairs, Arithmetic, Preimage};
use crate::{verify_joint, Error, Level};

/// The SHA-512 digest of a secret message of `len` bytes, and one public bit after it.
struct Digested {
    len: usize,
}

impl Function for Digested {
    type Input = Vec<u8>;
    fn statement(&self) -> Vec<u8> {
        (self.len as u64).to_le_bytes().to_vec()
    }
    fn synthesize<C: Core>(
        &self,
        circuit: &mut Circuit<C>,
        input: Option<&Vec<u8>>,
    ) -> Vec<Bit<C::Wire>> {
        let message = bytes::secret(circuit, self.len, input.map(Vec::as_slice));
        let mut out: Vec<_> = sha512(circuit, &message).into_iter().flatten().collect();
        out.push(Bit::Const(true));
        out
    }
}

fn packed(bits: &[bool]) -> Vec<u8> {
    bits.chunks(8)
        .map(|byte| {
            byte.iter()
                .rev()
                .fold(0, |byte, bit| byte << 1 | u8::from(*bit))
        })
        .collect()
}

#[test]
fn a_function_on_shares_gives_what_it_gives_on_the_values() {
    let function = Arithmetic {
        pattern: vec![0x80, 0x01, 0xff, 0x00, 0x5a, 0xa5, 0x10, 0x08],
    };
    for (access, pair) in ACCESSES.into_iter().cycle().zip(pairs(11)) {
        let bits = function_inputs(&function, &pair).unwrap();
        let parties = dealt_bits(access, &bits, b"arithmetic");
        let (shares, traffic) = evaluate(access, &function, &parties).unwrap();
        assert_eq!(
            open(access, &shares).unwrap(),
            function.expected(pair),
            "{access:?} {pair:?}"
        );
        assert_eq!(
            crate::evaluate(&function, &pair).unwrap(),
            function.expected(pair)
        );
        // The parties agree on the session, exchange once per layer of products, and
        // compare what they hold; nothing but the session is said in public.
        assert!(traffic.rounds > 3 && traffic.private_bytes > 0);
        assert_eq!(traffic.public_bytes, 32 * access.parties as u64);
    }
}

#[test]
fn a_digest_of_a_shared_message_is_the_digest_of_the_message() {
    let function = Digested { len: 200 };
    let message: Vec<u8> = (0..200).map(|i| (i * 89 + 3) as u8).collect();
    let bits = function_inputs(&function, &message).unwrap();
    let parties = dealt_bits(SEVEN, &bits, b"digest");
    let (shares, _) = evaluate(SEVEN, &function, &parties).unwrap();
    let opened = open(SEVEN, &shares).unwrap();
    assert_eq!(packed(&opened[..512]), Sha512::digest(&message).to_vec());
    assert!(opened[512], "the public bit");
    // No single party's components are the result.
    for share in &shares {
        let own: Vec<bool> = share.iter().map(|c| c.count_ones() & 1 == 1).collect();
        assert_ne!(own[..512], opened[..512]);
    }
}

/// Parties with keys from a dealer and inputs that nobody dealt.
fn with_derived_inputs(label: &[u8], bits: usize) -> Vec<Party> {
    let mut rng = rng(b"derived");
    keys(SEVEN, &mut rng)
        .unwrap()
        .into_iter()
        .map(|keys| {
            let mut entropy = [0u8; 64];
            rng.fill_bytes(&mut entropy);
            Party {
                inputs: derive(&keys, label, bits).unwrap().to_vec(),
                keys,
                entropy,
            }
        })
        .collect()
}

#[test]
fn a_value_nobody_dealt_is_digested_and_proved_about() {
    let parties = with_derived_inputs(b"a key", 512);
    let function = Digested { len: 64 };
    let (shares, _) = evaluate(SEVEN, &function, &parties).unwrap();
    let digest: [u8; 64] = packed(&open(SEVEN, &shares).unwrap()[..512])
        .try_into()
        .unwrap();

    // The test puts the value together to look at it; the parties never do.
    let inputs: Vec<&[u64]> = parties.iter().map(|party| &party.inputs[..]).collect();
    let value = packed(&open(SEVEN, &inputs).unwrap());
    assert_eq!(Sha512::digest(&value)[..], digest[..]);
    let other = with_derived_inputs(b"another key", 512);
    let inputs: Vec<&[u64]> = other.iter().map(|party| &party.inputs[..]).collect();
    assert_ne!(packed(&open(SEVEN, &inputs).unwrap()), value);
    // Every component is drawn from its own key: no two are the same stream.
    let first: Vec<u64> = (0..21).map(|c| value_of(&parties, c)).collect();
    let distinct: std::collections::BTreeSet<_> = first.iter().collect();
    assert_eq!(distinct.len(), 21);

    // The same shares prove knowledge of what the digest is of.
    let relation = Preimage { len: 64, digest };
    let (proof, _) = prove(Level::L192, SEVEN, &relation, &parties).unwrap();
    verify_joint(Level::L192, SEVEN.provers(), &relation, &proof).unwrap();
}

/// The first 64 bits of a component, as its first holder has them.
fn value_of(parties: &[Party], component: usize) -> u64 {
    let holder = parties
        .iter()
        .find(|party| party.keys[component].is_some())
        .unwrap();
    holder.inputs[..64]
        .iter()
        .rev()
        .fold(0, |value, held| value << 1 | (held >> component & 1))
}

#[test]
fn bits_are_opened_only_from_components_that_fit() {
    let access = Access {
        parties: 5,
        threshold: 2,
    };
    let function = Arithmetic {
        pattern: vec![0; 8],
    };
    let bits = function_inputs(&function, &(77, 5)).unwrap();
    let parties = dealt_bits(access, &bits, b"open");
    let (shares, _) = evaluate(access, &function, &parties).unwrap();
    let shares: Vec<Vec<u64>> = shares.iter().map(|share| share.to_vec()).collect();
    assert_eq!(open(access, &shares).unwrap(), function.expected((77, 5)));

    // One holder gives another value for a component it holds.
    let mut changed = shares.clone();
    changed[3][100] ^= 1 << held_by(access, 3).trailing_zeros();
    assert_eq!(open(access, &changed), Err(Error::Disagreement));
    // A component nobody of its holders gave, a missing party, a shorter list.
    let mut foreign = shares.clone();
    foreign[0][7] |= !held_by(access, 0) & 0x3ff;
    assert_eq!(open(access, &foreign), Err(Error::Access));
    assert_eq!(open(access, &shares[..4]), Err(Error::Access));
    let mut short = shares.clone();
    short[2].pop();
    assert_eq!(open(access, &short), Err(Error::Access));
}

/// The components a party holds, read off shares of a bit that a dealer made.
fn held_by(access: Access, party: usize) -> u64 {
    let parties = dealt_bits(access, &[true; 64], b"held");
    parties[party]
        .inputs
        .iter()
        .fold(0, |held, components| held | components)
}

#[test]
fn what_cannot_be_evaluated_is_refused() {
    let function = Arithmetic {
        pattern: vec![0; 8],
    };
    let bits = function_inputs(&function, &(3, 4)).unwrap();
    let mut parties = dealt_bits(SEVEN, &bits, b"refused");
    let short = Arithmetic {
        pattern: vec![0; 7],
    };
    assert_eq!(
        evaluate(SEVEN, &short, &parties).err(),
        Some(Error::Rejected)
    );
    parties[2].inputs.truncate(100);
    assert_eq!(
        evaluate(SEVEN, &function, &parties).err(),
        Some(Error::MissingWitness)
    );
    parties.truncate(6);
    assert_eq!(
        evaluate(SEVEN, &function, &parties).err(),
        Some(Error::Access)
    );

    // A holder whose components of the inputs differ from the other holders' is noticed
    // before anyone is given a result.
    let mut parties = dealt_bits(SEVEN, &bits, b"refused");
    let held = parties[5]
        .inputs
        .iter()
        .fold(0, |held, components| held | components);
    parties[5].inputs[9] ^= 1 << held.trailing_zeros();
    assert_eq!(
        evaluate(SEVEN, &function, &parties).err(),
        Some(Error::Disagreement)
    );
}
