use arbitrary_int::prelude::*;
use arbitrary_int::u40;

use super::*;

#[must_use]
pub fn extract_bits(bin: u40, r: BitRange) -> u40
{
    assert!(r.hi() >= r.low() && r.hi() < 40, "Error: Invalid bit range {} downto {}", r.hi(), r.low());
    let width = r.hi() - r.low() + 1;
    let mask = u64::MAX >> (64 - width);
    u40::masked_new((bin.value() >> r.low()) & mask)
}

#[must_use]
pub fn extract_bits_u64(bin: u64, r: BitRange) -> u64
{
    assert!(r.hi() >= r.low() && r.hi() < 64, "Error: Invalid bit range {} downto {}", r.hi(), r.low());
    let width = r.hi() - r.low() + 1;
    let mask = u64::MAX >> (64 - width);
    (bin >> r.low()) & mask
}

#[must_use]
pub fn insert_bits(bin: u40, field: u64, r: BitRange) -> u40
{
    assert!(r.hi() >= r.low() && r.hi() < 40, "Error: Invalid bit range {} downto {}", r.hi(), r.low());
    let width = r.hi() - r.low() + 1;
    assert!(width == 64 || field >> width == 0, "Error: Field {field} does not fit in {width} bits");
    let mask = u40::new((u64::MAX >> (64 - width)) << r.low());
    (bin & !mask) | u40::new(field << r.low())
}

//Maps a floating point literal to a fixed point.
pub fn float_to_fixed(x: f64, frac: i32) -> u64
{
    let ret = u40::masked_new((f64::abs(x) * 2.0_f64.powi(frac)).round() as u64);
    if x < 0.0
    {
        return ret.value().wrapping_neg() & MASK_40;
    }
    dbg!(ret.value());
    ret.value() as i64 as u64
}

pub fn float_to_fixed_u40(x: f64, frac: i32) -> u40
{
    let ret = u40::masked_new((f64::abs(x) * 2.0_f64.powi(frac)).round() as u64);
    if x < 0.0
    {
        return u40::masked_new(ret.value().wrapping_neg() & MASK_40);
    }
    u40::masked_new(ret.value() as i64 as u64)
}
//pub fn sign_extend_40(raw: u64) -> i64
//{
//    (raw << 24).cast_signed() >> 24
//}
//
pub fn sign_extend_short(raw: u64) -> i64
{
    ((raw << 46) as i64) >> 46
}

pub fn sign_extend_long(raw: u64) -> i64
{
    ((raw << 41) as i64) >> 41
}

fn u40_to_i64(a: u40) -> i64
{
    i40::masked_new(a.value()).value() as i64
}

pub struct Bits(u40);

//pub fn to_i40(x: u40) -> i40
//{
//    i40::masked_new(x.value() as i64)
//}

//pub fn signed_to_u40_form(x: i64) -> u40
//{
//    u40::masked_new(x)
//}
