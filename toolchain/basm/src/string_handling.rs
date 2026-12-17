//Take a path buffer and return a list of instructions paired with its original line numbers.

use std::str::FromStr;

use arbitrary_int::traits::Integer;
use arbitrary_int::{u5, u18, u23, u40};
use isa::ImmTypeLabel::{SPACKED, UPACKED};
use isa::constants::{
    MAX_OP_COUNT, SIGNED_FULL_RANGE, SIGNED_LONG_RANGE, SIGNED_SHORT_RANGE, UNSIGNED_FULL_RANGE, UNSIGNED_LONG_RANGE,
    UNSIGNED_SHORT_RANGE, VALID_OP_COUNTS,
};
use isa::types::ArgCount::{Four, Three, Two};
use isa::types::{Imm, ImmTypeLabel, ImmVal, InstructionLabel, Operands, TokenStruct};

use anyhow::{Context, Result, bail, ensure};
use smallvec::SmallVec;

#[derive(Debug, Clone)]
pub struct SourceLine<'a>
{
    pub line_num: usize,
    pub instruction: &'a str,
}

pub fn read_input(input_path: &str) -> Result<String>
{
    let mut source_string =
        std::fs::read_to_string(input_path).with_context(|| format!("Failed to read input file '{}'", input_path))?;

    ensure!(source_string.is_ascii(), "Source file can only contain ASCII characters!");

    for line in source_string.lines()
    {
        if let Some(_include_path) = line.strip_prefix('#')
        {
            unimplemented!("Includes not done yet");
        }
    }

    source_string.make_ascii_uppercase();
    Ok(source_string)
}

pub fn clean_input(source_str: &str) -> Result<Vec<SourceLine<'_>>>
{
    //let mut source_string = std::fs::read_to_string(input_path)?;
    //source_string.make_ascii_uppercase();

    let file_as_vec: Vec<SourceLine> = source_str
        .lines()
        .map(|s| s.trim_ascii())
        .enumerate()
        .map(|(b, a)| (a, b + 1))
        .map(|(s, l)| {
            let s = s.split_once(r"//").unwrap_or((s, "")).0.trim_ascii();
            (s, l)
        })
        .map(|(s, l)| (s.strip_suffix(';').unwrap_or(s).trim_ascii(), l))
        .filter(|(s, _l)| !(*s).is_empty() || !((*s).chars().all(char::is_whitespace)))
        .map(|(s, l)| SourceLine { line_num: l, instruction: s })
        .collect();

    ensure!(!&file_as_vec.is_empty(), "File is empty or just comments!");

    for SourceLine { instruction, line_num } in &file_as_vec
    {
        ensure!(!instruction.starts_with('#'), "Line {line_num}: includes not implemented yet");
        assert!(!instruction.is_empty(), "An empty line fell through from line '{line_num}'! This is a bug");
    }

    Ok(file_as_vec)
}
//Break the string form of an instruction into a struct of enums and ints.
pub fn tokenize_instruction(instruction: &str) -> Result<TokenStruct>
{
    use smallvec::SmallVec;

    fn parse_register_r(s: &str) -> Result<u5>
    {
        let reg: u5 = u5::try_new(
            s.strip_prefix('R')
                .with_context(|| format!("register '{}' missing 'R' prefix", s))?
                .parse()
                .with_context(|| format!("Couldn't map register to number, register was '{s}'"))?,
        )
        .with_context(|| format!("Couldn't map register index to a u5, register was '{s}'"))?;
        Ok(reg)
    }

    let (mnemonic, rest) = instruction
        .split_once(|c: char| char::is_ascii_whitespace(&c))
        .map(|s| (s.0.trim_ascii(), s.1.trim_ascii()))
        .with_context(|| format!("No whitespace found in '{instruction}'"))?;

    let instruction_label = InstructionLabel::from_str(mnemonic)
        .with_context(|| format!("Couldn't convert label to instruction. mmnemonic was {mnemonic}"))?;

    let operands: SmallVec<[&str; MAX_OP_COUNT]> = if rest.contains('[') && rest.contains(']')
    {
        if let Some(idx) = rest.find("[")
        {
            let mut before_packed: SmallVec<[&str; MAX_OP_COUNT]> =
                rest[0..idx].split_ascii_whitespace().map(|s| s.trim_ascii()).collect();
            let after_packed: &str = &rest[idx..];
            before_packed.push(after_packed);
            before_packed
        }
        else
        {
            bail!("Could not extract information from packed. Seems to missing ':'. String is '{rest}'")
        }
    }
    else
    {
        rest.split_ascii_whitespace().map(|s| s.trim_ascii()).collect()
    };

    let operands: SmallVec<[&str; MAX_OP_COUNT]> = operands.iter().map(|s| s.strip_suffix(',').unwrap_or(s)).collect();

    let op_count = operands.len();

    ensure!(
        VALID_OP_COUNTS.contains(&op_count),
        "Parsed an invalid number of operands. Got {} expected one of {:?}. Operandss were: '{:?}'",
        operands.len(),
        VALID_OP_COUNTS,
        operands
    );

    use isa::InstructionGroup::*;
    let rd: u5 = parse_register_r(operands[0])?;
    let tokens: TokenStruct = match instruction_label.get_arg_count()
    {
        Two => match instruction_label.group()
        {
            RTYPE =>
            {
                ensure!(op_count == 2, "Parsed an invalid number of operands. Got {} expected 3", op_count);
                let rs1: u5 = parse_register_r(operands[1]).context("Could not parse RS1")?;
                TokenStruct { label: instruction_label, group: RTYPE, operands: Operands::RType2 { rd, rs1 } }
            }
            ITYPE =>
            {
                ensure!(op_count == 2, "Parsed an invalid number of operands. Got {} expected 2", op_count);
                let imm: Imm = process_imm(operands[1]).context("Could not parse immediate")?;
                TokenStruct { label: instruction_label, group: ITYPE, operands: Operands::IType2 { rd, imm } }
            }
            CTYPE | VRTYPE | VITYPE | MITYPE | MRTYPE | STYPE | BTYPE | UTYPE | JTYPE | LTYPE | PTYPE | QTYPE =>
            {
                todo!()
            }
        },
        Three => match instruction_label.group()
        {
            RTYPE =>
            {
                ensure!(op_count == 3, "Parsed an invalid number of operands. Got {} expected 3", op_count);
                let rs1: u5 = parse_register_r(operands[1]).context("Could not parse RS1")?;
                let rs2: u5 = parse_register_r(operands[2]).context("Could not parse RS2")?;
                TokenStruct { label: instruction_label, group: RTYPE, operands: Operands::RType3 { rd, rs1, rs2 } }
            }
            ITYPE =>
            {
                ensure!(op_count == 3, "Parsed an invalid number of operands. Got {} expected 3", op_count);
                let rs1: u5 = parse_register_r(operands[1]).context("Could not parse RS1")?;
                let imm: Imm = process_imm(operands[2]).context("Could not parse immediate")?;
                TokenStruct { label: instruction_label, group: ITYPE, operands: Operands::IType3 { rd, rs1, imm } }
            }
            CTYPE | VRTYPE | VITYPE | MITYPE | MRTYPE | STYPE | BTYPE | UTYPE | JTYPE | LTYPE | PTYPE | QTYPE =>
            {
                todo!()
            }
        },
        Four => match instruction_label.group()
        {
            RTYPE =>
            {
                ensure!(op_count == 4, "Parsed an invalid number of operands. Got {} expected 3", op_count);
                let rs1: u5 = parse_register_r(operands[1]).context("Could not parse RS1")?;
                let rs2: u5 = parse_register_r(operands[2]).context("Could not parse RS2")?;
                let rs3: u5 = parse_register_r(operands[3]).context("Could not parse RS3")?;
                TokenStruct { label: instruction_label, group: RTYPE, operands: Operands::RType4 { rd, rs1, rs2, rs3 } }
            }
            ITYPE | CTYPE | VRTYPE | VITYPE | MITYPE | MRTYPE | STYPE | BTYPE | UTYPE | JTYPE | LTYPE | PTYPE
            | QTYPE => todo!(),
        },
    };
    assert!(tokens.label.group() == tokens.group, "Label derivied from group doesn't match group");
    //check_tokens(&tokens)?;
    Ok(tokens)
}

#[allow(dead_code)]
fn check_tokens(token: &TokenStruct) -> Result<()>
{
    //Pre runtime checks
    match token.operands
    {
        Operands::RType4 { rd: _, rs1: _, rs2: _, rs3: _ } =>
        {
            todo!()
        }
        Operands::RType3 { rd: _, rs1: _, rs2: _ } =>
        {
            todo!()
        }
        Operands::RType2 { rd: _, rs1: _ } =>
        {
            todo!()
        }
        Operands::IType3 { rd: _, rs1: _, imm: _ } =>
        {
            todo!()
        }
        Operands::IType2 { rd: _, imm: _ } =>
        {
            todo!()
        }
    }
}
pub fn process_imm(imm_str: &str) -> Result<Imm>
{
    let (imm_data_str, imm_type_str) = imm_str
        .split_once(':')
        .with_context(|| format!("Could not spilt immediate string '{imm_str}', missing ':' or type"))
        .map(|(s1, s2)| (s1.strip_suffix(';').unwrap_or(s1), s2.strip_suffix(';').unwrap_or(s2)))?;
    //let imm_spilt_str: SmallVec<[&str; 2]> = imm_str.split(':').map(|s| s.strip_suffix(';').unwrap_or(s)).collect();

    //ensure!(
    //    imm_spilt_str.len() == 2,
    //    "Immediate did not spilt properly, does not contain type annotation or does not contain ':'. Immediate seen was '{imm_str}' and was spilt into '{imm_spilt_str:?}' with a length of {}",
    //    imm_spilt_str.len()
    //);

    let imm_type: ImmTypeLabel = ImmTypeLabel::from_str(imm_type_str)
        .with_context(|| format!("Couldn't convert immediate type. Immediate was '{}'", imm_type_str))?;

    let (digits, base): (&str, u32) = if let Some(d) = imm_data_str.strip_prefix("0X")
    {
        (d, 16)
    }
    else if let Some(d) = imm_data_str.strip_prefix("0B")
    {
        (d, 2)
    }
    else
    {
        (imm_data_str, 10)
    };

    let parsed_fixed = |frac_bits: u64| -> Result<u64> {
        ensure!(base == 10, "Fixed-point immediates must be base 10, got {base}");
        let float_repr: f64 = digits
            .parse()
            .with_context(|| format!("\nCouldn't parse fixed-point immediate '{digits} of type {imm_type}'"))?;
        let scaled = (float_repr * (1u64 << frac_bits) as f64).round();
        Ok(scaled as i64 as u64)
    };

    let parse_ipacked = || -> Result<u64> {
        // 5,4,3,2,1
        let mut ret = 0u64;
        let mut packed_vals: SmallVec<[&str; 5]> = imm_data_str.split(',').map(|s| s.trim_ascii()).collect();
        ensure!(
            packed_vals.len() == 5,
            "Signed packed did not parse properly got {} lanes instead of 5",
            packed_vals.len()
        );
        packed_vals[0] = packed_vals[0]
            .strip_prefix('[')
            .with_context(|| format!("No opening brace for signed packed immediate: {:?}.", packed_vals))?;
        packed_vals[4] = packed_vals[4]
            .strip_suffix(']')
            .with_context(|| format!("No closing brace for signed packed immediate: {:?}", packed_vals))?;

        for (i, v) in packed_vals.iter().enumerate()
        {
            let v_i8: i8 = v
                .parse::<i8>()
                .with_context(|| format!("Cannot process signed packed value {v}, does not fit into i8"))?;
            ret |= (v_i8 as u8 as u64) << (32 - (8 * i));
        }

        Ok(ret)
    };

    let parse_upacked = || -> Result<u64> {
        // 5,4,3,2,1
        let mut ret = 0u64;
        let mut packed_vals: SmallVec<[&str; 5]> = imm_data_str.split(',').map(|s| s.trim_ascii()).collect();
        ensure!(
            packed_vals.len() == 5,
            "Unsigned packed did not parse properly got {} lanes instead of 5",
            packed_vals.len()
        );

        packed_vals[0] = packed_vals[0]
            .strip_prefix('[')
            .with_context(|| format!("No opening brace for unsigned packed immediate {:?}", packed_vals))?;
        packed_vals[4] = packed_vals[4]
            .strip_suffix(']')
            .with_context(|| format!("No closing brace for unsigned packed immediate '{:?}'", packed_vals))?;

        for (i, v) in packed_vals.iter().enumerate()
        {
            let v_u8: u8 = v
                .parse::<u8>()
                .with_context(|| format!("Cannot process unsigned packed value {v}, does not fit into u8."))?;
            ret |= (v_u8 as u64) << (32 - (8 * i));
        }

        Ok(ret)
    };

    let val = match imm_type
    {
        ImmTypeLabel::BOOL => match digits
        {
            "TRUE" => 1,
            "FALSE" => 0,
            _others =>
            {
                bail!("Invalid bool, only TRUE and FALSE are valid. Got {_others}");
            }
        },
        ImmTypeLabel::UINT | ImmTypeLabel::UMOD => u64::from_str_radix(digits, base).with_context(|| {
            format!("Could not map immediate digits '{digits} of type '{imm_type}' to number. Failed to decode base.")
        })?,
        ImmTypeLabel::SINT | ImmTypeLabel::SMOD => i64::from_str_radix(digits, base).with_context(|| {
            format!("Could not map immediate digits '{digits} of type '{imm_type}' to number. Failed to decode base.")
        })? as u64,
        ImmTypeLabel::Q31_8 => parsed_fixed(8)?,
        ImmTypeLabel::Q23_16 => parsed_fixed(16)?,
        ImmTypeLabel::Q19_20 => parsed_fixed(20)?,
        ImmTypeLabel::Q15_24 => parsed_fixed(24)?,
        ImmTypeLabel::Q7_32 => parsed_fixed(32)?,
        ImmTypeLabel::SPACKED => parse_ipacked()?,
        ImmTypeLabel::UPACKED => parse_upacked()?,
    };

    let imm_val: ImmVal;

    if isa::constants::SIGNED_ARIMETHIC_TYPES_IMM.contains(&imm_type)
        && !(imm_type == ImmTypeLabel::UPACKED || imm_type == ImmTypeLabel::SPACKED)
    {
        let val = val as i64;

        if imm_type == SPACKED
        {
            imm_val = ImmVal::Full(u40::masked_new(val));
        }
        else
        {
            if SIGNED_SHORT_RANGE.contains(&val)
            {
                imm_val = ImmVal::Short(u18::masked_new(val as i32));
            }
            else if SIGNED_LONG_RANGE.contains(&val)
            {
                imm_val = ImmVal::Long(u23::masked_new(val as i32));
            }
            else if SIGNED_FULL_RANGE.contains(&val)
            {
                imm_val = ImmVal::Full(u40::masked_new(val));
            }
            else
            {
                bail!(
                    "Error signed immediate {}  of type '{imm_type}' does not fit into long immediate. Min is {} and Max is {}",
                    val as i64,
                    SIGNED_FULL_RANGE.min().unwrap(),
                    SIGNED_FULL_RANGE.max().unwrap()
                );
            }
        }
    }
    else
    {
        if imm_type == UPACKED
        {
            imm_val = ImmVal::Full(u40::masked_new(val));
        }
        else
        {
            if UNSIGNED_SHORT_RANGE.contains(&val)
            {
                imm_val = ImmVal::Short(u18::new(val as u32));
            }
            else if UNSIGNED_LONG_RANGE.contains(&val)
            {
                imm_val = ImmVal::Long(u23::new(val as u32));
            }
            else if UNSIGNED_FULL_RANGE.contains(&val)
            {
                imm_val = ImmVal::Full(u40::new(val));
            }
            else
            {
                bail!("Unsigned Immediate {val} is too large to fit into a word!");
            }
        }
    }

    Ok(Imm { imm_val, datatype: imm_type })
}
