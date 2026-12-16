//! Per-party distributed execution of `zkfmi_voleith::shared` over an authenticated
//! peer [`Channel`].
//!
//! Unlike the single-process helper [`super::prove`], each party runs independently
//! holding ONLY its own [`Party`] secret shares and exchanges ONLY protocol messages
//! over [`Channel::broadcast`] and [`Channel::exchange_private`]. The assembled proof
//! is verified by [`crate::verify_joint`] identically to the single-process protocol.

use zeroize::Zeroizing;

use super::access::{Access, Points, Structure};
use super::bits::Evaluation;
use super::check::{self, CheckCore};
use super::committer::Committer;
use super::function::Components;
use super::netlist::Netlist;
use super::{Party, Traffic, SALT_PART};
use crate::circuit::{Bit, Circuit, Function, Relation};
use crate::field::Gf;
use crate::layout::Layout;
use crate::vole::xor_into;
use crate::xof::{Domain, Xof};
use crate::{consistency, transcript, Error, Level};

/// Round-based authenticated peer transport for one party (`self_index`) in a
/// distributed joint evaluation / proving session.
///
/// Implementations MUST provide confidential, mutually authenticated pairwise
/// delivery for [`Self::exchange_private`] and authenticated all-to-all delivery
/// for [`Self::broadcast`].
pub trait Channel {
    /// Broadcast `payload` from this party to all parties and return every party's
    /// payload in party-index order (`0..parties`).
    fn broadcast(&mut self, round_label: &str, payload: &[u8]) -> Result<Vec<Vec<u8>>, Error>;

    /// Send private payloads to individual peers (`outgoing[dst] == Some(bytes)` only
    /// for peers receiving a message from this party) and receive `incoming[src]`
    /// (`Some(bytes)` for every peer that sent a message to this party).
    fn exchange_private(
        &mut self,
        round_label: &str,
        outgoing: &[Option<Vec<u8>>],
    ) -> Result<Vec<Option<Vec<u8>>>, Error>;
}

fn admit_one(
    structure: &Structure,
    index: usize,
    party: &Party,
    secrets: usize,
) -> Result<(), Error> {
    if index >= structure.parties {
        return Err(Error::Access);
    }
    let held = structure.held[index];
    let fits = party.keys.len() == structure.sets.len()
        && party
            .keys
            .iter()
            .enumerate()
            .all(|(component, key)| key.is_some() == (held >> component & 1 == 1))
        && party
            .inputs
            .iter()
            .all(|components| components & !held == 0);
    if !fits {
        return Err(Error::Access);
    }
    if party.inputs.len() != secrets {
        return Err(Error::MissingWitness);
    }
    Ok(())
}

fn own_randomness_one(
    index: usize,
    party: &Party,
    statement: &[u8; 64],
    len: usize,
) -> Zeroizing<Vec<u8>> {
    let mut secret = Zeroizing::new(vec![0u8; len]);
    party
        .inputs
        .iter()
        .fold(
            Xof::new(Domain::PartySeeds)
                .absorb(&party.entropy)
                .absorb(statement)
                .absorb_u64(index as u64),
            |xof, components| xof.absorb_u64(*components),
        )
        .fill(&mut secret);
    secret
}

fn joint_salt_from_parts(
    statement: &[u8; 64],
    parts: &[Vec<u8>],
    len: usize,
) -> Result<Vec<u8>, Error> {
    if parts.iter().any(|p| p.len() != SALT_PART) {
        return Err(Error::Disagreement);
    }
    let mut salt = vec![0u8; len];
    parts
        .iter()
        .fold(
            Xof::new(Domain::JointSalt).absorb(statement),
            |xof, part| xof.absorb(part),
        )
        .fill(&mut salt);
    Ok(salt)
}

fn on_shares_one<C: Channel>(
    structure: &Structure,
    netlist: &Netlist,
    index: usize,
    party: &Party,
    session: &[u8],
    channel: &mut C,
    traffic: &mut Traffic,
) -> Result<Evaluation, Error> {
    let mut evaluation = Evaluation::new(netlist, index, &party.keys, session);
    let count = structure.parties;
    let my_open = structure.open[index];
    for round in 0..netlist.rounds() {
        if round > 0 {
            let opened = evaluation.multiply(structure, netlist, round);
            let mut outgoing = vec![None; count];
            for (dst, slot) in outgoing.iter_mut().enumerate() {
                if dst != index && (structure.held[dst] >> my_open & 1 == 1) {
                    *slot = Some(opened.clone());
                    traffic.private_bytes += opened.len() as u64;
                }
            }
            let incoming = channel.exchange_private(&format!("mul-{round}"), &outgoing)?;
            if incoming.len() != count {
                return Err(Error::Disagreement);
            }
            let mut received: Vec<Option<&[u8]>> = Vec::with_capacity(count);
            for (dealer, slot) in incoming.iter().enumerate() {
                let holds = structure.held[index] >> structure.open[dealer] & 1 == 1;
                if dealer == index {
                    received.push(holds.then_some(opened.as_slice()));
                } else if holds {
                    let bytes = slot.as_deref().ok_or(Error::Disagreement)?;
                    if bytes.len() != opened.len() {
                        return Err(Error::Disagreement);
                    }
                    received.push(Some(bytes));
                } else {
                    received.push(None);
                }
            }
            evaluation.absorb(structure, netlist, round, &received);
            traffic.rounds += 1;
        }
        evaluation.linear(structure, netlist, round, &party.inputs);
    }
    Ok(evaluation)
}

fn agree_one<C: Channel>(
    structure: &Structure,
    index: usize,
    party: &Party,
    components: &[u64],
    session: &[u8],
    channel: &mut C,
    traffic: &mut Traffic,
) -> Result<(), Error> {
    let count = structure.parties;
    let my_codes = check::agreement(&party.keys, components, session);
    let mut outgoing = vec![None; count];
    for (dst, slot) in outgoing.iter_mut().enumerate() {
        if dst == index {
            continue;
        }
        let shared_mask = structure.held[index] & structure.held[dst];
        if shared_mask != 0 {
            let mut buf = Vec::new();
            for (comp, code) in my_codes.iter().enumerate() {
                if shared_mask >> comp & 1 == 1 {
                    let digest = code.as_ref().ok_or(Error::Access)?;
                    buf.extend_from_slice(digest);
                }
            }
            traffic.private_bytes += buf.len() as u64;
            *slot = Some(buf);
        }
    }
    let incoming = channel.exchange_private("agree", &outgoing)?;
    if incoming.len() != count {
        return Err(Error::Disagreement);
    }
    for (src, slot) in incoming.iter().enumerate() {
        if src == index {
            continue;
        }
        let shared_mask = structure.held[index] & structure.held[src];
        if shared_mask == 0 {
            continue;
        }
        let bytes = slot.as_deref().ok_or(Error::Disagreement)?;
        let expected_count = shared_mask.count_ones() as usize;
        if bytes.len() != expected_count * 64 {
            return Err(Error::Disagreement);
        }
        let mut cursor = 0usize;
        for (comp, code) in my_codes.iter().enumerate() {
            if shared_mask >> comp & 1 == 1 {
                let mine = code.as_ref().ok_or(Error::Access)?;
                if &bytes[cursor..cursor + 64] != mine {
                    return Err(Error::Disagreement);
                }
                cursor += 64;
            }
        }
    }
    traffic.rounds += 1;
    Ok(())
}

/// Distributed per-party evaluation of a shared [`Function`] over [`Channel`].
pub fn evaluate_party<F: Function, C: Channel>(
    access: Access,
    index: usize,
    function: &F,
    party: &Party,
    channel: &mut C,
) -> Result<(Components, Traffic), Error> {
    let structure = Structure::new(access)?;
    let (netlist, outputs) = Netlist::record_function(function).ok_or(Error::Rejected)?;
    admit_one(&structure, index, party, netlist.shape.secrets)?;
    let statement = transcript::function(&netlist.shape, outputs.len(), &function.statement());
    let mut traffic = Traffic::default();

    let own_secret = own_randomness_one(index, party, &statement, SALT_PART);
    let salt_parts = channel.broadcast("eval-salt", &own_secret[..SALT_PART])?;
    if salt_parts.len() != structure.parties {
        return Err(Error::Disagreement);
    }
    let session = joint_salt_from_parts(&statement, &salt_parts, 64)?;
    traffic.rounds += 1;
    traffic.public_bytes += SALT_PART as u64;

    let evaluation = on_shares_one(
        &structure,
        &netlist,
        index,
        party,
        &session,
        channel,
        &mut traffic,
    )?;
    let committed = evaluation.committed(&netlist);
    agree_one(
        &structure,
        index,
        party,
        &committed,
        &session,
        channel,
        &mut traffic,
    )?;
    let held = structure.held[index];
    let own = outputs
        .iter()
        .map(|bit| match bit {
            Bit::Const(value) => u64::from(*value) & held,
            Bit::Var(wire) => evaluation.wire(*wire),
        })
        .collect();
    Ok((Zeroizing::new(own), traffic))
}

/// Distributed per-party joint proof generation over [`Channel`].
/// Every honest party arrives at the exact same proof, verified by [`crate::verify_joint`].
pub fn prove_party<R: Relation, C: Channel>(
    level: Level,
    access: Access,
    index: usize,
    relation: &R,
    party: &Party,
    channel: &mut C,
) -> Result<(Vec<u8>, Traffic), Error> {
    let made = match level {
        Level::L128 => run_party::<2, R, C>(access, index, relation, party, channel)?,
        Level::L192 => run_party::<3, R, C>(access, index, relation, party, channel)?,
        Level::L256 => run_party::<4, R, C>(access, index, relation, party, channel)?,
    };
    crate::verify_joint(level, access.provers(), relation, &made.0)
        .map_err(|_| Error::Unsatisfied)?;
    Ok(made)
}

fn run_party<const N: usize, R: Relation, C: Channel>(
    access: Access,
    index: usize,
    relation: &R,
    party: &Party,
    channel: &mut C,
) -> Result<(Vec<u8>, Traffic), Error> {
    let structure = Structure::new(access)?;
    let points = Points::<N>::new(&structure);
    let netlist = Netlist::record(relation).ok_or(Error::Rejected)?;
    let shape = netlist.shape;
    let (count, threshold) = (structure.parties, structure.threshold);
    let prover_count = access.provers();
    admit_one(&structure, index, party, shape.secrets)?;
    let layout = Layout::new(N, shape.committed(), prover_count);
    let statement = transcript::statement::<N>(&shape, &relation.statement());
    let mut traffic = Traffic::default();
    let elem_bytes = 8 * N;

    // Round 1: joint salt
    let own_len = SALT_PART + layout.repetitions() * layout.seed() + 64;
    let own_secret = own_randomness_one(index, party, &statement, own_len);
    let salt_parts = channel.broadcast("prove-salt", &own_secret[..SALT_PART])?;
    if salt_parts.len() != count {
        return Err(Error::Disagreement);
    }
    let salt = joint_salt_from_parts(&statement, &salt_parts, layout.commitment())?;
    traffic.rounds += 1;
    traffic.public_bytes += SALT_PART as u64;

    // Round 2 + 3: distributed circuit evaluation on shares + component agreement
    let evaluation = on_shares_one(
        &structure,
        &netlist,
        index,
        party,
        &salt,
        channel,
        &mut traffic,
    )?;
    let own_components = evaluation.committed(&netlist);
    agree_one(
        &structure,
        index,
        party,
        &own_components,
        &salt,
        channel,
        &mut traffic,
    )?;

    // Round 4: provers commit correlations (public digests + corrections) and send private tag shares.
    let my_prover: Option<Committer<N>> = (index < prover_count).then(|| {
        Committer::commit(
            &layout,
            &salt,
            index,
            &own_secret[SALT_PART..],
            shape.committed(),
            threshold,
        )
    });
    let digest_len = 64 * layout.repetitions();
    let corr_len = (layout.repetitions() - 1) * layout.position_bytes();
    let mut pub_commit = Vec::new();
    if let Some(prover) = &my_prover {
        for d in prover.correlation.digests() {
            pub_commit.extend_from_slice(d);
        }
        pub_commit.extend_from_slice(&prover.correlation.corrections());
    }
    let all_commits = channel.broadcast("commit", &pub_commit)?;
    if all_commits.len() != count {
        return Err(Error::Disagreement);
    }
    let mut all_digests: Vec<[u8; 64]> = Vec::with_capacity(prover_count * layout.repetitions());
    let mut corrections = vec![0u8; corr_len];
    for (p, payload) in all_commits.iter().enumerate() {
        if p < prover_count {
            if payload.len() != digest_len + corr_len {
                return Err(Error::Disagreement);
            }
            for chunk in payload[..digest_len].chunks_exact(64) {
                let mut d = [0u8; 64];
                d.copy_from_slice(chunk);
                all_digests.push(d);
            }
            xor_into(&mut corrections, &payload[digest_len..]);
        } else if !payload.is_empty() {
            return Err(Error::Disagreement);
        }
    }
    let commitment = transcript::commitment(all_digests.iter());

    let tag_count = shape.committed() + 1;
    let tag_msg_len = tag_count * elem_bytes;
    let mut own_tags = Zeroizing::new(vec![Gf::<N>::ZERO; tag_count]);
    let mut outgoing_tags = vec![None; count];
    if let Some(prover) = &my_prover {
        prover.add_shares(index, &mut own_tags);
        for (dst, slot) in outgoing_tags.iter_mut().enumerate() {
            if dst == index {
                continue;
            }
            let mut dst_shares = Zeroizing::new(vec![Gf::<N>::ZERO; tag_count]);
            prover.add_shares(dst, &mut dst_shares);
            let mut bytes = Vec::with_capacity(tag_msg_len);
            for g in dst_shares.iter() {
                bytes.extend_from_slice(&g.to_bytes());
            }
            traffic.private_bytes += bytes.len() as u64;
            *slot = Some(bytes);
        }
    }
    let incoming_tags = channel.exchange_private("tag-shares", &outgoing_tags)?;
    if incoming_tags.len() != count {
        return Err(Error::Disagreement);
    }
    for (src, slot) in incoming_tags.iter().enumerate() {
        if src < prover_count && src != index {
            let bytes = slot.as_deref().ok_or(Error::Disagreement)?;
            if bytes.len() != tag_msg_len {
                return Err(Error::Disagreement);
            }
            for (dst_tag, chunk) in own_tags.iter_mut().zip(bytes.chunks_exact(elem_bytes)) {
                *dst_tag ^= Gf::<N>::from_bytes(chunk);
            }
        }
    }
    traffic.rounds += 1;
    traffic.public_bytes += pub_commit.len() as u64;
    let challenge_1 = transcript::challenge_1(&statement, &commitment, &corrections, &salt);

    // Round 5: consistency hash + masked witness
    let img_len = layout.image();
    let rows_count = 8 * img_len;
    let rows_bytes_len = rows_count * elem_bytes;
    let masked_len = layout.witness_bytes();
    let mut own_c1 = Vec::new();
    if let Some(prover) = &my_prover {
        let (own_image, own_rows) =
            consistency::hash::<N>(&challenge_1, &prover.tags, Some(prover.correlation.u()));
        let own_masked = prover.masked(&layout, &own_components, structure.owned[index]);
        own_c1.reserve(img_len + rows_bytes_len + masked_len);
        own_c1.extend_from_slice(&own_image);
        for r in own_rows {
            own_c1.extend_from_slice(&r.to_bytes());
        }
        own_c1.extend_from_slice(&own_masked);
    }
    let all_c1 = channel.broadcast("consistency", &own_c1)?;
    if all_c1.len() != count {
        return Err(Error::Disagreement);
    }
    let mut image = vec![0u8; img_len];
    let mut rows = vec![Gf::<N>::ZERO; rows_count];
    let mut masked = vec![0u8; masked_len];
    for (p, payload) in all_c1.iter().enumerate() {
        if p < prover_count {
            if payload.len() != img_len + rows_bytes_len + masked_len {
                return Err(Error::Disagreement);
            }
            xor_into(&mut image, &payload[..img_len]);
            for (row, chunk) in rows
                .iter_mut()
                .zip(payload[img_len..img_len + rows_bytes_len].chunks_exact(elem_bytes))
            {
                *row ^= Gf::<N>::from_bytes(chunk);
            }
            xor_into(&mut masked, &payload[img_len + rows_bytes_len..]);
        } else if !payload.is_empty() {
            return Err(Error::Disagreement);
        }
    }
    traffic.rounds += 1;
    traffic.public_bytes += own_c1.len() as u64;
    let challenge_2 =
        transcript::challenge_2(&challenge_1, &image, &consistency::digest(&rows), &masked);

    // Round 6: polynomial degree check
    let own_combined = check::combine(&challenge_2, &own_tags).to_bytes();
    let all_combined_bytes = channel.broadcast("poly-check", &own_combined)?;
    if all_combined_bytes.len() != count || all_combined_bytes.iter().any(|b| b.len() != elem_bytes)
    {
        return Err(Error::Disagreement);
    }
    let combined: Vec<Gf<N>> = all_combined_bytes
        .iter()
        .map(|b| Gf::<N>::from_bytes(b))
        .collect();
    if !points.on_one_polynomial(&combined) {
        return Err(Error::Disagreement);
    }
    traffic.rounds += 1;
    traffic.public_bytes += own_combined.len() as u64;

    // Round 7: gate-check coefficients
    let mut circuit = Circuit::new(CheckCore::new(
        &points.weights[index],
        &own_components,
        &own_tags[..shape.committed()],
        &challenge_2,
    ));
    relation.synthesize(&mut circuit, None);
    let (own_constant, own_linear) = circuit
        .finish()
        .0
        .finish(shape.committed())
        .ok_or(Error::Inconsistent)?;
    let zero = check::zero_shares::<N>(&structure, index, &party.keys, &challenge_2);
    let mask = my_prover
        .as_ref()
        .map_or((Gf::ZERO, Gf::ZERO), |prover| prover.masks(&layout));
    let my_c = (points.at_zero[index] * own_constant) ^ zero.0 ^ mask.0;
    let my_l = (points.at_zero[index] * own_linear) ^ zero.1 ^ mask.1;
    let mut own_coeff = Vec::with_capacity(2 * elem_bytes);
    own_coeff.extend_from_slice(&my_c.to_bytes());
    own_coeff.extend_from_slice(&my_l.to_bytes());
    let all_coeffs = channel.broadcast("gate-check", &own_coeff)?;
    if all_coeffs.len() != count || all_coeffs.iter().any(|b| b.len() != 2 * elem_bytes) {
        return Err(Error::Disagreement);
    }
    let (mut constant, mut linear) = (Gf::<N>::ZERO, Gf::<N>::ZERO);
    for payload in &all_coeffs {
        constant ^= Gf::<N>::from_bytes(&payload[..elem_bytes]);
        linear ^= Gf::<N>::from_bytes(&payload[elem_bytes..]);
    }
    traffic.rounds += 1;
    traffic.public_bytes += own_coeff.len() as u64;

    // Round 8: provers open their trees
    let challenge_3 = transcript::challenge_3::<N>(&challenge_2, constant, linear);
    let open_len = layout.repetitions() * layout.opening();
    let mut own_open = Vec::new();
    if let Some(prover) = &my_prover {
        own_open.reserve(open_len);
        prover
            .correlation
            .open(&layout, &challenge_3, &mut own_open);
    }
    let all_opens = channel.broadcast("open", &own_open)?;
    if all_opens.len() != count {
        return Err(Error::Disagreement);
    }
    let mut proof = Vec::with_capacity(layout.proof_len());
    proof.extend_from_slice(&salt);
    proof.extend_from_slice(&corrections);
    proof.extend_from_slice(&image);
    proof.extend_from_slice(&masked);
    proof.extend_from_slice(&linear.to_bytes());
    for (p, payload) in all_opens.iter().enumerate() {
        if p < prover_count {
            if payload.len() != open_len {
                return Err(Error::Disagreement);
            }
            proof.extend_from_slice(payload);
        } else if !payload.is_empty() {
            return Err(Error::Disagreement);
        }
    }
    proof.extend_from_slice(&challenge_3);
    traffic.rounds += 1;
    traffic.public_bytes += own_open.len() as u64;
    if proof.len() != layout.proof_len() {
        return Err(Error::Inconsistent);
    }
    Ok((proof, traffic))
}
