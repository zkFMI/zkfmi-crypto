//! Unsigned integers as bit vectors, least-significant bit first.

use crate::circuit::{Bit, Circuit, Core};
use crate::gadgets::bytes::Byte;

/// The bits of a number given as big-endian bytes.
pub fn from_be_bytes<W: Copy>(bytes: &[Byte<W>]) -> Vec<Bit<W>> {
    bytes.iter().rev().flatten().copied().collect()
}

pub fn constant<W: Copy>(value: u128, width: usize) -> Vec<Bit<W>> {
    (0..width)
        .map(|bit| Bit::Const(bit < 128 && value >> bit & 1 == 1))
        .collect()
}

/// The number as big-endian bytes; the most significant byte is filled up with zeros.
pub fn to_be_bytes<W: Copy>(bits: &[Bit<W>]) -> Vec<Byte<W>> {
    bits.chunks(8)
        .rev()
        .map(|chunk| std::array::from_fn(|bit| at(chunk, bit)))
        .collect()
}

/// The bit at `index`, or zero above the number's most significant bit.
fn at<W: Copy>(bits: &[Bit<W>], index: usize) -> Bit<W> {
    bits.get(index).copied().unwrap_or(Bit::Const(false))
}

/// a + b without wrapping: the result is one bit longer than the longer operand.
fn add<C: Core>(
    circuit: &mut Circuit<C>,
    a: &[Bit<C::Wire>],
    b: &[Bit<C::Wire>],
) -> Vec<Bit<C::Wire>> {
    let width = a.len().max(b.len());
    let mut carry = Bit::Const(false);
    let mut out = Vec::with_capacity(width + 1);
    for index in 0..width {
        let (p, q) = (at(a, index), at(b, index));
        if matches!((p, q), (Bit::Const(false), Bit::Const(false))) {
            // Nothing to add at this position: the carry lands here and stops.
            out.push(carry);
            carry = Bit::Const(false);
            continue;
        }
        let x = circuit.xor(p, carry);
        let y = circuit.xor(q, carry);
        out.push(circuit.xor(x, q));
        let product = circuit.and(x, y);
        carry = circuit.xor(product, carry);
    }
    out.push(carry);
    out
}

/// The exact sum of the terms; no term and no partial sum is reduced.
pub fn sum<C: Core>(circuit: &mut Circuit<C>, terms: &[Vec<Bit<C::Wire>>]) -> Vec<Bit<C::Wire>> {
    terms
        .iter()
        .fold(Vec::new(), |total, term| add(circuit, &total, term))
}

/// a * b without wrapping: as many bits as both operands have together. One multiplication
/// gate per pair of bits and one per bit of every addition of a row.
pub fn mul<C: Core>(
    circuit: &mut Circuit<C>,
    a: &[Bit<C::Wire>],
    b: &[Bit<C::Wire>],
) -> Vec<Bit<C::Wire>> {
    let mut total = Vec::new();
    for (shift, by) in b.iter().enumerate() {
        let mut row = vec![Bit::Const(false); shift];
        for bit in a {
            row.push(circuit.and(*bit, *by));
        }
        // The sum so far is below 2^(a.len() + shift), and so is the row: the one bit more
        // that `add` returns holds the sum exactly, and after the last row the product.
        total = add(circuit, &total, &row);
    }
    total
}

/// a - b modulo two to the width of the wider operand, and whether b is the larger: the
/// borrow out of the most significant bit. A caller that needs a - b itself asserts that
/// the borrow is zero.
pub fn sub<C: Core>(
    circuit: &mut Circuit<C>,
    a: &[Bit<C::Wire>],
    b: &[Bit<C::Wire>],
) -> (Vec<Bit<C::Wire>>, Bit<C::Wire>) {
    let width = a.len().max(b.len());
    let mut borrow = Bit::Const(false);
    let mut out = Vec::with_capacity(width);
    for index in 0..width {
        let (p, q) = (at(a, index), at(b, index));
        let x = circuit.xor(p, borrow);
        let y = circuit.xor(q, borrow);
        out.push(circuit.xor(x, q));
        // majority(not a, b, borrow) = ((not a + borrow) * (b + borrow)) + borrow
        let lacking = circuit.not(x);
        let product = circuit.and(lacking, y);
        borrow = circuit.xor(product, borrow);
    }
    (out, borrow)
}

/// Asserts that two numbers are equal; the shorter one is extended with zeros.
pub fn assert_equal<C: Core>(circuit: &mut Circuit<C>, a: &[Bit<C::Wire>], b: &[Bit<C::Wire>]) {
    for index in 0..a.len().max(b.len()) {
        circuit.assert_equal(at(a, index), at(b, index));
    }
}
