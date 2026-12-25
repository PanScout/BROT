use std::ops::Mul;
use std::ops::Shl;
use std::ops::Shr;

use anyhow::Ok;
use arbitrary_int::prelude::*;
use arbitrary_int::{i40, u40};
use isa::constants::*;

use isa::types::TypeGroup;
use isa::types::TypeLabel;
use isa::types::Word;

use anyhow::{Result, bail, ensure};

use crate::bvm_def::BvmFlags;
use crate::bvm_def::BvmFlags::Null;

pub(crate) type AluResult = (Word, BvmFlags);

fn ensure_same_tag(a: &Word, b: &Word) -> Result<()>
{
    ensure!(a.tag == b.tag, "Tags of a and b don't match in ALU: {} and {}", a.tag, b.tag);
    Ok(())
}

pub fn add(a: &Word, b: &Word) -> Result<AluResult>
{
    use isa::types::labels::TypeLabel::*;
    ensure_same_tag(a, b)?;

    match a.tag
    {
        UINT =>
        {
            let (y, sat_flag) = a.data.overflowing_add(b.data);
            let data = if sat_flag { u40::MAX } else { y };
            let y_word = Word { tag: a.tag, data };
            Ok((y_word, BvmFlags::Saturated(sat_flag)))
        }
        UMOD =>
        {
            let (data, mod_flag) = a.data.overflowing_add(b.data);
            let y_word = Word { tag: a.tag, data };
            Ok((y_word, BvmFlags::ModularWrap(mod_flag)))
        }
        UPACKED => Ok((a.apply_to_lane_unsigned(b, u8::saturating_add), Null())),
        SPACKED => Ok((a.apply_to_lane_signed(b, i8::saturating_add), Null())),
        SINT | Q31_8 | Q15_24 | Q19_20 | Q23_16 | Q7_32 =>
        {
            let a_val = a.get_i40();
            let b_val = b.get_i40();

            let (y, sat_flag) = a_val.overflowing_add(b_val);
            let data = if sat_flag { if a_val < i40::new(0) { i40::MIN } else { i40::MAX } } else { y };

            Ok((Word { tag: a.tag, data: u40::masked_new(data) }, BvmFlags::Saturated(sat_flag)))
        }
        SMOD =>
        {
            let a_val: i40 = i40::masked_new(a.data.value() as i64);
            let b_val: i40 = i40::masked_new(b.data.value() as i64);

            let (data, sat_flag) = a_val.overflowing_add(b_val);
            let y_word = Word { tag: a.tag, data: u40::masked_new(data) };

            Ok((y_word, BvmFlags::ModularWrap(sat_flag)))
        }
        FREE | BOOL | TAG | INSTRUCTION | VIEWB | VIEWL | VIEWBW | INERT =>
        {
            bail!("{} is not valid for arithmetic", a.tag)
        }
    }
}

pub fn sub(a: &Word, b: &Word) -> Result<AluResult>
{
    use isa::types::labels::TypeLabel::*;

    ensure_same_tag(a, b)?;

    match a.tag
    {
        UINT =>
        {
            let sat = a.data.checked_sub(b.data).is_none();
            Ok((Word { data: a.data.saturating_sub(b.data), tag: a.tag }, BvmFlags::Saturated(sat)))
        }
        UMOD =>
        {
            let wrap = a.data.checked_sub(b.data).is_none();
            Ok((Word { data: a.data.wrapping_sub(b.data), tag: a.tag }, BvmFlags::ModularWrap(wrap)))
        }
        UPACKED => Ok((a.apply_to_lane_unsigned(b, u8::saturating_sub), BvmFlags::Null())),
        SPACKED => Ok((a.apply_to_lane_signed(b, i8::saturating_sub), BvmFlags::Null())),
        SINT | Q31_8 | Q15_24 | Q19_20 | Q23_16 | Q7_32 =>
        {
            let a_val = a.get_i40();
            let b_val = b.get_i40();

            let sat = a_val.checked_sub(b_val).is_none();
            let y_val = u40::masked_new(a_val.saturating_sub(b_val));
            Ok((Word { tag: a.tag, data: y_val }, BvmFlags::Saturated(sat)))
        }
        SMOD =>
        {
            let a_val: i40 = i40::from_bits(a.data.value());
            let b_val: i40 = i40::from_bits(b.data.value());

            let wrap = a_val.checked_sub(b_val).is_none();
            let y_val = u40::masked_new(a_val.wrapping_sub(b_val));
            Ok((Word { tag: a.tag, data: y_val }, BvmFlags::ModularWrap(wrap)))
        }
        FREE | BOOL | TAG | INSTRUCTION | VIEWB | VIEWBW | VIEWL | INERT =>
        {
            bail!("{} is not valid for arithmetic", a.tag);
        }
    }
}
pub fn xor(a: &Word, b: &Word) -> Result<AluResult>
{
    ensure_same_tag(a, b)?;

    if ARIMETHIC_TYPES.contains(&a.tag) || a.tag == TypeLabel::BOOL
    {
        Ok((Word { tag: a.tag, data: a.data ^ b.data }, BvmFlags::Null()))
    }
    else
    {
        bail!("{} is not an arithmetic type. Can't perform XOR", a.tag);
    }
}

pub fn or(a: &Word, b: &Word) -> Result<AluResult>
{
    ensure_same_tag(a, b)?;

    if ARIMETHIC_TYPES.contains(&a.tag) || a.tag == TypeLabel::BOOL
    {
        Ok((Word { tag: a.tag, data: a.data | b.data }, BvmFlags::Null()))
    }
    else
    {
        bail!("{} is not an arithmetic type. Can't perform OR", a.tag);
    }
}

pub fn and(a: &Word, b: &Word) -> Result<AluResult>
{
    ensure_same_tag(a, b)?;

    if ARIMETHIC_TYPES.contains(&a.tag) || a.tag == TypeLabel::BOOL
    {
        Ok((Word { tag: a.tag, data: a.data & b.data }, BvmFlags::Null()))
    }
    else
    {
        bail!("{} is not an arithmetic type. Can't perform AND", a.tag);
    }
}
pub fn shl(a: &Word, b: &Word) -> Result<AluResult>
{
    ensure!(
        INTEGRAL_TYPES.contains(&b.tag) && !b.is_signed(),
        "Trying to shift by {} which is non-integer type and/or signed",
        b.tag
    );

    if ARIMETHIC_TYPES.contains(&a.tag)
    {
        let shift_amount: u40 = {
            let ret = b.data;
            if ret > u40::new(39)
            {
                return Ok((Word { tag: a.tag, data: ZERO }, BvmFlags::Null()));
            }
            ret
        };

        if a.tag == TypeLabel::UPACKED
        {
            if shift_amount > u40::new(7)
            {
                return Ok((Word { tag: a.tag, data: ZERO }, BvmFlags::Null()));
            }

            let mut y: Word = Word { tag: a.tag, data: u40::masked_new(0) };

            for i in 0..PACKED_LANES
            {
                let a_val = a.get_upacked(i).shl(shift_amount.value() as u32);
                y.set_upacked(a_val, i);
            }
            return Ok((y, BvmFlags::Null()));
        }
        else if a.tag == TypeLabel::SPACKED
        {
            if shift_amount > u40::new(7)
            {
                return Ok((Word { tag: a.tag, data: ZERO }, BvmFlags::Null()));
            }

            let mut y: Word = Word { tag: a.tag, data: u40::masked_new(0) };

            for i in 0..PACKED_LANES
            {
                let a_val = a.get_spacked(i).shl(shift_amount.value() as u32);
                y.set_spacked(a_val, i);
            }

            return Ok((y, BvmFlags::Null()));
        }

        Ok((Word { tag: a.tag, data: a.data.shl(shift_amount.value() as u32) }, BvmFlags::Null()))
    }
    else
    {
        bail!("{} is not an arimethic type. Can't perform SHL", a.tag);
    }
}

pub fn shr(a: &Word, b: &Word) -> Result<AluResult>
{
    ensure!(
        INTEGRAL_TYPES.contains(&b.tag) && !b.is_signed(),
        "Trying to shift by {} which is non-integer type and/or signed",
        b.tag
    );

    let shift_amount: u40 = {
        let ret = b.data;
        if ret > u40::new(39) && a.tag != TypeLabel::SPACKED
        {
            if a.is_signed() && a.get_i40() < i40::new(0)
            {
                // negative: -1 (all ones)
                return Ok((Word { tag: a.tag, data: u40::MAX }, BvmFlags::Null()));
            }
            return Ok((Word { tag: a.tag, data: ZERO }, BvmFlags::Null()));
        }
        ret
    };

    if ARIMETHIC_TYPES.contains(&a.tag)
    {
        if a.is_signed()
        {
            if a.tag == TypeLabel::SPACKED
            {
                let mut y: Word = Word { tag: a.tag, data: u40::masked_new(0) };

                if shift_amount > u40::new(7)
                {
                    for i in 0..PACKED_LANES
                    {
                        let lane: i8 = if a.get_spacked(i) < 0 { -1 } else { 0 };
                        y.set_spacked(lane, i);
                    }
                    return Ok((y, BvmFlags::Null()));
                }

                for i in 0..PACKED_LANES
                {
                    let a_val = a.get_spacked(i).shr(shift_amount.value() as u32);
                    y.set_spacked(a_val, i);
                }
                Ok((y, BvmFlags::Null()))
            }
            else
            {
                let a_val: i40 = a.get_i40().wrapping_shr(shift_amount.value() as u32);
                Ok((Word { tag: a.tag, data: u40::masked_new(a_val) }, BvmFlags::Null()))
            }
        }
        else
        {
            if a.tag == TypeLabel::UPACKED
            {
                if shift_amount > u40::new(7)
                {
                    return Ok((Word { tag: a.tag, data: ZERO }, BvmFlags::Null()));
                }

                let mut y: Word = Word { tag: a.tag, data: u40::masked_new(0) };

                for i in 0..PACKED_LANES
                {
                    let a_val = a.get_upacked(i).shr(shift_amount.value() as u32);
                    y.set_upacked(a_val, i);
                }

                Ok((y, BvmFlags::Null()))
            }
            else
            {
                Ok((Word { tag: a.tag, data: a.data.wrapping_shr(shift_amount.value() as u32) }, BvmFlags::Null()))
            }
        }
    }
    else
    {
        bail!("{} is not an arimethic type. Can't perform SHR", a.tag);
    }
}

pub fn mul(a: &Word, b: &Word) -> Result<(Word, BvmFlags)>
{
    use isa::types::labels::TypeLabel::*;

    ensure_same_tag(a, b)?;
    let tag = a.tag;

    fn fixed_mul(a: &Word, b: &Word, frac: u32) -> Result<(Word, BvmFlags)>
    {
        let a_signed: i80 = i80::new(a.get_i40().value() as i128);
        let b_signed: i80 = i80::new(b.get_i40().value() as i128);
        let p = a_signed.mul(b_signed);

        //Idea here is to round. If the bottom half of the new format is set we add atleast round up. This changes error from
        // [0,E] to [-E/2,E/2]

        let round_bit = (p >> (frac - 1)) & i80::new(1); //Check if the first bit beyond the truncation is set or not. Round up if, down if not.

        let y_before_clamp = (p >> frac) + round_bit;

        let y_clamped = y_before_clamp.clamp(i80::new(i40::MIN.into()), i80::new(i40::MAX.into()));

        Ok((Word { tag: a.tag, data: u40::masked_new(y_clamped) }, BvmFlags::Saturated(y_before_clamp != y_clamped)))
    }

    if ARIMETHIC_TYPES.contains(&a.tag)
    {
        match a.tag
        {
            UINT =>
            {
                let (y, overflow) = a.data.overflowing_mul(b.data);
                let data = if overflow { u40::MAX } else { y };
                Ok((Word { tag, data }, BvmFlags::Saturated(overflow)))
            }
            UMOD =>
            {
                let (data, wrap_flag) = a.data.overflowing_mul(b.data);
                Ok((Word { tag, data }, BvmFlags::ModularWrap(wrap_flag)))
            }
            SINT =>
            {
                let a_signed: i40 = a.get_i40();
                let b_signed: i40 = b.get_i40();

                let (wrapped, sat_flag) = a_signed.overflowing_mul(b_signed);

                let y: i40 = if sat_flag
                {
                    // true product is negative when the operand signs differ
                    if (a_signed.value() < 0) != (b_signed.value() < 0) { i40::MIN } else { i40::MAX }
                }
                else
                {
                    wrapped
                };

                let data = u40::masked_new(y.value() as u64);
                Ok((Word { tag: a.tag, data }, BvmFlags::Saturated(sat_flag)))
            }
            SMOD =>
            {
                let a_signed: i40 = a.get_i40();
                let b_signed: i40 = b.get_i40();

                let (y, overflow) = a_signed.overflowing_mul(b_signed);

                let data = u40::masked_new(y.value() as u64);
                Ok((Word { tag, data }, BvmFlags::ModularWrap(overflow)))
            }
            Q31_8 | Q23_16 | Q19_20 | Q15_24 | Q7_32 => fixed_mul(a, b, tag.get_fixed_frac()),
            UPACKED => Ok((a.apply_to_lane_unsigned(b, u8::saturating_mul), BvmFlags::Null())),
            SPACKED => Ok((a.apply_to_lane_signed(b, i8::saturating_mul), BvmFlags::Null())),
            BOOL => bail!("Non arimethic type. Cannot perform mul on bool"),
            INSTRUCTION | TAG | VIEWB | VIEWBW | VIEWL | FREE | INERT =>
            {
                panic!("Wrong control flow, system instructions")
            }
        }
    }
    else
    {
        panic!("what? - joe biden");
    }
}

// Multipies a * b and returns the upper bits [79:40]
// Inputs: a and b must tags of the same type, the result is of the same type.
pub fn mulh(a: &Word, b: &Word) -> Result<AluResult>
{
    use isa::types::labels::TypeLabel::*;
    ensure_same_tag(a, b)?;
    match a.tag
    {
        UINT | UMOD =>
        {
            let a_val = u80::new(a.get_u40().value() as u128);
            let b_val = u80::new(b.get_u40().value() as u128);
            let y_upper: u40 = u40::masked_new(a_val.saturating_mul(b_val) >> 40);
            let y = Word { tag: a.tag, data: y_upper };
            Ok((y, BvmFlags::Null()))
        }
        SINT | SMOD =>
        {
            let a_val = i80::new(a.get_i40().value() as i128);
            let b_val = i80::new(b.get_i40().value() as i128);
            let y_upper: u40 = u40::masked_new(a_val.saturating_mul(b_val) >> 40);
            let y = Word { tag: a.tag, data: y_upper };
            Ok((y, BvmFlags::Null()))
        }
        UPACKED =>
        {
            let mut y = Word { tag: a.tag, ..Default::default() };

            for i in 0..PACKED_LANES
            {
                let a_val: u16 = a.get_upacked(i) as u16;
                let b_val: u16 = b.get_upacked(i) as u16;
                let y_upper: u8 = u8::masked_new(a_val.saturating_mul(b_val) >> 8);
                y.set_upacked(y_upper, i);
            }

            Ok((y, BvmFlags::Null()))
        }
        SPACKED =>
        {
            let mut y = Word { tag: a.tag, ..Default::default() };

            for i in 0..PACKED_LANES
            {
                let a_val: i16 = a.get_spacked(i) as i16;
                let b_val: i16 = b.get_spacked(i) as i16;
                let y_upper: i8 = i8::masked_new(a_val.saturating_mul(b_val) >> 8);
                y.set_spacked(y_upper, i);
            }

            Ok((y, BvmFlags::Null()))
        }
        Q31_8 | Q23_16 | Q15_24 | Q7_32 | Q19_20 =>
        {
            bail!("Q format {} is not valid for MULH, use MUL", a.tag);
        }
        BOOL =>
        {
            bail!("BOOL is not valid for MULH");
        }
        INSTRUCTION | VIEWB | TAG | VIEWBW | VIEWL | INERT | FREE =>
        {
            bail!("{} is a system type you cannot do arimethic on it.", a.tag)
        }
    }
}

//( rd <- rs1  * rs2 + rs3)
// rd  <- a * b + c
pub fn mac(a: &Word, b: &Word, c: &Word) -> Result<AluResult>
{
    use isa::types::labels::TypeLabel::*;
    ensure_same_tag(a, b)?;
    ensure_same_tag(b, c)?;
    match a.tag
    {
        UINT | SINT =>
        {
            let (mult, sat_flag_mul) = mul(a, b)?;
            let (sum, sat_flag_add) = add(&mult, c)?;
            let sat_flag = match (sat_flag_add, sat_flag_mul)
            {
                (BvmFlags::Saturated(a), BvmFlags::Saturated(b)) => BvmFlags::Saturated(a || b),
                _others => unreachable!("You should not be here"),
            };

            Ok((sum, sat_flag))
        }
        UMOD | SMOD =>
        {
            let (mult, mod_flag_mul) = mul(a, b)?;
            let (sum, mod_flag_add) = add(&mult, c)?;
            let mod_flag = match (mod_flag_add, mod_flag_mul)
            {
                (BvmFlags::ModularWrap(a), BvmFlags::ModularWrap(b)) => BvmFlags::ModularWrap(a || b),
                _others => unreachable!("You should not be here. Flag was {:?}", _others),
            };
            Ok((sum, mod_flag))
        }
        Q31_8 | Q23_16 | Q19_20 | Q15_24 | Q7_32 =>
        {
            let (mult, sat_flag_mul) = mul(a, b)?;
            let (sum, sat_flag_add) = add(&mult, c)?;
            let sat_flag = match (sat_flag_add, sat_flag_mul)
            {
                (BvmFlags::Saturated(a), BvmFlags::Saturated(b)) => BvmFlags::Saturated(a || b),
                _others => unreachable!("You should not be here"),
            };
            Ok((sum, sat_flag))
        }
        SPACKED => todo!("Make this into a Frutgier Aero Instruction later"),
        UPACKED => todo!("Make this into a Frutgier Aero Instruction later"),
        BOOL => bail!("Bool is not a valid type for MAC!"),
        //
        FREE | INSTRUCTION | VIEWB | TAG | VIEWBW | VIEWL | INERT =>
        {
            bail!("{} is not an arithmetic type. Can't perform MAC", a.tag)
        }
    }
}

pub fn not(a: &Word) -> Result<AluResult>
{
    use isa::types::labels::TypeLabel::*;
    match a.tag
    {
        BOOL =>
        {
            if a.data.value() == 0
            {
                Ok((Word { tag: a.tag, data: ONE }, BvmFlags::Null()))
            }
            else if a.data.value() == 1
            {
                Ok((Word { tag: a.tag, data: ZERO }, BvmFlags::Null()))
            }
            else
            {
                panic!("BOOL is neither 1 or 0");
            }
        }
        UINT | UMOD | UPACKED | SINT | SMOD | Q31_8 | Q23_16 | Q19_20 | Q15_24 | Q7_32 | SPACKED =>
        {
            Ok((Word { tag: a.tag, data: !a.data }, BvmFlags::Null()))
        }
        FREE | INSTRUCTION | VIEWB | TAG | VIEWBW | VIEWL | INERT =>
        {
            bail!("{} is not an arithmetic type. Can't perform NOT", a.tag);
        }
    }
}

pub fn neg(a: &Word) -> Result<AluResult>
{
    use isa::types::labels::TypeLabel::*;

    ensure!(a.is_signed(), "Trying to negate an unsigned type {}", a.tag);

    match a.tag
    {
        BOOL =>
        {
            ensure!(a.data == ZERO || a.data == ONE);
            Ok((Word { tag: a.tag, data: !a.data }, BvmFlags::Null()))
        }
        SINT | SMOD | Q31_8 | Q23_16 | Q19_20 | Q15_24 | Q7_32 =>
        {
            Ok((Word { tag: a.tag, data: u40::masked_new(a.get_i40().wrapping_neg()) }, BvmFlags::Null()))
        }
        SPACKED =>
        {
            let mut y = Word { tag: SPACKED, data: ZERO };
            for i in 0..PACKED_LANES
            {
                let val = !a.get_spacked(i) + 1;
                y.set_spacked(val, i);
            }
            Ok((y, BvmFlags::Null()))
        }
        UINT | UMOD | UPACKED | INSTRUCTION | TAG | VIEWB | VIEWBW | VIEWL | FREE | INERT =>
        {
            bail!("Invalid type for negation: {}", a.tag);
        }
    }
}

pub fn slt(a: &Word, b: &Word) -> Result<AluResult>
{
    use isa::types::labels::TypeLabel::*;

    ensure_same_tag(a, b)?;

    let lt = match a.tag
    {
        UINT | UMOD => a.data < b.data,
        SINT | SMOD | Q31_8 | Q15_24 | Q19_20 | Q23_16 | Q7_32 => a.get_i40() < b.get_i40(),
        UPACKED | TAG | SPACKED | FREE | BOOL | INSTRUCTION | VIEWB | VIEWL | VIEWBW | INERT =>
        {
            bail!("{} is not valid for comparison by slt", a.tag)
        }
    };

    Ok((Word { tag: BOOL, data: u40::masked_new(lt as u64) }, BvmFlags::Null()))
}

pub fn sgt(a: &Word, b: &Word) -> Result<AluResult>
{
    use isa::types::labels::TypeLabel::*;

    ensure_same_tag(a, b)?;

    let lt = match a.tag
    {
        UINT | UMOD => a.data > b.data,
        SINT | SMOD | Q31_8 | Q15_24 | Q19_20 | Q23_16 | Q7_32 => a.get_i40() < b.get_i40(),
        UPACKED | TAG | SPACKED | FREE | BOOL | INSTRUCTION | VIEWB | VIEWL | VIEWBW | INERT =>
        {
            bail!("{} is not valid for comparison by sgt", a.tag)
        }
    };

    Ok((Word { tag: BOOL, data: u40::masked_new(lt as u64) }, BvmFlags::Null()))
}

pub fn seq(a: &Word, b: &Word) -> Result<AluResult>
{
    use isa::types::labels::TypeLabel::*;

    ensure_same_tag(a, b)?;

    let eq = match a.tag
    {
        UINT | UMOD | UPACKED | TAG | SINT | SMOD | SPACKED | Q31_8 | Q15_24 | Q19_20 | Q23_16 | Q7_32 | BOOL =>
        {
            a.data == b.data
        }
        FREE | INSTRUCTION | VIEWB | VIEWL | VIEWBW | INERT =>
        {
            bail!("{} is not valid for comparison", a.tag)
        }
    };

    Ok((Word { tag: BOOL, data: u40::masked_new(eq as u64) }, BvmFlags::Null()))
}

pub fn max(a: &Word, b: &Word) -> Result<AluResult>
{
    use isa::types::labels::TypeLabel::*;

    ensure_same_tag(a, b)?;

    match a.tag
    {
        UINT | UMOD => Ok((Word { tag: a.tag, data: a.data.max(b.data) }, BvmFlags::Null())),
        SINT | SMOD | Q31_8 | Q15_24 | Q19_20 | Q23_16 | Q7_32 =>
        {
            let y = a.get_i40().max(b.get_i40());
            Ok((Word { tag: a.tag, data: u40::masked_new(y) }, BvmFlags::Null()))
        }
        UPACKED =>
        {
            let mut y = Word { tag: a.tag, data: u40::masked_new(0) };

            for i in 0..PACKED_LANES
            {
                let a: u8 = a.get_upacked(i);
                let b: u8 = b.get_upacked(i);
                y.set_upacked(a.max(b), i);
            }

            Ok((y, BvmFlags::Null()))
        }
        SPACKED =>
        {
            let mut y = Word { tag: a.tag, data: u40::masked_new(0) };

            for i in 0..PACKED_LANES
            {
                let a: i8 = a.get_spacked(i);
                let b: i8 = b.get_spacked(i);
                y.set_spacked(a.max(b), i);
            }

            Ok((y, BvmFlags::Null()))
        }
        FREE | BOOL | INSTRUCTION | TAG | VIEWB | VIEWL | VIEWBW | INERT =>
        {
            bail!("{} is not valid for arithmetic", a.tag)
        }
    }
}

pub fn min(a: &Word, b: &Word) -> Result<AluResult>
{
    use isa::types::labels::TypeLabel::*;

    ensure_same_tag(a, b)?;

    match a.tag
    {
        UINT | UMOD => Ok((Word { tag: a.tag, data: a.data.min(b.data) }, BvmFlags::Null())),
        SINT | SMOD | Q31_8 | Q15_24 | Q19_20 | Q23_16 | Q7_32 =>
        {
            let y = a.get_i40().min(b.get_i40());
            Ok((Word { tag: a.tag, data: u40::masked_new(y) }, BvmFlags::Null()))
        }
        UPACKED =>
        {
            let mut y = Word { tag: a.tag, data: u40::masked_new(0) };

            for i in 0..PACKED_LANES
            {
                let a: u8 = a.get_upacked(i);
                let b: u8 = b.get_upacked(i);
                y.set_upacked(a.min(b), i);
            }

            Ok((y, BvmFlags::Null()))
        }
        SPACKED =>
        {
            let mut y = Word { tag: a.tag, data: u40::masked_new(0) };

            for i in 0..PACKED_LANES
            {
                let a: i8 = a.get_spacked(i);
                let b: i8 = b.get_spacked(i);
                y.set_spacked(a.min(b), i);
            }

            Ok((y, BvmFlags::Null()))
        }

        FREE | BOOL | INSTRUCTION | TAG | VIEWB | VIEWL | VIEWBW | INERT =>
        {
            bail!("{} is not valid for arithmetic", a.tag)
        }
    }
}

/*
a packed to insert : UPACKED/SPACKED
b index : UMOD/UINT
c value to insert  UMOD/UINT/SINT/SMOD
*/
pub fn insert_byte(a: &Word, b: &Word, c: &Word) -> Result<AluResult>
{
    const INDEX_RANGE: std::ops::RangeInclusive<u64> = 0..=PACKED_LANES;
    use isa::types::TypeLabel::*;

    ensure!(a.tag == UPACKED || a.tag == SPACKED, "Trying to insert into packed but is not packed is {}", a.tag);
    ensure!(b.tag == UMOD || b.tag == UINT, "Trying to index packed by non UMOD/UNIT type, got {}", b.tag);
    ensure!(
        INDEX_RANGE.contains(&b.data.value()),
        "Index is out of range: {} for extracting into a {}",
        b.data.value(),
        UPACKED
    );
    ensure!(INTEGRAL_TYPES.contains(&c.tag), "Trying to insert by non Intergrals type, gpt {}", c.tag);

    match a.tag
    {
        UPACKED =>
        {
            ensure!(
                U8_RANGE.contains(&c.data.value()),
                "Value is out of range: '{}' for inserting into a '{}'",
                c.data.value(),
                UPACKED
            );
            let mut ret = *a;
            ret.set_upacked(c.data.value().try_into().unwrap(), b.data.value());
            Ok((ret, Null()))
        }
        SPACKED =>
        {
            ensure!(
                I8_RANGE.contains(&(c.get_i40().value())),
                "Value is out of range: {} for inserting into a {}",
                c.data.value(),
                SPACKED
            );
            let mut ret = *a;
            ret.set_spacked(c.get_i40().value() as i8, b.data.value());
            Ok((ret, Null()))
        }
        FREE | UINT | SINT | UMOD | SMOD | TAG | BOOL | Q31_8 | Q23_16 | Q19_20 | Q15_24 | Q7_32 | VIEWB | VIEWBW
        | VIEWL | INSTRUCTION | INERT => bail!("{} is not valid for insert bytes.", a.tag),
    }
}

/*
a packed to extract: UPACKED/SPACKED
b index : UMOD/UINT
y output: UINT
*/

pub fn extract_byte(a: &Word, b: &Word) -> Result<AluResult>
{
    const INDEX_RANGE: std::ops::RangeInclusive<u64> = 0..=PACKED_LANES;
    use isa::types::TypeLabel::*;

    ensure!(a.tag == UPACKED || a.tag == SPACKED, "Trying to insert into packed but is not packed is {}", a.tag);

    ensure!(b.tag == UMOD || b.tag == UINT, "Trying to index packed by non UMOD/UNIT type, got {}", b.tag);

    ensure!(
        INDEX_RANGE.contains(&b.data.value()),
        "Index is out of range: {} FOR EXtracting into a {}",
        b.data.value(),
        UPACKED
    );

    match a.tag
    {
        UPACKED =>
        {
            let y: u40 = u40::new(a.get_upacked(b.data.value()).into());
            let y_word = Word { tag: UINT, data: y };
            Ok((y_word, Null()))
        }
        SPACKED =>
        {
            let y: u40 = u40::masked_new(a.get_spacked(b.data.value()));
            let y_word = Word { tag: SINT, data: y };
            Ok((y_word, Null()))
        }
        FREE | UINT | SINT | UMOD | SMOD | TAG | BOOL | Q31_8 | Q23_16 | Q19_20 | Q15_24 | Q7_32 | VIEWB | VIEWBW
        | VIEWL | INSTRUCTION | INERT => bail!("{} is not valid for extract bytes.", a.tag),
    }
}
/// Performs division a/b. Types must be the same for this. Returns the dividend floored. so 5/2 = 2.
/// Type equality is enforced
pub fn div(a: &Word, b: &Word) -> Result<AluResult>
{
    ensure_same_tag(a, b)?;
    fn fixed_div(a: &u40, b: &u40, frac: u32) -> (u40, bool)
    {
        fn u40_to_i64(a: &u40) -> i64
        {
            i40::masked_new(a.value()).value()
        }

        //Shifting left is to add a guard bit
        let n_a = i80::masked_new(u40_to_i64(a) as i128).shl(1);
        let n_b = i80::masked_new(u40_to_i64(b) as i128).shl(1);
        let n_c = (n_a.shl(frac + 1)) / n_b;
        //The most subtle bug ever. This was buggy before if you just blindly add the round bit.
        //The issue is that for negative results with a fractional remainder >0.5 the guard bit is set (such as -5.7)
        //The shr for negatives only already correctly rounds to -6 so adding the guard bit double rounds
        // -5.57 -> -6 -> -5 X wrong
        // -5.57 -> -6 STOP its correct
        let round_bit = if n_c >= i80::new(0) { n_c & i80::new(1) } else { i80::new(0) };

        let n_c = n_c.shr(1) + round_bit;

        let n_c_clamped = n_c.clamp(i40::MIN.into(), i40::MAX.into());
        //Now with its shifted right we can clamp at i40s range
        (u40::masked_new(n_c_clamped), n_c_clamped != n_c)
    }

    use isa::TypeLabel::*;
    match a.tag
    {
        UINT =>
        {
            let a_val = a.get_u40();
            let b_val = b.get_u40();
            ensure!(b_val != ZERO, "Division by zero!");
            let y = Word { tag: a.tag, data: a_val.saturating_div(b_val) };
            Ok((y, BvmFlags::Saturated(false)))
        }
        UMOD =>
        {
            let a_val = a.get_u40();
            let b_val = b.get_u40();
            ensure!(b_val != ZERO, "Division by zero!");
            let (y_val, mod_flag) = a_val.overflowing_div(b_val);
            let y = Word { tag: a.tag, data: y_val };
            Ok((y, BvmFlags::ModularWrap(mod_flag)))
        }
        SINT =>
        {
            let a_val = a.get_i40();
            let b_val = b.get_i40();
            ensure!(b_val != i40::new(0), "Division by zero!");
            let (y_val, y_wrap) = (a_val.saturating_div(b_val), a_val.wrapping_div(b_val));
            let sat_flag = y_val != y_wrap;
            Ok((Word { tag: a.tag, data: u40::masked_new(y_val) }, BvmFlags::Saturated(sat_flag)))
        }
        SMOD =>
        {
            let a_val = a.get_i40();
            let b_val = b.get_i40();
            ensure!(b_val != i40::new(0), "Division by zero!");
            let (y_val, y_wrap) = (a_val.saturating_div(b_val), a_val.wrapping_div(b_val));
            let mod_flag = y_val != y_wrap;
            Ok((Word { tag: a.tag, data: u40::masked_new(y_wrap) }, BvmFlags::ModularWrap(mod_flag)))
        }
        UPACKED =>
        {
            for u in b.as_upacked_array()
            {
                ensure!(u != 0);
            }
            Ok((a.apply_to_lane_unsigned(b, u8::saturating_div), BvmFlags::Null()))
        }
        SPACKED =>
        {
            for u in b.as_spacked_array()
            {
                ensure!(u != 0);
            }
            Ok((a.apply_to_lane_signed(b, i8::saturating_div), BvmFlags::Null()))
        }
        Q31_8 | Q23_16 | Q19_20 | Q15_24 | Q7_32 =>
        {
            ensure!(b.data != ZERO, "Fixed divison by zero!");
            let (y_data, sat_flag) = fixed_div(&a.data, &b.data, a.tag.get_fixed_frac());
            Ok((Word { tag: a.tag, data: y_data }, BvmFlags::Saturated(sat_flag)))
        }
        FREE | VIEWB | BOOL | VIEWBW | TAG | VIEWL | INSTRUCTION | INERT =>
        {
            bail!("{} is not an arithmetic type. Can't perform division", a.tag)
        }
    }
}
pub fn rem(_a: &Word, _b: &Word) -> Result<AluResult>
{
    todo!()
}

//Converts the Word a to the type b.
// Example CONVERT R3, R2, UINT
pub fn convert(a: &Word, b: &Word) -> Result<AluResult>
{
    const SINT: (bool, bool) = (true, true);
    const SMOD: (bool, bool) = (true, false);
    const UINT: (bool, bool) = (false, true);
    const UMOD: (bool, bool) = (false, false);

    let source_word = a;

    use isa::TypeGroup::*;
    let (source_type, target_type) = (source_word.tag, b.get_convert_target_label()?);
    let (source_group, target_group) = (TypeGroup::try_from(source_type)?, TypeGroup::try_from(target_type)?);
    let mut converted_word = Word { tag: target_type, ..Default::default() };
    let source_data = source_word.data;

    //Sign extension bug here or something
    let result = match (source_group, target_group)
    {
        (Fixed { frac: frac_a }, Fixed { frac: frac_b }) =>
        {
            // 8 -> 20 := << 12
            // 20 -> 8 := >> 12
            let shift_amount = (frac_a as i32) - (frac_b as i32);
            if shift_amount < 0
            {
                converted_word.data = source_word.data << shift_amount.abs();
            }
            else
            {
                converted_word.data = source_word.data >> shift_amount;
            }
            (converted_word, BvmFlags::Null())
        }
        (Fixed { frac }, Integral { signed: _, sat: _ }) =>
        {
            let round_bit = (source_word.data >> (frac - 1)) & u40::new(1);
            converted_word.data = (source_word.data >> frac) + round_bit;
            (converted_word, BvmFlags::Null())
        }
        (Fixed { frac: _ }, Packed { signed: _ }) =>
        {
            bail!("Cannot Fixed type {source_type} to packed type {target_type}")
        }
        (Fixed { frac: _ }, Bool) =>
        {
            converted_word.data = source_data.clamp(ZERO, ONE);
            (converted_word, BvmFlags::Null())
        }
        (Fixed { frac: _ }, Free) | (Fixed { frac: _ }, Inert) =>
        {
            converted_word.data = ZERO;
            (converted_word, BvmFlags::Null())
        }
        (Integral { signed, sat }, Fixed { frac }) => match (signed, sat)
        {
            SINT =>
            {
                todo!()
            }
            SMOD => todo!(),
            UINT =>
            {
                let buff: u128 = (source_data.value() as u128) << (frac as u128);
                let sat = (buff >> 40) > 0;
                let buff = buff.min(u40::MAX.value() as u128);
                converted_word.data = u40::masked_new(buff);
                (converted_word, BvmFlags::Saturated(sat))
            }
            UMOD =>
            {
                let buff: u128 = (source_data.value() as u128) << (frac as u128);
                let wrapped = (buff >> 40) > 0;
                converted_word.data = u40::masked_new(buff);
                (converted_word, BvmFlags::ModularWrap(wrapped))
            }
        },
        (Integral { signed: _signed_a, sat: _sat_a }, Integral { signed: _signed_b, sat: _sat_b }) => todo!(),
        (Integral { signed: _signed_a, sat: _ }, Packed { signed: _signed_b }) =>
        {
            //Retag
            converted_word.tag = target_type;
            converted_word.data = source_data;
            (converted_word, BvmFlags::Null())
        }
        (Integral { signed: _, sat: _ }, Bool) =>
        {
            //Clamp
            converted_word.data = source_data.clamp(ZERO, ONE);
            (converted_word, BvmFlags::Null())
        }
        (Integral { signed: _, sat: _ }, Free) =>
        {
            //Zero
            converted_word.data = ZERO;
            converted_word.tag = target_type;
            (converted_word, BvmFlags::Null())
        }
        (Integral { signed: _, sat: _ }, Inert) =>
        {
            //Zero
            converted_word.data = ZERO;
            converted_word.tag = target_type;
            (converted_word, BvmFlags::Null())
        }
        (Packed { signed: _ }, Fixed { frac: _ }) => bail!("Cannot convert packed to fixed!"),
        (Packed { signed: _packed_is_signed }, Integral { signed: _int_is_signedd, sat: _int_is_sat }) =>
        {
            converted_word.data = source_data;
            converted_word.tag = target_type;
            (converted_word, BvmFlags::Null())
        }
        (Packed { signed: _signed_a }, Packed { signed: _signed_b }) => todo!(),
        (Packed { signed: _ }, Bool) => todo!(),
        (Packed { signed: _ }, Free) => todo!(),
        (Packed { signed: _ }, Inert) => todo!(),
        (Bool, Fixed { frac: _ }) => todo!(),
        (Bool, Integral { signed: _, sat: _ }) => todo!(),
        (Bool, Packed { signed: _ }) => todo!(),
        (Bool, Bool) => todo!(),
        (Bool, Free) => todo!(),
        (Bool, Inert) => todo!(),
        (Free, Fixed { frac: _ }) => todo!(),
        (Free, Integral { signed: _, sat: _ }) => todo!(),
        (Free, Packed { signed: _ }) => todo!(),
        (Free, Bool) => todo!(),
        (Free, Free) => todo!(),
        (Free, Inert) => todo!(),
        (Inert, Fixed { frac: _ }) => todo!(),
        (Inert, Integral { signed: _, sat: _ }) => todo!(),
        (Inert, Packed { signed: _ }) => todo!(),
        (Inert, Bool) => todo!(),
        (Inert, Free) => todo!(),
        (Inert, Inert) => (*source_word, BvmFlags::Null()),
        (Fixed { frac: _ }, Tag)
        | (Integral { signed: _, sat: _ }, Tag)
        | (Packed { signed: _ }, Tag)
        | (Bool, Tag)
        | (Free, Tag)
        | (Inert, Tag) => bail!("You cannot convert '{source_type}' to a tag!"),
        (Tag, Fixed { frac }) => todo!(),
        (Tag, Integral { signed, sat }) => todo!(),
        (Tag, Packed { signed }) => todo!(),
        (Tag, Bool) => todo!(),
        (Tag, Free) => todo!(),
        (Tag, Inert) => todo!(),
        (Tag, Tag) => todo!(),
    };
    Ok(result)
}

pub(crate) fn tageq(a: &Word, b: &Word) -> Result<AluResult>
{
    Ok((Word { tag: TypeLabel::BOOL, data: u40::new((a.tag == b.tag) as u64) }, BvmFlags::Null()))
}

//Format is sel rd, rs1, rs2, rs3
//rs1 is a bool and rs2/rs3 can be any types. If rs1 is TRUE output is rs2 else rs3
pub(crate) fn sel(a: &Word, b: &Word, c: &Word) -> Result<AluResult>
{
    if a.data.value() != 0 { Ok((*b, BvmFlags::Null())) } else { Ok((*c, BvmFlags::Null())) }
}

pub(crate) fn tagof(a: &Word) -> Result<AluResult>
{
    Ok((Word { tag: TypeLabel::TAG, data: u40::new(a.tag.into()) }, BvmFlags::Null()))
}

pub(crate) fn clz(a: &Word) -> Result<AluResult>
{
    todo!();
}
