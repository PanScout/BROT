use arbitrary_int::{i40, traits::Integer, u40};

use isa::{TypeLabel, Word, types::TypeLabel::*};
use test_case::test_case;

use super::*;
use crate::bvm_def::*;
use crate::emulate::alu::*;

use isa::constants::*;
use isa::utils::*;

const SIGNED_MAX: i64 = *SIGNED_FULL_RANGE.end();
const SIGNED_MIN: i64 = *SIGNED_FULL_RANGE.start();

const UNSIGNED_MAX: u64 = *UNSIGNED_FULL_RANGE.start();
const UNSIGNED_MIN: u64 = *UNSIGNED_FULL_RANGE.end();

//Makes a word concisely
fn w(tag: TypeLabel, raw: u64) -> Word
{
    Word { tag, data: u40::masked_new(raw) }
}

fn to_upacked(a: [u8; 5]) -> Word
{
    let mut ret = Word { tag: UPACKED, ..Default::default() };
    for i in 0..PACKED_LANES
    {
        ret.set_upacked(a[i as usize], i);
    }
    ret
}

fn to_spacked(a: [i8; 5]) -> Word
{
    let mut ret = Word { tag: SPACKED, ..Default::default() };
    for i in 0..PACKED_LANES
    {
        ret.set_spacked(a[i as usize], i);
    }
    ret
}

#[test_case(TypeLabel::UINT, 2, 3 => 5 ; "uint basic")]
#[test_case(TypeLabel::UINT, MASK_40, 1 => MASK_40 ; "uint saturates")]
#[test_case(TypeLabel::UMOD, MASK_40, 1 => 0 ; "umod wraps to zero")]
#[test_case(TypeLabel::UMOD, MASK_40, 2 => 1 ; "umod wraps to one")]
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
#[test_case(TypeLabel::SINT, SIGNED_MAX, 1 => SIGNED_MAX ; "sint saturates high")]
#[test_case(TypeLabel::SINT, SIGNED_MIN, -1 => SIGNED_MIN ; "sint saturates low")]
#[test_case(TypeLabel::Q31_8, -7, 2 => -5 ; "q31_8 negative")]
#[test_case(TypeLabel::Q15_24, -7, 2 => -5 ; "q15_24 negative")]
#[test_case(TypeLabel::Q19_20, -7, 2 => -5 ; "q19_20 negative")]
#[test_case(TypeLabel::Q23_16, -7, 2 => -5 ; "q23_16 negative")]
#[test_case(TypeLabel::Q7_32, SIGNED_MAX, 1 => SIGNED_MAX ; "q7_32 saturates")]
#[test_case(TypeLabel::SMOD, SIGNED_MAX, 1 => SIGNED_MIN ; "smod wraps high to low")]
#[test_case(TypeLabel::SMOD, -4, -6 => -10 ; "smod negative inputs")]
#[test_case(TypeLabel::SMOD, -4, 6 => 2 ; "smod mixed inputs")]
#[test_case(TypeLabel::SMOD, 4, -6 => -2 ; "smod mixed inputs")]
fn add_signed(tag: TypeLabel, a: i64, b: i64) -> i64
{
    add(&w(tag, a as u64), &w(tag, b as u64)).unwrap().0.get_i40().value()
}

#[test_case(TypeLabel::UINT, 2, 3 => BvmFlags::Saturated(false) ; "uint add no sat flag")]
#[test_case(TypeLabel::UINT, MASK_40, 1 => BvmFlags::Saturated(true) ; "uint add sat flag")]
#[test_case(TypeLabel::UMOD, 2, 3 => BvmFlags::ModularWrap(false) ; "umod add no wrap flag")]
#[test_case(TypeLabel::UMOD, MASK_40, 1 => BvmFlags::ModularWrap(true) ; "umod add wrap flag")]
#[test_case(TypeLabel::UPACKED, 0xFF, 0x01 => BvmFlags::Null() ; "upacked add null flag")]
#[test_case(TypeLabel::SPACKED, 0x7F, 0x01 => BvmFlags::Null() ; "spacked add null flag")]
#[test_case(TypeLabel::SINT, 5, 3 => BvmFlags::Saturated(false) ; "sint add no sat flag")]
#[test_case(TypeLabel::SINT, SIGNED_MAX as u64, 1 => BvmFlags::Saturated(true) ; "sint add sat high flag")]
#[test_case(TypeLabel::SINT, SIGNED_MIN as u64, -1i64 as u64 => BvmFlags::Saturated(true) ; "sint add sat low flag")]
#[test_case(TypeLabel::SMOD, -4i64 as u64, 6 => BvmFlags::ModularWrap(false) ; "smod add no wrap flag")]
#[test_case(TypeLabel::SMOD, SIGNED_MAX as u64, 1 => BvmFlags::ModularWrap(true) ; "smod add wrap flag")]
fn add_flags(tag: TypeLabel, a: u64, b: u64) -> BvmFlags
{
    add(&w(tag, a), &w(tag, b)).unwrap().1
}

#[test_case(TypeLabel::UMOD, 5, 4 => 1;"basic sub test")]
#[test_case(TypeLabel::UMOD, 0, 1 => MASK_40;"mod wrapping")]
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
#[test_case(TypeLabel::SINT, -1i64 as u64, 45 => MASK_40; "shr signed overflow negative smears")]
#[test_case(TypeLabel::SPACKED, 0x80_01, 9 => 0xFF_00; "shr spacked overflow smears per lane")]
fn test_shr(l: TypeLabel, a: u64, b: u64) -> u64
{
    u40::masked_new(shr(&w(l, a), &w(UINT, b)).unwrap().0.data).value()
}

#[test_case(TypeLabel::Q31_8, float_to_fixed(0.0, 8),   float_to_fixed(5.0, 8)    => float_to_fixed(0.0, 8)    ; "zero times pos")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(-3.0, 8),  float_to_fixed(0.0, 8)    => float_to_fixed(0.0, 8)    ; "neg times zero")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(1.0, 8),   float_to_fixed(-7.25, 8)  => float_to_fixed(-7.25, 8)  ; "one times neg")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(-1.0, 8),  float_to_fixed(-1.0, 8)   => float_to_fixed(1.0, 8)    ; "neg one squared")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(-4.5, 8),  float_to_fixed(-4.5, 8)   => float_to_fixed(20.25, 8)  ; "neg times neg")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(-4.5, 8),  float_to_fixed(4.5, 8)    => float_to_fixed(-20.25, 8) ; "neg times pos")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(4.5, 8),   float_to_fixed(-4.5, 8)   => float_to_fixed(-20.25, 8) ; "pos times neg")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(0.5, 8),   float_to_fixed(0.5, 8)    => float_to_fixed(0.25, 8)   ; "half squared")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(-0.5, 8),  float_to_fixed(0.5, 8)    => float_to_fixed(-0.25, 8)  ; "neg half times half")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(1.5, 8),   float_to_fixed(-2.5, 8)   => float_to_fixed(-3.75, 8)  ; "mixed fractions")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(-0.75, 8), float_to_fixed(-0.75, 8)  => float_to_fixed(0.5625, 8) ; "neg three quarters squared")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(0.00390625, 8), float_to_fixed(1.0, 8)    => float_to_fixed(0.00390625, 8)  ; "lsb times one")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(0.0625, 8),     float_to_fixed(0.0625, 8) => float_to_fixed(0.00390625, 8)  ; "product is one lsb")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(-0.0625, 8),    float_to_fixed(0.0625, 8) => float_to_fixed(-0.00390625, 8) ; "product is neg one lsb")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(0.0625, 8),      float_to_fixed(0.03125, 8)    => float_to_fixed(0.00390625, 8)  ; "exact half lsb rounds up")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(-0.0625, 8),     float_to_fixed(0.03125, 8)    => float_to_fixed(0.0, 8)         ; "neg half lsb rounds up to zero")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(0.75, 8),        float_to_fixed(0.00390625, 8) => float_to_fixed(0.00390625, 8)  ; "three quarter lsb rounds up")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(-0.75, 8),       float_to_fixed(0.00390625, 8) => float_to_fixed(-0.00390625, 8) ; "neg three quarter lsb rounds down")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(0.25, 8),        float_to_fixed(0.00390625, 8) => float_to_fixed(0.0, 8)         ; "quarter lsb rounds down to zero")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(-0.00390625, 8), float_to_fixed(0.00390625, 8) => float_to_fixed(0.0, 8)         ; "neg tiny rounds up to zero")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(1024.0, 8),   float_to_fixed(-1024.0, 8) => float_to_fixed(-1048576.0, 8)    ; "large pos times large neg")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(32768.0, 8),  float_to_fixed(32768.0, 8) => float_to_fixed(1073741824.0, 8)  ; "two to the thirty")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(-32768.0, 8), float_to_fixed(65536.0, 8) => float_to_fixed(-2147483648.0, 8) ; "product is exactly min")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(46340.0, 8),  float_to_fixed(46340.0, 8) => float_to_fixed(2147395600.0, 8)  ; "just under max")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(2147483647.99609375, 8), float_to_fixed(1.0, 8)  => float_to_fixed(2147483647.99609375, 8)  ; "max times one")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(2147483647.99609375, 8), float_to_fixed(-1.0, 8) => float_to_fixed(-2147483647.99609375, 8) ; "max times neg one")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(-2147483648.0, 8), float_to_fixed(1.0, 8)        => float_to_fixed(-2147483648.0, 8)        ; "min times one")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(65536.0, 8),  float_to_fixed(65536.0, 8)  => float_to_fixed(2147483647.99609375, 8) ; "sat pos times pos")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(-65536.0, 8), float_to_fixed(-65536.0, 8) => float_to_fixed(2147483647.99609375, 8) ; "sat neg times neg")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(46341.0, 8),  float_to_fixed(46341.0, 8)  => float_to_fixed(2147483647.99609375, 8) ; "sat just over max")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(-2147483648.0, 8), float_to_fixed(-1.0, 8) => float_to_fixed(2147483647.99609375, 8) ; "sat min times neg one")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(2147483647.99609375, 8), float_to_fixed(2147483647.99609375, 8) => float_to_fixed(2147483647.99609375, 8) ; "sat max squared")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(-65536.0, 8), float_to_fixed(65536.0, 8)  => float_to_fixed(-2147483648.0, 8) ; "sat neg times pos")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(65536.0, 8),  float_to_fixed(-65536.0, 8) => float_to_fixed(-2147483648.0, 8) ; "sat pos times neg")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(-2147483648.0, 8), float_to_fixed(2.0, 8)  => float_to_fixed(-2147483648.0, 8) ; "sat min times two")]
fn test_mul_8(l: TypeLabel, a: u64, b: u64) -> u64
{
    mul(&w(l, a), &w(l, b)).unwrap().0.data.value()
}

#[test_case(TypeLabel::Q31_8, float_to_fixed(4.5, 8),       float_to_fixed(-4.5, 8)   => BvmFlags::Saturated(false) ; "mul no sat flag")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(46340.0, 8),   float_to_fixed(46340.0, 8) => BvmFlags::Saturated(false) ; "mul just under max flag")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(65536.0, 8),   float_to_fixed(65536.0, 8) => BvmFlags::Saturated(true)  ; "mul sat pos flag")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(-65536.0, 8),  float_to_fixed(65536.0, 8) => BvmFlags::Saturated(true)  ; "mul sat neg flag")]
#[test_case(TypeLabel::Q31_8, float_to_fixed(-2147483648.0, 8), float_to_fixed(-1.0, 8) => BvmFlags::Saturated(true) ; "mul sat min times neg one flag")]
fn test_mul_8_flags(l: TypeLabel, a: u64, b: u64) -> BvmFlags
{
    mul(&w(l, a), &w(l, b)).unwrap().1
}

#[test_case(UINT, 2, 2, 1 => (w(UINT, 5), BvmFlags::Saturated(false)); "basic mac test")]
#[test_case(UINT, u40::MAX.value(), 2, 1 => (w(UINT, u40::MAX.value()), BvmFlags::Saturated(true)); "mac saturates on mul max times two")]
#[test_case(UINT, 2, u40::MAX.value(), 1 => (w(UINT, u40::MAX.value()), BvmFlags::Saturated(true)); "mac saturates on mul two times max")]
#[test_case(UINT, 2, 2, u40::MAX.value() => (w(UINT, u40::MAX.value()), BvmFlags::Saturated(true)); "mac saturates on add")]
#[test_case(Q23_16, float_to_fixed(-2.5f64, 16), float_to_fixed(2.5f64, 16), float_to_fixed(2.5f64, 16)  => (w(Q23_16, float_to_fixed(-3.75, 16)), BvmFlags::Saturated(false)) ; "fp mac neg times pos plus pos")]
#[test_case(Q23_16, float_to_fixed(-2.5f64, 16), float_to_fixed(-2.5f64, 16), float_to_fixed(2.5f64, 16)  => (w(Q23_16, float_to_fixed(8.75, 16)), BvmFlags::Saturated(false)) ; "fp mac neg times neg plus pos")]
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
// ---------- mulh ----------
#[test_case(TypeLabel::UINT, 2, 3 => 0 ; "uint mulh small product")]
#[test_case(TypeLabel::UINT, 0, MASK_40=> 0 ; "uint mulh zero")]
#[test_case(TypeLabel::UINT, MASK_40, 1 => 0 ; "uint mulh max by one")]
#[test_case(TypeLabel::UINT, MASK_40, 2 => 1 ; "uint mulh max by two")]
#[test_case(TypeLabel::UINT, 1 << 39, 2 => 1 ; "uint mulh uses both operands")]
#[test_case(TypeLabel::UINT, 2, 1 << 39 => 1 ; "uint mulh uses both operands swapped")]
#[test_case(TypeLabel::UINT, 3, 1 << 39 => 1 ; "uint mulh one and a half truncates")]
#[test_case(TypeLabel::UINT, 1 << 20, 1 << 20 => 1 ; "uint mulh exactly two to the forty")]
#[test_case(TypeLabel::UINT, 1 << 39, 1 << 39 => 1 << 38 ; "uint mulh top bits squared")]
#[test_case(TypeLabel::UINT, MASK_40, 1 << 39 => MASK_40>> 1 ; "uint mulh max by top bit")]
#[test_case(TypeLabel::UINT, MASK_40, MASK_40=> MASK_40- 1 ; "uint mulh max squared")]
#[test_case(TypeLabel::UMOD, 1 << 39, 4 => 2 ; "umod mulh basic")]
fn mulh_raw(tag: TypeLabel, a: u64, b: u64) -> u64
{
    mulh(&w(tag, a), &w(tag, b)).unwrap().0.data.value()
}

#[test_case(TypeLabel::SINT, 2, 3 => 0 ; "sint mulh small pos product")]
#[test_case(TypeLabel::SINT, -2, 3 => -1 ; "sint mulh small neg product is all ones")]
#[test_case(TypeLabel::SINT, -2, -3 => 0 ; "sint mulh neg neg small")]
#[test_case(TypeLabel::SINT, -1, 1 => -1 ; "sint mulh neg one by one")]
#[test_case(TypeLabel::SINT, -1, -1 => 0 ; "sint mulh neg one squared")]
#[test_case(TypeLabel::SINT, 1 << 38, 4 => 1 ; "sint mulh uses both operands")]
#[test_case(TypeLabel::SINT, -(1 << 38), 4 => -1 ; "sint mulh neg uses both operands")]
#[test_case(TypeLabel::SINT, SIGNED_MAX, 2 => 0 ; "sint mulh max by two")]
#[test_case(TypeLabel::SINT, SIGNED_MAX, 4 => 1 ; "sint mulh max by four")]
#[test_case(TypeLabel::SINT, SIGNED_MIN, 1 => -1 ; "sint mulh min by one")]
#[test_case(TypeLabel::SINT, SIGNED_MIN, -1 => 0 ; "sint mulh min by neg one")]
#[test_case(TypeLabel::SINT, SIGNED_MIN, 2 => -1 ; "sint mulh min by two")]
#[test_case(TypeLabel::SINT, SIGNED_MAX, SIGNED_MAX => (1 << 38) - 1 ; "sint mulh max squared")]
#[test_case(TypeLabel::SINT, SIGNED_MIN, SIGNED_MIN => 1 << 38 ; "sint mulh min squared")]
#[test_case(TypeLabel::SINT, SIGNED_MIN, SIGNED_MAX => -(1 << 38) ; "sint mulh min by max")]
#[test_case(TypeLabel::SMOD, -(1 << 38), 4 => -1 ; "smod mulh basic")]
fn mulh_signed(tag: TypeLabel, a: i64, b: i64) -> i64
{
    //Sign extend the raw data here so this does not depend on the result tag
    let raw = mulh(&w(tag, a as u64), &w(tag, b as u64)).unwrap().0.data.value();
    ((raw << 24) as i64) >> 24
}

#[test_case(TypeLabel::UPACKED, 0x80, 0x02 => 0x01 ; "upacked mulh single lane")]
#[test_case(TypeLabel::UPACKED, 0xFF_10_80_02_00, 0xFF_10_02_03_FF => 0xFE_01_01_00_00 ; "upacked mulh all lanes")]
#[test_case(TypeLabel::UPACKED, 0xFF_FF, 0x00_FF => 0x00_FE ; "upacked mulh no carry between lanes")]
#[test_case(TypeLabel::SPACKED, 0x80_80_FF_FF_02, 0x80_7F_01_FF_03 => 0x40_C0_FF_00_00 ; "spacked mulh all lanes")]
#[test_case(TypeLabel::SPACKED, 0xFF, 0x01 => 0xFF ; "spacked mulh negative lane does not smear")]
fn mulh_packed(tag: TypeLabel, a: u64, b: u64) -> u64
{
    mulh(&w(tag, a), &w(tag, b)).unwrap().0.data.value()
}

#[test_case(TypeLabel::UINT, 1 << 39, 2 => BvmFlags::Null() ; "uint mulh null flag")]
#[test_case(TypeLabel::SINT, SIGNED_MIN as u64, SIGNED_MIN as u64 => BvmFlags::Null() ; "sint mulh null flag")]
#[test_case(TypeLabel::UPACKED, 0xFF, 0xFF => BvmFlags::Null() ; "upacked mulh null flag")]
fn mulh_flags(tag: TypeLabel, a: u64, b: u64) -> BvmFlags
{
    mulh(&w(tag, a), &w(tag, b)).unwrap().1
}

#[test_case(TypeLabel::UINT ; "uint mulh keeps tag")]
#[test_case(TypeLabel::SINT ; "sint mulh keeps tag")]
#[test_case(TypeLabel::UPACKED ; "upacked mulh keeps tag")]
#[test_case(TypeLabel::SPACKED ; "spacked mulh keeps tag")]
fn mulh_keeps_tag(tag: TypeLabel)
{
    assert_eq!(mulh(&w(tag, 1), &w(tag, 1)).unwrap().0.tag, tag);
}

#[test_case(TypeLabel::Q31_8 ; "q31_8 mulh is err")]
#[test_case(TypeLabel::Q23_16 ; "q23_16 mulh is err")]
#[test_case(TypeLabel::Q19_20 ; "q19_20 mulh is err")]
#[test_case(TypeLabel::Q15_24 ; "q15_24 mulh is err")]
#[test_case(TypeLabel::Q7_32 ; "q7_32 mulh is err")]
#[test_case(TypeLabel::BOOL ; "bool mulh is err")]
#[test_case(TypeLabel::VIEWB ; "viewb mulh is err")]
#[test_case(TypeLabel::INERT ; "inert mulh is err")]
fn mulh_bad_type_err(tag: TypeLabel)
{
    assert!(mulh(&w(tag, 1), &w(tag, 1)).is_err())
}

#[test]
fn mulh_mismatched_tags_err()
{
    assert!(mulh(&w(UINT, 6), &w(SINT, 3)).is_err())
}

#[test_case(UINT, 10, 2 => 5; "basic uint division")]
#[test_case(UINT, 9, 2 => 4; "basic uint truncation")]
#[test_case(UINT, 9, 2 => 4; "basic uint truncation")]
#[test_case(UINT, MASK_40, 1 => MASK_40; "max uint identity")]
#[test_case(UINT, 0, 1 => 0; "0 in numerator")]
#[test_case(UINT, 0, MASK_40 => 0; "0 in numerator")]
#[test_case(UINT, 5, 10 => 0; "uint truncates to zero")]
#[test_case(UMOD, 10, 2 => 5; "basic umod division")]
#[test_case(UMOD, 9, 2 => 4; "basic umod truncation")]
#[test_case(UMOD, 9, 2 => 4; "basic umod truncation")]
#[test_case(UMOD, MASK_40, 1 => MASK_40; "max umod identity")]
#[test_case(UMOD, 0, 1 => 0; "0 in numerator umod")]
#[test_case(UMOD, 0, MASK_40 => 0; "0 in numerator umod")]
#[test_case(UMOD, 5, 10 => 0; "umod truncates to zero")]
#[test_case(UPACKED, to_upacked([5,4,3,2,1]).data.value(), to_upacked([10,10,10,10,10]).data.value() => 0; "packed truncates to zero")]
fn unsigned_div_test(t: TypeLabel, a: u64, b: u64) -> u64
{
    let w1 = Word { tag: t, data: u40::new(a) };
    let w2 = Word { tag: t, data: u40::new(b) };
    alu::div(&w1, &w2).expect("Division error encountered in test").0.data.value()
}

#[test_case(SINT, 10, 2 => 5; "basic sint division")]
#[test_case(SINT, 10, -2 => -5; "basic sint division 2")]
#[test_case(SINT, -2, 10 => 0; "basic sint division 2")]
#[test_case(SINT, -2, -2 => 1; "basic sint division 3")]
#[test_case(SINT, 0, -2 => 0; "basic sint division 3")]
#[test_case(SINT, SIGNED_MIN, -1 => SIGNED_MAX; "sint saturation")]
#[test_case(SINT, SIGNED_MAX, -1 => -SIGNED_MAX; "sint saturation")]
#[test_case(SPACKED, to_spacked([5,4,3,2,1]).data.value().try_into().unwrap(), to_spacked([10,10,10,10,10]).data.value().try_into().unwrap() => 0; "spacked truncates to zero")]
fn signed_div_test(t: TypeLabel, a: i64, b: i64) -> i64
{
    let w1 = Word { tag: t, data: u40::masked_new(a) };
    let w2 = Word { tag: t, data: u40::masked_new(b) };
    alu::div(&w1, &w2).expect("Division error encountered in test").0.get_data_as_i64()
}

#[test_case(SINT, SIGNED_MIN, -1 => BvmFlags::Saturated(true); "sint saturation flag")]
#[test_case(SMOD, SIGNED_MIN, -1 => BvmFlags::ModularWrap(true); "umod wrap flag")]
#[test_case(SMOD, SIGNED_MAX, -1 => BvmFlags::ModularWrap(false); "smod doesn't wrap")]
#[test_case(SINT, SIGNED_MAX, -1 => BvmFlags::Saturated(false); "sint saturation")]
fn signed_div_flag_test(t: TypeLabel, a: i64, b: i64) -> BvmFlags
{
    let w1 = Word { tag: t, data: u40::masked_new(a) };
    let w2 = Word { tag: t, data: u40::masked_new(b) };
    alu::div(&w1, &w2).expect("Division error encountered in test").1
}

//Examples should be 5/4 4/5 1/3 3/1 5/2

#[test_case(Q31_8, float_to_fixed_u40(5.0, 8), float_to_fixed_u40(4.0, 8) => float_to_fixed_u40(1.25, 8))]
#[test_case(Q31_8, float_to_fixed_u40(5.0, 8), float_to_fixed_u40(4.0, 8) => float_to_fixed_u40(1.25, 8))]
#[test_case(Q31_8, float_to_fixed_u40(1.0, 8), float_to_fixed_u40(3.0, 8) => float_to_fixed_u40(1.0/3.0, 8))]
#[test_case(Q31_8, float_to_fixed_u40(1.0, 8), float_to_fixed_u40(-3.0, 8) => float_to_fixed_u40(-1.0/3.0, 8))]
#[test_case(Q31_8, float_to_fixed_u40(100_000_000.0, 8), float_to_fixed_u40(f64::powf(2.0,-8.0), 8) => u40::masked_new(i40::MAX.value()))]
#[test_case(Q31_8, float_to_fixed_u40(-100_000_000.0, 8), float_to_fixed_u40(f64::powf(2.0,-8.0), 8) => u40::masked_new(i40::MIN.value()))]
#[test_case(Q7_32, float_to_fixed_u40(5.0, 32), float_to_fixed_u40(4.0, 32) => float_to_fixed_u40(1.25, 32))]
#[test_case(Q7_32, float_to_fixed_u40(5.0, 32), float_to_fixed_u40(4.0, 32) => float_to_fixed_u40(1.25, 32))]
#[test_case(Q7_32, float_to_fixed_u40(1.0, 32), float_to_fixed_u40(3.0, 32) => float_to_fixed_u40(1.0/3.0, 32))]
#[test_case(Q7_32, float_to_fixed_u40(1.0, 32), float_to_fixed_u40(-3.0, 32) => float_to_fixed_u40(-1.0/3.0, 32))]
#[test_case(Q7_32, float_to_fixed_u40(22.0, 32), float_to_fixed_u40(7.0, 32) => float_to_fixed_u40(22.0/7.0, 32))]
//#[test_case(Q19_20, float_to_fixed_u40(4.0, 20), float_to_fixed_u40(5.0, 20) => float_to_fixed_u40(1.0/3.0, 20))]
//#[test_case(Q19_20, float_to_fixed_u40(3.0, 20), float_to_fixed_u40(1.0, 20) => float_to_fixed_u40(3.0, 20))]
//#[test_case(Q19_20, float_to_fixed_u40(5.0, 20), float_to_fixed_u40(2.0, 20) => float_to_fixed_u40(2.5, 20))]
fn signed_div_test_fixeds(t: TypeLabel, a: u40, b: u40) -> u40
{
    let w1 = Word { tag: t, data: u40::masked_new(a) };
    let w2 = Word { tag: t, data: u40::masked_new(b) };
    let ans = float_to_fixed_u40(1.25, 39);
    println!("{ans}");
    alu::div(&w1, &w2).expect("Division error encountered in test").0.data
}
//#[test]
//fn fixed_div_test()
//{
//    fn fixed_div(a: &u40, b: &u40, frac: u32) -> u40 {}
//}
