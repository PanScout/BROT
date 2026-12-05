use std::ops::Mul;
use std::ops::Shl;
use std::ops::Shr;

use anyhow::Ok;
use arbitrary_int::prelude::*;
use arbitrary_int::{i40, u40};
use isa::constants::*;

use isa::types::TypeLabel;
use isa::types::Word;

use anyhow::{Result, bail, ensure};

use crate::BvmFlags;
use crate::BvmFlags::Null;

pub type AluResult = (Word, BvmFlags);

fn ensure_same_tag(a: &Word, b: &Word) -> Result<()>
{
    ensure!(a.tag == b.tag, "Tags of a and b don't match in ALU: {} and {}", <&str>::from(a.tag), <&str>::from(b.tag));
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
            let (data, sat_flag) = a.data.overflowing_add(b.data);
            let y_word = Word { tag: a.tag, data };
            Ok((y_word, BvmFlags::ModularWrap(sat_flag)))
        }
        UPACKED =>
        {
            let mut y = Word { tag: a.tag, data: u40::masked_new(0) };

            for i in 0..=4
            {
                let a: u8 = a.get_upacked(i);
                let b: u8 = b.get_upacked(i);
                let sum: u8 = a.saturating_add(b);
                y.set_upacked(sum, i);
            }

            Ok((y, BvmFlags::Null()))
        }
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
        SPACKED =>
        {
            let mut y: Word = Word { tag: a.tag, data: u40::masked_new(0) };

            for i in 0..=4
            {
                let a: i8 = a.get_spacked(i);
                let b: i8 = b.get_spacked(i);
                let sum: i8 = a.saturating_add(b);
                y.set_spacked(sum, i);
            }
            Ok((y, BvmFlags::Null()))
        }
        FREE | BOOL | INSTRUCTION | VIEWB | VIEWL | VIEWBW | INERT =>
        {
            bail!("{} is not valid for arithmetic", <&str>::from(a.tag))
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
        UPACKED =>
        {
            let mut y: Word = Word { tag: a.tag, data: u40::masked_new(0) };

            for i in 0..=4
            {
                //Extract each of the 5 bytes
                let a: u8 = a.get_upacked(i);
                let b: u8 = b.get_upacked(i);
                let diff: u8 = a.saturating_sub(b);
                y.set_upacked(diff, i);
            }
            Ok((y, BvmFlags::Null()))
        }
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
        SPACKED =>
        {
            let mut y: Word = Word { tag: a.tag, data: u40::masked_new(0) };

            for i in 0..=4
            {
                //Extract each of the 5 bytes
                let a: i8 = a.get_spacked(i);
                let b: i8 = b.get_spacked(i);
                let diff: i8 = a.saturating_sub(b);
                y.set_spacked(diff, i);
            }
            Ok((y, BvmFlags::Null()))
        }
        FREE | BOOL | INSTRUCTION | VIEWB | VIEWBW | VIEWL | INERT =>
        {
            bail!("{} is not valid for arithmetic", <&str>::from(a.tag));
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
        bail!("{} is not an arithmetic type. Can't perform XOR", <&str>::from(a.tag));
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
        bail!("{} is not an arithmetic type. Can't perform OR", <&str>::from(a.tag));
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
        bail!("{} is not an arithmetic type. Can't perform AND", <&str>::from(a.tag));
    }
}
pub fn shl(a: &Word, b: &Word) -> Result<AluResult>
{
    ensure!(
        INTEGRAL_TYPES.contains(&b.tag) && !b.is_signed(),
        "Trying to shift by {} which is non-integer type and/or signed",
        <&str>::from(b.tag)
    );

    if ARIMETHIC_TYPES.contains(&a.tag)
    {
        let shift_amount: u40 = {
            let ret = b.data;
            if ret > u40::new(39)
            {
                return Ok((Word { tag: a.tag, data: u40::new(0) }, BvmFlags::Null()));
            }
            ret
        };

        if a.tag == TypeLabel::UPACKED
        {
            if shift_amount > u40::new(7)
            {
                return Ok((Word { tag: a.tag, data: u40::new(0) }, BvmFlags::Null()));
            }

            let mut y: Word = Word { tag: a.tag, data: u40::masked_new(0) };

            for i in 0..=4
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
                return Ok((Word { tag: a.tag, data: u40::new(0) }, BvmFlags::Null()));
            }

            let mut y: Word = Word { tag: a.tag, data: u40::masked_new(0) };

            for i in 0..=4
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
        bail!("{} is not an arimethic type. Can't perform SHL", <&str>::from(a.tag));
    }
}

pub fn shr(a: &Word, b: &Word) -> Result<AluResult>
{
    ensure!(
        INTEGRAL_TYPES.contains(&b.tag) && !b.is_signed(),
        "Trying to shift by {} which is non-integer type and/or signed",
        <&str>::from(b.tag)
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
            return Ok((Word { tag: a.tag, data: u40::new(0) }, BvmFlags::Null()));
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
                    for i in 0..=4
                    {
                        let lane: i8 = if a.get_spacked(i) < 0 { -1 } else { 0 };
                        y.set_spacked(lane, i);
                    }
                    return Ok((y, BvmFlags::Null()));
                }

                for i in 0..=4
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
                    return Ok((Word { tag: a.tag, data: u40::new(0) }, BvmFlags::Null()));
                }

                let mut y: Word = Word { tag: a.tag, data: u40::masked_new(0) };

                for i in 0..=4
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
        bail!("{} is not an arimethic type. Can't perform SHR", <&str>::from(a.tag));
    }
}

pub fn mul(a: &Word, b: &Word) -> Result<(Word, BvmFlags)>
{
    use isa::types::labels::TypeLabel::*;

    ensure_same_tag(a, b)?;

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

        if y_before_clamp != y_clamped
        {
            return Ok((Word { tag: a.tag, data: u40::masked_new(y_clamped) }, BvmFlags::Saturated(true)));
        }

        Ok((Word { tag: a.tag, data: u40::masked_new(y_clamped) }, BvmFlags::Saturated(false)))
    }

    if ARIMETHIC_TYPES.contains(&a.tag)
    {
        match a.tag
        {
            UINT =>
            {
                let (y, overflow) = a.data.overflowing_mul(b.data);
                let data = if overflow { u40::MAX } else { y };
                Ok((Word { tag: a.tag, data }, BvmFlags::Saturated(overflow)))
            }
            UMOD =>
            {
                let (data, wrap_flag) = a.data.overflowing_mul(b.data);
                Ok((Word { tag: a.tag, data }, BvmFlags::ModularWrap(wrap_flag)))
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
                Ok((Word { tag: a.tag, data }, BvmFlags::Saturated(overflow)))
            }
            Q31_8 => fixed_mul(a, b, 8),
            Q23_16 => fixed_mul(a, b, 16),
            Q19_20 => fixed_mul(a, b, 20),
            Q15_24 => fixed_mul(a, b, 24),
            Q7_32 => fixed_mul(a, b, 32),
            UPACKED =>
            {
                let mut y = Word { tag: a.tag, ..Default::default() };

                for i in 0..=4
                {
                    let val = a.get_upacked(i).saturating_mul(b.get_upacked(i));
                    y.set_upacked(val, i);
                }
                Ok((y, BvmFlags::Saturated(false)))
            }
            SPACKED =>
            {
                let mut y = Word { tag: a.tag, ..Default::default() };

                for i in 0..=4
                {
                    let val = a.get_spacked(i).saturating_mul(b.get_spacked(i));
                    y.set_spacked(val, i);
                }
                Ok((y, BvmFlags::Saturated(false)))
            }
            BOOL => bail!("Non arimethic type. Cannot perform mul on bool"),
            INSTRUCTION | VIEWB | VIEWBW | VIEWL | FREE | INERT => panic!("Wrong control flow, system instructions"),
        }
    }
    else
    {
        panic!("what? - joe biden");
    }
}

pub fn mulh(a: &Word, b: &Word) -> Result<AluResult>
{
    use isa::types::labels::TypeLabel::*;
    ensure_same_tag(a, b)?;
    match a.tag
    {
        FREE => todo!(),
        UINT => todo!(),
        UMOD => todo!(),
        UPACKED => todo!(),
        BOOL => todo!(),
        SINT => todo!(),
        SMOD => todo!(),
        Q31_8 => todo!(),
        Q23_16 => todo!(),
        Q15_24 => todo!(),
        Q7_32 => todo!(),
        SPACKED => todo!(),
        INSTRUCTION => todo!(),
        VIEWB => todo!(),
        VIEWBW => todo!(),
        VIEWL => todo!(),
        INERT => todo!(),
        Q19_20 => todo!(),
    }
}

//( rd <- rs1  * rs2 + rs3)
// rd  <- a * b + c
pub fn mac(a: &Word, b: &Word, c: &Word) -> Result<AluResult>
{
    use isa::types::labels::TypeLabel::*;
    ensure_same_tag(a, b)?;
    match a.tag
    {
        UINT | SINT =>
        {
            let (mult, _sat_flag) = mul(a, b)?;
            let (sum, sat_flag) = add(&mult, c)?;
            Ok((sum, sat_flag))
        }
        UMOD | SMOD =>
        {
            let (mult, _mod_flag) = mul(a, b)?;
            let (sum, mod_flag) = add(&mult, c)?;
            Ok((sum, mod_flag))
        }
        Q31_8 | Q23_16 | Q19_20 | Q15_24 | Q7_32 =>
        {
            let (mult, _sat_flag) = mul(a, b)?;
            let (sum, sat_flag) = add(&mult, c)?;
            Ok((sum, sat_flag))
        }
        SPACKED => todo!(),
        UPACKED => todo!(),
        BOOL => bail!("Bool is not a valid type for MAC!"),
        //
        FREE | INSTRUCTION | VIEWB | VIEWBW | VIEWL | INERT => unreachable!("System Types! in MAC?"),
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
                Ok((Word { tag: a.tag, data: u40::new(1) }, BvmFlags::Null()))
            }
            else if a.data.value() == 1
            {
                Ok((Word { tag: a.tag, data: u40::new(0) }, BvmFlags::Null()))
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
        FREE | INSTRUCTION | VIEWB | VIEWBW | VIEWL | INERT =>
        {
            panic!("System type, wrong control flow into NOT alu function.")
        }
    }
}

pub fn neg(a: &Word) -> Result<AluResult>
{
    use isa::types::labels::TypeLabel::*;

    ensure!(a.is_signed(), "Trying to negate an unsigned type {}", <&str>::from(a.tag));

    match a.tag
    {
        BOOL =>
        {
            ensure!(a.data == u40::new(0) || a.data == u40::new(1));
            Ok((Word { tag: a.tag, data: !a.data }, BvmFlags::Null()))
        }
        SINT | SMOD | Q31_8 | Q23_16 | Q19_20 | Q15_24 | Q7_32 =>
        {
            Ok((Word { tag: a.tag, data: u40::new(0).wrapping_sub(a.data) }, BvmFlags::Null()))
        }
        SPACKED =>
        {
            let mut y = Word { tag: SPACKED, data: u40::new(0) };
            for i in 0..=4
            {
                let val = !a.get_spacked(i) - 1;
                y.set_spacked(val, i);
            }
            Ok((y, BvmFlags::Null()))
        }
        UINT | UMOD | UPACKED | INSTRUCTION | VIEWB | VIEWBW | VIEWL | FREE | INERT =>
        {
            bail!("Invalid type for negation: {}", <&str>::from(a.tag));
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
        UPACKED | SPACKED | FREE | BOOL | INSTRUCTION | VIEWB | VIEWL | VIEWBW | INERT =>
        {
            bail!("{} is not valid for comparison", <&str>::from(a.tag))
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
        UINT | UMOD | UPACKED | SINT | SMOD | SPACKED | Q31_8 | Q15_24 | Q19_20 | Q23_16 | Q7_32 | BOOL =>
        {
            a.data == b.data
        }
        FREE | INSTRUCTION | VIEWB | VIEWL | VIEWBW | INERT =>
        {
            bail!("{} is not valid for comparison", <&str>::from(a.tag))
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

            for i in 0..=4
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

            for i in 0..=4
            {
                let a: i8 = a.get_spacked(i);
                let b: i8 = b.get_spacked(i);
                y.set_spacked(a.max(b), i);
            }

            Ok((y, BvmFlags::Null()))
        }
        FREE | BOOL | INSTRUCTION | VIEWB | VIEWL | VIEWBW | INERT =>
        {
            bail!("{} is not valid for arithmetic", <&str>::from(a.tag))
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

            for i in 0..=4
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

            for i in 0..=4
            {
                let a: i8 = a.get_spacked(i);
                let b: i8 = b.get_spacked(i);
                y.set_spacked(a.min(b), i);
            }

            Ok((y, BvmFlags::Null()))
        }

        FREE | BOOL | INSTRUCTION | VIEWB | VIEWL | VIEWBW | INERT =>
        {
            bail!("{} is not valid for arithmetic", <&str>::from(a.tag))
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
    const INDEX_RANGE: std::ops::RangeInclusive<u64> = 0..=4;
    use isa::types::TypeLabel::*;
    ensure!(
        a.tag == UPACKED || a.tag == SPACKED,
        "Trying to insert into packed but is not packed is {}",
        <&str>::from(a.tag)
    );
    ensure!(
        b.tag == UMOD || b.tag == UINT,
        "Trying to index packed by non UMOD/UNIT type, got {}",
        <&str>::from(b.tag)
    );
    ensure!(
        INDEX_RANGE.contains(&b.data.value()),
        "Index is out of range: {} for extracting into a {}",
        b.data.value(),
        <&str>::from(UPACKED)
    );
    ensure!(INTEGRAL_TYPES.contains(&c.tag), "Trying to insert by non Intergrals type, gpt {}", <&str>::from(c.tag));
    match a.tag
    {
        UPACKED =>
        {
            ensure!(
                U8_RANGE.contains(&c.data.value()),
                "Value is out of range: '{}' for inserting into a '{}'",
                c.data.value(),
                <&str>::from(UPACKED)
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
                <&str>::from(SPACKED)
            );
            let mut ret = *a;
            ret.set_spacked(c.get_i40().value() as i8, b.data.value());
            Ok((ret, Null()))
        }
        FREE | UINT | SINT | UMOD | SMOD | BOOL | Q31_8 | Q23_16 | Q19_20 | Q15_24 | Q7_32 | VIEWB | VIEWBW | VIEWL
        | INSTRUCTION | INERT => panic!("Panic in insert_bytes"),
    }
}

/*
a packed to extract: UPACKED/SPACKED
b index : UMOD/UINT
y output: UINT
*/

pub fn extract_byte(a: &Word, b: &Word) -> Result<AluResult>
{
    const INDEX_RANGE: std::ops::RangeInclusive<u64> = 0..=4;
    use isa::types::TypeLabel::*;

    ensure!(
        a.tag == UPACKED || a.tag == SPACKED,
        "Trying to insert into packed but is not packed is {}",
        <&str>::from(a.tag)
    );
    ensure!(
        b.tag == UMOD || b.tag == UINT,
        "Trying to index packed by non UMOD/UNIT type, got {}",
        <&str>::from(b.tag)
    );
    ensure!(
        INDEX_RANGE.contains(&b.data.value()),
        "Index is out of range: {} for extracting into a {}",
        b.data.value(),
        <&str>::from(UPACKED)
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
            let y: u40 = u40::new(a.get_upacked(b.data.value()).into());
            let y_word = Word { tag: UINT, data: y };
            Ok((y_word, Null()))
        }
        FREE | UINT | SINT | UMOD | SMOD | BOOL | Q31_8 | Q23_16 | Q19_20 | Q15_24 | Q7_32 | VIEWB | VIEWBW | VIEWL
        | INSTRUCTION | INERT => todo!(),
    }
}
/// Performs division a/b. Types must be the same for this. Returns the quotient minus remainder for intergral types and for fixed types it returns
/// just the normal divison to the corresponding fixed types precision. Does not work with bools,
///
pub fn div(a: &Word, b: &Word) -> Result<AluResult>
{
    use isa::types::TypeLabel::*;
    ensure_same_tag(a, b)?;
    match a.tag
    {
        FREE => todo!(),
        UINT => todo!(),
        SINT => todo!(),
        UMOD => todo!(),
        SMOD => todo!(),
        UPACKED => todo!(),
        SPACKED => todo!(),
        Q31_8 => todo!(),
        Q23_16 => todo!(),
        Q19_20 => todo!(),
        Q15_24 => todo!(),
        Q7_32 => todo!(),
        BOOL => todo!(),
        VIEWB | VIEWBW | VIEWL | INSTRUCTION | INERT => unreachable!("The unreachable reached in div?"),
    }
}
//Converts the Word a to the type b.
// Example CONVERT R3, R2, UINT
pub(crate) fn convert(_a: &Word, _b: TypeLabel) -> Result<AluResult>
{
    todo!();
}

pub(crate) fn r#mod(_a: &Word, _b: &Word) -> Result<AluResult>
{
    todo!()
}
