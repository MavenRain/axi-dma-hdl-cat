//! IR building helpers for circuit construction.
//!
//! Each function takes an [`HdlGraphBuilder`], adds wires and
//! instructions, and returns the updated builder with the output
//! wire ID.  Pure functional pipeline: no mutation.

use hdl_cat_error::Error;
use hdl_cat_ir::{BinOp, HdlGraphBuilder, Op, WireId, WireTy};
use hdl_cat_kind::BitSeq;

/// Convert a `u64` value to an LSB-first [`BitSeq`] of the given width.
pub fn u64_to_bitseq(value: u64, width: u32) -> BitSeq {
    (0..width).map(|i| (value >> u64::from(i)) & 1 != 0).collect()
}

/// Create a zero-valued [`BitSeq`] of the given bit width.
pub fn zero_bitseq(width: usize) -> BitSeq {
    (0..width).map(|_| false).collect()
}

/// Add a constant N-bit value wire.
///
/// # Errors
///
/// Returns an error if the instruction cannot be added.
pub fn with_const(
    bld: HdlGraphBuilder,
    value: u64,
    width: u32,
) -> Result<(HdlGraphBuilder, WireId), Error> {
    let ty = WireTy::Bits(width);
    let bits = u64_to_bitseq(value, width);
    let (bld, out) = bld.with_wire(ty.clone());
    let bld = bld.with_instruction(Op::Const { bits, ty }, vec![], out)?;
    Ok((bld, out))
}

/// Add a constant 1-bit (boolean) value wire.
///
/// # Errors
///
/// Returns an error if the instruction cannot be added.
pub fn with_const_bit(
    bld: HdlGraphBuilder,
    value: bool,
) -> Result<(HdlGraphBuilder, WireId), Error> {
    let bits = BitSeq::from_iter([value]);
    let (bld, out) = bld.with_wire(WireTy::Bit);
    let bld = bld.with_instruction(Op::Const { bits, ty: WireTy::Bit }, vec![], out)?;
    Ok((bld, out))
}

/// Add a 2:1 multiplexer for N-bit values.
///
/// When `sel` is false, output is `false_arm`.
/// When `sel` is true, output is `true_arm`.
///
/// # Errors
///
/// Returns an error if the instruction cannot be added.
pub fn with_mux(
    bld: HdlGraphBuilder,
    sel: WireId,
    false_arm: WireId,
    true_arm: WireId,
    ty: WireTy,
) -> Result<(HdlGraphBuilder, WireId), Error> {
    let (bld, out) = bld.with_wire(ty);
    let bld = bld.with_instruction(Op::Mux, vec![sel, false_arm, true_arm], out)?;
    Ok((bld, out))
}

/// Add a bitwise equality comparison (produces a single bit).
///
/// # Errors
///
/// Returns an error if the instruction cannot be added.
pub fn with_eq(
    bld: HdlGraphBuilder,
    a: WireId,
    b: WireId,
) -> Result<(HdlGraphBuilder, WireId), Error> {
    let (bld, out) = bld.with_wire(WireTy::Bit);
    let bld = bld.with_instruction(Op::Bin(BinOp::Eq), vec![a, b], out)?;
    Ok((bld, out))
}

/// Add a bitwise AND of two single-bit wires.
///
/// # Errors
///
/// Returns an error if the instruction cannot be added.
pub fn with_and_bit(
    bld: HdlGraphBuilder,
    a: WireId,
    b: WireId,
) -> Result<(HdlGraphBuilder, WireId), Error> {
    let (bld, out) = bld.with_wire(WireTy::Bit);
    let bld = bld.with_instruction(Op::Bin(BinOp::And), vec![a, b], out)?;
    Ok((bld, out))
}

/// Add a bitwise OR of two single-bit wires.
///
/// # Errors
///
/// Returns an error if the instruction cannot be added.
pub fn with_or_bit(
    bld: HdlGraphBuilder,
    a: WireId,
    b: WireId,
) -> Result<(HdlGraphBuilder, WireId), Error> {
    let (bld, out) = bld.with_wire(WireTy::Bit);
    let bld = bld.with_instruction(Op::Bin(BinOp::Or), vec![a, b], out)?;
    Ok((bld, out))
}

/// Add a bitwise NOT of a single-bit wire.
///
/// # Errors
///
/// Returns an error if the instruction cannot be added.
pub fn with_not_bit(
    bld: HdlGraphBuilder,
    a: WireId,
) -> Result<(HdlGraphBuilder, WireId), Error> {
    let (bld, out) = bld.with_wire(WireTy::Bit);
    let bld = bld.with_instruction(Op::Not, vec![a], out)?;
    Ok((bld, out))
}

/// Add a bit-range slice of an N-bit bus.
///
/// Extracts bits `[lo..hi)` from the input.
///
/// # Errors
///
/// Returns an error if the instruction cannot be added.
pub fn with_slice(
    bld: HdlGraphBuilder,
    input: WireId,
    lo: u32,
    hi: u32,
) -> Result<(HdlGraphBuilder, WireId), Error> {
    let width = hi - lo;
    let ty = if width == 1 { WireTy::Bit } else { WireTy::Bits(width) };
    let (bld, out) = bld.with_wire(ty);
    let bld = bld.with_instruction(Op::Slice { lo, hi }, vec![input], out)?;
    Ok((bld, out))
}
