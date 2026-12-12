//! Computing on shared inputs without proving anything.
//!
//! The parties evaluate a function's circuit on their components of its inputs and end with
//! their components of its result. What becomes of the result is the caller's choice: it
//! stays shared as an input of a later proof or evaluation, or its components are handed to
//! whoever may know it and put together with [`open`].
//!
//! Nobody learns anything along the way if at most `threshold` parties pool what they see
//! and all parties follow the steps. A party that sends other bits than its own can make
//! the result that of another computation on the same secrets, and what such a result
//! tells whoever opens it has not been examined. A proof made afterwards about the opened
//! result is what shows it to be the right one.

use zeroize::Zeroizing;

use super::access::{Access, Structure};
use super::netlist::Netlist;
use super::{admit, agree, joint_salt, on_shares, own_randomness, Party, Traffic, SALT_PART};
use crate::circuit::{Bit, Function};
use crate::xof::{Domain, Xof};
use crate::{transcript, Error};

/// One party's components of some bits, one entry per bit.
pub type Components = Zeroizing<Vec<u64>>;

/// Every party's components of the function's output bits, in the order of the parties.
///
/// The parties are those of [`super::prove`]: `inputs` holds a party's components of the
/// function's secret inputs, and `entropy` is fresh.
pub fn evaluate<F: Function>(
    access: Access,
    function: &F,
    parties: &[Party],
) -> Result<(Vec<Components>, Traffic), Error> {
    let structure = Structure::new(access)?;
    let (netlist, outputs) = Netlist::record_function(function).ok_or(Error::Rejected)?;
    admit(&structure, parties, netlist.shape.secrets)?;
    let statement = transcript::function(&netlist.shape, outputs.len(), &function.statement());
    let mut traffic = Traffic::default();

    // A session of its own for every evaluation: what the parties put into the components
    // of a product must not repeat.
    let secrets = own_randomness(parties, &statement, SALT_PART);
    let session = joint_salt(&statement, &secrets, 64);
    traffic.rounds += 1;
    traffic.public_bytes += (structure.parties * SALT_PART) as u64;

    let evaluations = on_shares(&structure, &netlist, parties, &session, &mut traffic);
    let committed: Vec<_> = evaluations
        .iter()
        .map(|evaluation| evaluation.committed(&netlist))
        .collect();
    agree(&structure, parties, &committed, &session, &mut traffic)?;
    let shares = evaluations
        .iter()
        .zip(&structure.held)
        .map(|(evaluation, held)| {
            let own = outputs.iter().map(|bit| match bit {
                // A public one is shared as a negation is: in the first component.
                Bit::Const(value) => u64::from(*value) & held,
                Bit::Var(wire) => evaluation.wire(*wire),
            });
            Zeroizing::new(own.collect())
        })
        .collect();
    Ok((shares, traffic))
}

/// The bits that all parties' components of them add up to. `shares` has one entry per
/// party, in the order of the parties.
///
/// `Disagreement` means that two holders of a component gave different values for it: the
/// bits are not known, and neither is which of the two is wrong.
pub fn open(access: Access, shares: &[impl AsRef<[u64]>]) -> Result<Vec<bool>, Error> {
    let structure = Structure::new(access)?;
    let bits = shares.first().map_or(0, |share| share.as_ref().len());
    let fits = shares.len() == structure.parties
        && shares.iter().zip(&structure.held).all(|(share, held)| {
            let share = share.as_ref();
            share.len() == bits && share.iter().all(|components| components & !held == 0)
        });
    if !fits {
        return Err(Error::Access);
    }
    (0..bits)
        .map(|bit| {
            let all = shares
                .iter()
                .fold(0u64, |all, share| all | share.as_ref()[bit]);
            let agreed = shares
                .iter()
                .zip(&structure.held)
                .all(|(share, held)| share.as_ref()[bit] == all & held);
            if !agreed {
                return Err(Error::Disagreement);
            }
            Ok(all.count_ones() & 1 == 1)
        })
        .collect()
}

/// One party's components of `bits` bits that nobody knows and nobody handed out: every
/// component comes from the key its holders share, so the bits are hidden from any
/// `threshold` parties just as the keys are. `keys` is the party's entry of [`super::keys`].
///
/// The same keys and label give the same bits again. A value that is to be new needs a
/// label that was not used before.
pub fn derive(keys: &[Option<[u8; 32]>], label: &[u8], bits: usize) -> Result<Components, Error> {
    if keys.len() > 64 {
        return Err(Error::Access);
    }
    let mut out = Zeroizing::new(vec![0u64; bits]);
    let mut stream = Zeroizing::new(vec![0u8; bits.div_ceil(8)]);
    for (component, key) in keys.iter().enumerate() {
        let Some(key) = key else { continue };
        Xof::new(Domain::Derived)
            .absorb(key)
            .absorb_u64(component as u64)
            .absorb_u64(bits as u64)
            .absorb_u64(label.len() as u64)
            .absorb(label)
            .fill(&mut stream);
        for (bit, components) in out.iter_mut().enumerate() {
            *components |= u64::from(stream[bit / 8] >> (bit % 8) & 1) << component;
        }
    }
    Ok(out)
}
