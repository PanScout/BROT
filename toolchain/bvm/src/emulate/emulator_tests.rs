use arbitrary_int::{i40, traits::Integer, u40};

use isa::types::TypeLabel::{Q23_16, SINT, UINT};
use isa::types::token_def::*;
use isa::types::{ImmTypeLabel, TypeLabel};
use test_case::test_case;

use crate::BvmFlags::Saturated;
use crate::{alu::shl, emulate::alu::*};

const MASK: u64 = (1 << 40) - 1;
const I40_MAX: i64 = (1 << 39) - 1;
const I40_MIN: i64 = -(1 << 39);
use super::*;

fn w(tag: TypeLabel, raw: u64) -> Word
{
    Word { tag, data: u40::masked_new(raw) }
}

fn i(tag: ImmTypeLabel, raw: u64) -> Imm
{
    Imm { datatype: tag, imm_val: ImmVal::Full(u40::masked_new(raw)) }
}

fn fp(x: f64, frac: i32) -> u64
{
    let ret = u40::masked_new((f64::abs(x) * 2.0_f64.powi(frac)).round() as u64);
    if x < 0.0
    {
        return ret.value().wrapping_neg() & MASK_40;
    }
    dbg!(ret.value());
    ret.value() as i64 as u64
}

#[test_case(TypeLabel::UINT, 2, 3 => 5 ; "uint basic")]
#[test_case(TypeLabel::UINT, MASK, 1 => MASK ; "uint saturates")]
#[test_case(TypeLabel::UMOD, MASK, 1 => 0 ; "umod wraps to zero")]
#[test_case(TypeLabel::UMOD, MASK, 2 => 1 ; "umod wraps to one")]
#[test_case(TypeLabel::UPACKED, 0x01_02_03_04_05, 0x01_01_01_01_01 => 0x02_03_04_05_06 ; "upacked basic lanes")]
#[test_case(TypeLabel::UPACKED, 0xFF_10_FF_00_80, 0x01_10_01_00_80 => 0xFF_20_FF_00_FF ; "upacked saturates per lane")]
#[test_case(TypeLabel::UPACKED, 0xFF, 0x01 => 0xFF ; "upacked no carry between lanes")]
#[test_case(TypeLabel::SPACKED, 0x05, 0xFD => 0x02 ; "spacked mixed signs")]
#[test_case(TypeLabel::SPACKED, 0x80_7F, 0xFF_01 => 0x80_7F ; "spacked saturates both directions")]
#[test_case(TypeLabel::SPACKED, 0xFF, 0x00 => 0xFF ; "spacked negative lane does not smear")]
fn add_raw(tag: TypeLabel, a: u64, b: u64) -> u64
{
    add(&w(tag, a), &w(tag, b)).unwrap().0.data.value()
}

#[test_case(TypeLabel::SINT, 5, -3 => 2 ; "sint positive result")]
#[test_case(TypeLabel::SINT, -5, 3 => -2 ; "sint negative result")]
#[test_case(TypeLabel::SINT, I40_MAX, 1 => I40_MAX ; "sint saturates high")]
#[test_case(TypeLabel::SINT, I40_MIN, -1 => I40_MIN ; "sint saturates low")]
#[test_case(TypeLabel::Q31_8, -7, 2 => -5 ; "q31_8 negative")]
#[test_case(TypeLabel::Q15_24, -7, 2 => -5 ; "q15_24 negative")]
#[test_case(TypeLabel::Q19_20, -7, 2 => -5 ; "q19_20 negative")]
#[test_case(TypeLabel::Q23_16, -7, 2 => -5 ; "q23_16 negative")]
#[test_case(TypeLabel::Q7_32, I40_MAX, 1 => I40_MAX ; "q7_32 saturates")]
#[test_case(TypeLabel::SMOD, I40_MAX, 1 => I40_MIN ; "smod wraps high to low")]
#[test_case(TypeLabel::SMOD, -4, -6 => -10 ; "smod negative inputs")]
#[test_case(TypeLabel::SMOD, -4, 6 => 2 ; "smod mixed inputs")]
#[test_case(TypeLabel::SMOD, 4, -6 => -2 ; "smod mixed inputs")]
fn add_signed(tag: TypeLabel, a: i64, b: i64) -> i64
{
    add(&w(tag, a as u64), &w(tag, b as u64)).unwrap().0.get_i40().value()
}

#[test_case(TypeLabel::UINT, 2, 3 => BvmFlags::Saturated(false) ; "uint add no sat flag")]
#[test_case(TypeLabel::UINT, MASK, 1 => BvmFlags::Saturated(true) ; "uint add sat flag")]
#[test_case(TypeLabel::UMOD, 2, 3 => BvmFlags::ModularWrap(false) ; "umod add no wrap flag")]
#[test_case(TypeLabel::UMOD, MASK, 1 => BvmFlags::ModularWrap(true) ; "umod add wrap flag")]
#[test_case(TypeLabel::UPACKED, 0xFF, 0x01 => BvmFlags::Null() ; "upacked add null flag")]
#[test_case(TypeLabel::SPACKED, 0x7F, 0x01 => BvmFlags::Null() ; "spacked add null flag")]
#[test_case(TypeLabel::SINT, 5, 3 => BvmFlags::Saturated(false) ; "sint add no sat flag")]
#[test_case(TypeLabel::SINT, I40_MAX as u64, 1 => BvmFlags::Saturated(true) ; "sint add sat high flag")]
#[test_case(TypeLabel::SINT, I40_MIN as u64, -1i64 as u64 => BvmFlags::Saturated(true) ; "sint add sat low flag")]
#[test_case(TypeLabel::SMOD, -4i64 as u64, 6 => BvmFlags::ModularWrap(false) ; "smod add no wrap flag")]
#[test_case(TypeLabel::SMOD, I40_MAX as u64, 1 => BvmFlags::ModularWrap(true) ; "smod add wrap flag")]
fn add_flags(tag: TypeLabel, a: u64, b: u64) -> BvmFlags
{
    add(&w(tag, a), &w(tag, b)).unwrap().1
}

#[test_case(TypeLabel::UMOD, 5, 4 => 1;"basic sub test")]
#[test_case(TypeLabel::UMOD, 0, 1 => MASK;"mod wrapping")]
#[test_case(TypeLabel::UINT, 0, 1 => 0;"uint saturating")]
#[test_case(TypeLabel::UINT, 5, 1 => 4;"uint basic")]
#[test_case(TypeLabel::SPACKED, 0x80_80_80_80_80, 0x01_01_01_01_01 => 0x80_80_80_80_80 ; "signed sub saturates at min")]
#[test_case(TypeLabel::SPACKED, 0x7F_7F_7F_7F_7F, 0xFF_FF_FF_FF_FF => 0x7F_7F_7F_7F_7F; "signed sub saturates at max")]
fn sub_unsigned(tag: TypeLabel, a: u64, b: u64) -> u64
{
    let w1 = w(tag, a);
    let w2 = w(tag, b);
    sub(&w1, &w2).unwrap().0.get_data().as_u64()
}

#[test_case(TypeLabel::SMOD, -10, -1 => -9;"smod basic")]
#[test_case(TypeLabel::SMOD, -1, 1 => -2;"smod mixed sign")]
#[test_case(TypeLabel::SMOD, (i40::MIN).value(), 1 => i40::MAX.value();"smod wraps bottom")]
#[test_case(TypeLabel::SINT, (i40::MIN).value(), 1 => i40::MIN.value();"sint satures bottom")]
#[test_case(TypeLabel::SINT, -24, 4 => -28;"sint basic")]

fn sub_signed(tag: TypeLabel, a: i64, b: i64) -> i64
{
    let w1 = w(tag, a as u64);
    let w2 = w(tag, b as u64);
    sub(&w1, &w2).unwrap().0.get_i40().as_i64()
}

#[test_case( TypeLabel::BOOL, 1 => 0; "bool case 1")]
#[test_case( TypeLabel::BOOL, 0 => 1; "bool case 0")]
fn not_test(tag: TypeLabel, a: u64) -> u64
{
    let w1 = w(tag, a);
    not(&w1).unwrap().0.data.value()
}

#[test_case(TypeLabel::BOOL, 1 => BvmFlags::Null() ; "bool not null flag 1")]
#[test_case(TypeLabel::BOOL, 0 => BvmFlags::Null() ; "bool not null flag 0")]
fn not_flags(tag: TypeLabel, a: u64) -> BvmFlags
{
    not(&w(tag, a)).unwrap().1
}

// ---------- error paths ----------
#[test_case(TypeLabel::UMOD ; "umod")]
#[test_case(TypeLabel::SPACKED ; "spacked")]
fn add_keeps_tag(tag: TypeLabel)
{
    assert_eq!(add(&w(tag, 1), &w(tag, 1)).unwrap().0.tag, tag);
}

#[test_case(TypeLabel::UINT, 0b1, 4 => 0b10000 ;"shl test basic")]
#[test_case(TypeLabel::UINT, 0b100, 4 => 0b01000000 ;"shl test basic 2")]
#[test_case(TypeLabel::UMOD, 0b100, 4 => 0b01000000 ;"shl test basic 3")]
#[test_case(TypeLabel::UINT, 0b1111, 45 => 0 ;"overflow")]
#[test_case(TypeLabel::UINT, 0b1111, 0 => 0b1111 ;"zero shift")]
#[test_case(TypeLabel::SINT, 0b100, 4 => 0b01000000 ;"shl test signed basic 1")]
#[test_case(TypeLabel::SINT, 0b11111100, 4 => 0b111111000000 ;"shl test signed basic 2")]
#[test_case(TypeLabel::SINT, 0b11111100, 4 => 0b111111000000 ;"shl test signed basic 3")]
#[test_case(TypeLabel::SINT, (-40i64) as u64, 45 => 0;"shl test signed overflow")]
#[test_case(TypeLabel::SINT, -1i64 as u64, 4  => 0b1111111111111111111111111111111111110000 ;"shl test signed basic 1")]
#[test_case(TypeLabel::SINT, -1i64 as u64, 4  => 0b1111111111111111111111111111111111110000 ;"shl test signed basic 1")]
fn test_shl(l: TypeLabel, a: u64, b: u64) -> u64
{
    u40::masked_new(shl(&w(l, a), &w(UINT, b)).unwrap().0.data).value()
}

#[test_case(TypeLabel::UPACKED, 0b00000000_00000001_00000001_00000000, 2  => 0b00000000_00000100_00000100_00000000;"packed test")]
#[test_case(TypeLabel::UPACKED, 0b00000000_00000001_00000001_00000000, 0  => 0b00000000_00000001_00000001_00000000;"packed test")]
#[test_case(TypeLabel::UPACKED, 0b00000000_00000001_00000001_00000000, 7  => 0b00000000_10000000_10000000_00000000;"packed test edge")]
#[test_case(TypeLabel::UPACKED, 0b00000000_00000001_00000001_00000000, 8  => 0b00000000_00000000_00000000_00000000;"packed test overflow")]
#[test_case(TypeLabel::SPACKED, 0b00000000_00000001_00000001_00000000, 2  => 0b00000000_00000100_00000100_00000000;"spacked test")]
fn test_shl_packed(l: TypeLabel, a: u64, b: u64) -> u64
{
    u40::masked_new(shl(&w(l, a), &w(TypeLabel::UINT, b)).unwrap().0.data).value()
}

#[test_case(TypeLabel::UINT, 0b10000, 4 => 0b1  ;"shr test basic")]
#[test_case(TypeLabel::SINT, 1 << 39, 39 => 1099511627775; "shr test smear")]
#[test_case(TypeLabel::UINT, 1 << 39, 39 => 1; "shr test no smear")]
#[test_case(TypeLabel::UINT, 1 << 38, 38 => 1; "shr test no smear 2")]
#[test_case(TypeLabel::UINT, 1, 45 => 0; "shr overflow")]
#[test_case(TypeLabel::SINT, 1, 400  => 0; "shr overflow signed")]
#[test_case(TypeLabel::SINT, -1i64 as u64, 45 => MASK; "shr signed overflow negative smears")]
#[test_case(TypeLabel::SPACKED, 0x80_01, 9 => 0xFF_00; "shr spacked overflow smears per lane")]
fn test_shr(l: TypeLabel, a: u64, b: u64) -> u64
{
    u40::masked_new(shr(&w(l, a), &w(UINT, b)).unwrap().0.data).value()
}

static FRAC: i32 = 8;
static FRAC_TYPE: TypeLabel = TypeLabel::Q31_8;
#[test_case(FRAC_TYPE, fp(0.0, FRAC),   fp(5.0, FRAC)    => fp(0.0, FRAC)    ; "zero times pos")]
#[test_case(FRAC_TYPE, fp(-3.0, FRAC),  fp(0.0, FRAC)    => fp(0.0, FRAC)    ; "neg times zero")]
#[test_case(FRAC_TYPE, fp(1.0, FRAC),   fp(-7.25, FRAC)  => fp(-7.25, FRAC)  ; "one times neg")]
#[test_case(FRAC_TYPE, fp(-1.0, FRAC),  fp(-1.0, FRAC)   => fp(1.0, FRAC)    ; "neg one squared")]
#[test_case(FRAC_TYPE, fp(-4.5, FRAC),  fp(-4.5, FRAC)   => fp(20.25, FRAC)  ; "basic q test")]
#[test_case(FRAC_TYPE, fp(-4.5, FRAC),  fp(4.5, FRAC)    => fp(-20.25, FRAC) ; "neg times pos")]
#[test_case(FRAC_TYPE, fp(4.5, FRAC),   fp(-4.5, FRAC)   => fp(-20.25, FRAC) ; "pos times neg")]
#[test_case(FRAC_TYPE, fp(0.5, FRAC),   fp(0.5, FRAC)    => fp(0.25, FRAC)   ; "half squared")]
#[test_case(FRAC_TYPE, fp(-0.5, FRAC),  fp(0.5, FRAC)    => fp(-0.25, FRAC)  ; "neg half times half")]
#[test_case(FRAC_TYPE, fp(1.5, FRAC),   fp(-2.5, FRAC)   => fp(-3.75, FRAC)  ; "mixed fractions")]
#[test_case(FRAC_TYPE, fp(-0.75, FRAC), fp(-0.75, FRAC)  => fp(0.5625, FRAC) ; "neg three quarters squared")]
#[test_case(FRAC_TYPE, fp(0.00390625, FRAC), fp(1.0, FRAC)    => fp(0.00390625, FRAC)  ; "lsb times one")]
#[test_case(FRAC_TYPE, fp(0.0625, FRAC),     fp(0.0625, FRAC) => fp(0.00390625, FRAC)  ; "product is one lsb")]
#[test_case(FRAC_TYPE, fp(-0.0625, FRAC),    fp(0.0625, FRAC) => fp(-0.00390625, FRAC) ; "product is neg one lsb")]
#[test_case(FRAC_TYPE, fp(0.0625, FRAC),      fp(0.03125, FRAC)    => fp(0.00390625, FRAC)  ; "exact half lsb rounds up")]
#[test_case(FRAC_TYPE, fp(-0.0625, FRAC),     fp(0.03125, FRAC)    => fp(0.0, FRAC)         ; "neg half lsb rounds to zero")]
#[test_case(FRAC_TYPE, fp(0.75, FRAC),        fp(0.00390625, FRAC) => fp(0.00390625, FRAC)  ; "three quarter lsb rounds up")]
#[test_case(FRAC_TYPE, fp(-0.75, FRAC),       fp(0.00390625, FRAC) => fp(-0.00390625, FRAC) ; "neg three quarter lsb rounds down")]
#[test_case(FRAC_TYPE, fp(0.25, FRAC),        fp(0.00390625, FRAC) => fp(0.0, FRAC)         ; "quarter lsb rounds to zero")]
#[test_case(FRAC_TYPE, fp(-0.00390625, FRAC), fp(0.00390625, FRAC) => fp(0.0, FRAC)         ; "neg tiny rounds to zero")]
#[test_case(FRAC_TYPE, fp(1024.0, FRAC),   fp(-1024.0, FRAC) => fp(-1048576.0, FRAC)    ; "large neg")]
#[test_case(FRAC_TYPE, fp(32768.0, FRAC),  fp(32768.0, FRAC) => fp(1073741824.0, FRAC)  ; "two to the thirty")]
#[test_case(FRAC_TYPE, fp(-32768.0, FRAC), fp(65536.0, FRAC) => fp(-2147483648.0, FRAC) ; "most negative value")]
#[test_case(FRAC_TYPE, fp(46340.0, FRAC),  fp(46340.0, FRAC) => fp(2147395600.0, FRAC)  ; "just under max")]
#[test_case(FRAC_TYPE, fp(2147483647.99609375, FRAC), fp(1.0, FRAC)  => fp(2147483647.99609375, FRAC)  ; "max times one")]
#[test_case(FRAC_TYPE, fp(2147483647.99609375, FRAC), fp(-1.0, FRAC) => fp(-2147483647.99609375, FRAC) ; "max times neg one")]
#[test_case(FRAC_TYPE, fp(-2147483648.0, FRAC), fp(1.0, FRAC)        => fp(-2147483648.0, FRAC)        ; "min times one")]
#[test_case(FRAC_TYPE, fp(65536.0, FRAC),  fp(65536.0, FRAC)  => fp(2147483647.99609375, FRAC) ; "sat pos times pos")]
#[test_case(FRAC_TYPE, fp(-65536.0, FRAC), fp(-65536.0, FRAC) => fp(2147483647.99609375, FRAC) ; "sat neg times neg")]
#[test_case(FRAC_TYPE, fp(46341.0, FRAC),  fp(46341.0, FRAC)  => fp(2147483647.99609375, FRAC) ; "sat just over max")]
#[test_case(FRAC_TYPE, fp(-2147483648.0, FRAC), fp(-1.0, FRAC) => fp(2147483647.99609375, FRAC) ; "sat min times neg one")]
#[test_case(FRAC_TYPE, fp(2147483647.99609375, FRAC), fp(2147483647.99609375, FRAC) => fp(2147483647.99609375, FRAC) ; "sat max squared")]
#[test_case(FRAC_TYPE, fp(-65536.0, FRAC), fp(65536.0, FRAC)  => fp(-2147483648.0, FRAC) ; "sat neg times pos")]
#[test_case(FRAC_TYPE, fp(65536.0, FRAC),  fp(-65536.0, FRAC) => fp(-2147483648.0, FRAC) ; "sat pos times neg")]
#[test_case(FRAC_TYPE, fp(-2147483648.0, FRAC), fp(2.0, FRAC)  => fp(-2147483648.0, FRAC) ; "sat min times two")]
fn test_mul_8(l: TypeLabel, a: u64, b: u64) -> u64
{
    mul(&w(l, a), &w(l, b)).unwrap().0.data.value()
}

#[test_case(FRAC_TYPE, fp(4.5, FRAC),       fp(-4.5, FRAC)   => BvmFlags::Saturated(false) ; "mul no sat flag")]
#[test_case(FRAC_TYPE, fp(46340.0, FRAC),   fp(46340.0, FRAC) => BvmFlags::Saturated(false) ; "mul just under max flag")]
#[test_case(FRAC_TYPE, fp(65536.0, FRAC),   fp(65536.0, FRAC) => BvmFlags::Saturated(true)  ; "mul sat pos flag")]
#[test_case(FRAC_TYPE, fp(-65536.0, FRAC),  fp(65536.0, FRAC) => BvmFlags::Saturated(true)  ; "mul sat neg flag")]
#[test_case(FRAC_TYPE, fp(-2147483648.0, FRAC), fp(-1.0, FRAC) => BvmFlags::Saturated(true) ; "mul sat min times neg one flag")]
fn test_mul_8_flags(l: TypeLabel, a: u64, b: u64) -> BvmFlags
{
    mul(&w(l, a), &w(l, b)).unwrap().1
}

#[test_case(UINT, 2, 2, 1 => (w(UINT, 5), BvmFlags::Saturated(false)); "basic mac test")]
#[test_case(UINT, u40::MAX.value(), 2, 1 => (w(UINT, u40::MAX.value()), BvmFlags::Saturated(true)); "saturate on mul test for mac")]
#[test_case(UINT, 2, u40::MAX.value(), 1 => (w(UINT, u40::MAX.value()), BvmFlags::Saturated(true)); "saturate on mul test for mac 2")]
#[test_case(UINT, 2, 2, u40::MAX.value() => (w(UINT, u40::MAX.value()), BvmFlags::Saturated(true)); "saturate on add test for mac")]
#[test_case(Q23_16, fp(-2.5f64, 16), fp(2.5f64, 16), fp(2.5f64, 16)  => (w(Q23_16, fp(-3.75, 16)), Saturated(false)) ; "fp mac test")]
#[test_case(Q23_16, fp(-2.5f64, 16), fp(-2.5f64, 16), fp(2.5f64, 16)  => (w(Q23_16, fp(8.75, 16)), Saturated(false)) ; "fp mac test")]
fn test_mac(l: TypeLabel, a: u64, b: u64, c: u64) -> AluResult
{
    let a = &w(l, a);
    let b = &w(l, b);
    let c = &w(l, c);
    mac(a, b, c).unwrap()
}
#[test_case(TypeLabel::SINT, -2, -2, 1 => (w(TypeLabel::SINT, 5), BvmFlags::Saturated(false)); "basic signed mac test")]
#[test_case(TypeLabel::SINT, -2, 2, 1 => (w(TypeLabel::SINT, -3i64 as u64), BvmFlags::Saturated(false)); "basic signed mac test 2/")]
fn test_mac_signed(l: TypeLabel, a: i64, b: i64, c: i64) -> AluResult
{
    let a = &w(l, a as u64);
    let b = &w(l, b as u64);
    let c = &w(l, c as u64);
    mac(a, b, c).unwrap()
}

#[test_case(TypeLabel::UPACKED, 0x01_02_03_04_05, 0 => 5; "get upacked basic test")]
#[test_case(TypeLabel::UPACKED, 0x01_02_03_04_05, 1 => 4; "get upacked basic test 1")]
#[test_case(TypeLabel::UPACKED, 0x01_02_03_04_05, 2 => 3; "get upacked basic test 2")]
#[test_case(TypeLabel::UPACKED, 0x01_02_03_04_05, 3 => 2; "get upacked basic test 3")]
#[test_case(TypeLabel::UPACKED, 0x01_02_03_04_05, 4 => 1; "get upacked basic test 4")]
fn test_get_upacked(l: TypeLabel, a: u64, b: u64) -> u64
{
    extract_byte(&w(l, a), &w(UINT, b)).unwrap().0.data.value()
}

#[test_case(TypeLabel::UPACKED, 0x01_02_03_04_05, 6; "get upacked out of range test")]
#[test_case(TypeLabel::SPACKED, 0x01_02_03_04_05, 5000; "get spacked out of range test")]
fn test_get_upacked_err(l: TypeLabel, a: u64, b: u64)
{
    assert!(extract_byte(&w(l, a), &w(UINT, b)).is_err())
}

#[test_case(TypeLabel::UPACKED, 0x01_02_03_04_05, 0 , 0xFF  =>  0x01_02_03_04_FF; "set upacked basic test")]
#[test_case(TypeLabel::UPACKED, 0x01_02_03_04_05, 4 , 0xFF  =>  0xFF_02_03_04_05; "set upacked basic test 2")]
fn test_set_upacked(l: TypeLabel, a: u64, b: u64, c: u64) -> u64
{
    insert_byte(&w(l, a), &w(UINT, b), &w(UINT, c)).unwrap().0.data.value()
}

#[test_case(TypeLabel::UPACKED, 0x01_02_03_04_05, 100 , 0xFF; "set upacked basic test")]
#[test_case(TypeLabel::UPACKED, 0x01_02_03_04_05, 6 , 0xFF; "set upacked basic test 2")]
fn test_set_upacked_err(l: TypeLabel, a: u64, b: u64, c: u64)
{
    assert!(insert_byte(&w(l, a), &w(UINT, b), &w(UINT, c)).is_err())
}

#[test_case(TypeLabel::SPACKED, 0x01_02_03_04_05, 4 , -22  =>  0xEA_02_03_04_05; "set upacked basic test 2")]
#[test_case(TypeLabel::SPACKED, 0x01_02_03_04_05, 0 , -22  =>  0x01_02_03_04_EA; "set upacked basic test 2")]
fn test_set_spacked(l: TypeLabel, a: u64, b: u64, c: i8) -> u64
{
    insert_byte(&w(l, a), &w(UINT, b), &w(SINT, c as i64 as u64)).unwrap().0.data.value()
}

#[test_case(TypeLabel::SPACKED, 0x01_02_03_04_05, 100 , -22; "set upacked basic test 2")]
#[test_case(TypeLabel::SPACKED, 0x01_02_03_04_05, 6 , -22; "set upacked basic test 2")]
#[test_case(TypeLabel::SPACKED, 0x01_02_03_04_05, 0 , -129; "set upacked basic test 2")]
#[test_case(TypeLabel::SPACKED, 0x01_02_03_04_05, 0 , 255; "set upacked basic test 2")]
#[test_case(TypeLabel::SPACKED, 0x01_02_03_04_05, 0 , 255; "set upacked basic test 2")]
fn test_set_spacked_err(l: TypeLabel, a: u64, b: u64, c: i16)
{
    assert!(insert_byte(&w(l, a), &w(UINT, b), &w(SINT, c as i64 as u64)).is_err())
}
