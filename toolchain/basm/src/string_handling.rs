//Take a path buffer and return a list of instructions paired with its original line numbers.

use std::ops::RangeInclusive;
use std::str::FromStr;

use arbitrary_int::traits::Integer;
use arbitrary_int::{u5, u18, u23, u40};
use isa::constants::VALID_OP_COUNTS;
use isa::types::ArgCount::{Four, Three, Two};
use isa::types::InstructionGroup::{ITYPE, RTYPE};
use isa::types::{Imm, ImmTypeLabel, ImmVal, InstructionLabel, Operands, TokenStruct};

use anyhow::{Context, Result, anyhow, bail, ensure};

#[derive(Debug, Clone)]
pub struct SourceLine
{
    pub line_num: usize,
    pub instruction: String,
}

pub fn read_and_clean_input(input_path: &str) -> Result<Vec<SourceLine>>
{
    let source_string = std::fs::read_to_string(input_path)?;
    let mut ret: Vec<SourceLine> = Vec::new();

    let file_as_vec: Vec<SourceLine> = source_string
        .lines()
        .map(|s| s.to_ascii_uppercase().trim().to_string())
        .enumerate()
        .map(|(b, a)| (a, b + 1))
        .map(|(mut s, l)| {
            s.truncate(s.find(r"//").unwrap_or(s.len()));
            (s.trim().to_string(), l)
        })
        .filter(|(s, _l)| !s.is_empty() || !(s.chars().all(char::is_whitespace)))
        .filter(|(s, _l)| s != ";")
        .map(|(s, l)| SourceLine { line_num: l, instruction: s })
        .collect();

    ensure!(!file_as_vec.is_empty(), "File is empty or just comments!");

    if let Some(line) = file_as_vec.iter().find(|l| !l.instruction.is_ascii())
    {
        bail!("File contains a non-ASCII character on line {}", line.line_num);
    }

    for SourceLine { instruction, line_num } in file_as_vec
    {
        if instruction.starts_with('#')
        {
            bail!("Line {line_num}: includes not implemented yet");
        }

        let line: String = match instruction.strip_suffix(";")
        {
            Some(s) => s.trim().to_string(),
            None => bail!("Line {line_num} is missing semicolon!"),
        };

        assert!(!line.is_empty());
        ret.push(SourceLine { instruction: line, line_num });
    }

    Ok(ret)
}
//Break the string form of an instruction into a struct of enums and ints.

pub fn tokenize_instruction(instruction: &str) -> Result<TokenStruct>
{
    fn parse_register_r(s: &String) -> Result<u5>
    {
        let reg: u5 = u5::try_new(
            s.strip_suffix(',')
                .unwrap_or(s) //commas are opitional
                .strip_prefix('R')
                .with_context(|| format!("rd '{}' missing 'R' prefix", s))?
                .parse()
                .with_context(|| format!("Couldn't map rd to number, rd was '{s}'"))?,
        )
        .map_err(|e| anyhow!("Couldn't map rd index to u5 due to {e}"))?;
        Ok(reg)
    }

    let (mnemonic, rest) = instruction
        .split_once(char::is_whitespace)
        .map(|s| (s.0.trim(), s.1.trim()))
        .with_context(|| format!("No whitespace found in '{instruction}'"))?;

    let instruction_label = InstructionLabel::from_str(mnemonic)
        .map_err(|e| anyhow!("Couldn't convert label to instruction due to {e}"))?;

    let operands: Vec<String> = if rest.contains("[") && rest.contains("]")
    {
        if let Some(idx) = rest.find("[")
        {
            let mut before_packed: Vec<String> =
                rest[0..idx].split_whitespace().map(|s| s.trim().to_ascii_uppercase()).collect();
            let after_packed: String = rest[idx..].to_string();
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
        rest.split_whitespace().map(|s| s.trim().to_ascii_uppercase()).collect()
    };

    let op_count = operands.len();

    ensure!(
        VALID_OP_COUNTS.contains(&op_count),
        "Parsed an invalid number of operands. Got {} expected one of {:?}. Operandss were: '{:?}'",
        operands.len(),
        VALID_OP_COUNTS,
        operands
    );

    let rd: u5 = parse_register_r(&operands[0])?;
    let tokens: TokenStruct = match instruction_label.get_arg_count()
    {
        Two => match instruction_label.group()
        {
            RTYPE =>
            {
                ensure!(op_count == 2, "Parsed an invalid number of operands. Got {} expected 3", op_count);
                let rs1: u5 = parse_register_r(&operands[1])?;
                TokenStruct { label: instruction_label, group: RTYPE, operands: Operands::RType2 { rd, rs1 } }
            }
            ITYPE =>
            {
                ensure!(op_count == 2, "Parsed an invalid number of operands. Got {} expected 2", op_count);
                let imm: Imm = process_imm(operands[1].as_str())?;
                TokenStruct { label: instruction_label, group: ITYPE, operands: Operands::IType2 { rd, imm } }
            }
            _ => todo!(),
        },
        Three => match instruction_label.group()
        {
            RTYPE =>
            {
                ensure!(op_count == 3, "Parsed an invalid number of operands. Got {} expected 3", op_count);
                let rs1: u5 = parse_register_r(&operands[1])?;
                let rs2: u5 = parse_register_r(&operands[2])?;
                TokenStruct { label: instruction_label, group: RTYPE, operands: Operands::RType3 { rd, rs1, rs2 } }
            }
            ITYPE =>
            {
                ensure!(op_count == 3, "Parsed an invalid number of operands. Got {} expected 3", op_count);
                let rs1: u5 = parse_register_r(&operands[1])?;
                let imm: Imm = process_imm(operands[2].as_str())?;
                TokenStruct { label: instruction_label, group: ITYPE, operands: Operands::IType3 { rd, rs1, imm } }
            }
            _others => todo!(),
        },
        Four => match instruction_label.group()
        {
            RTYPE =>
            {
                ensure!(op_count == 4, "Parsed an invalid number of operands. Got {} expected 3", op_count);
                let rs1: u5 = parse_register_r(&operands[1])?;
                let rs2: u5 = parse_register_r(&operands[2])?;
                let rs3: u5 = parse_register_r(&operands[3])?;
                TokenStruct { label: instruction_label, group: RTYPE, operands: Operands::RType4 { rd, rs1, rs2, rs3 } }
            }
            _ => todo!(),
        },
    };

    check_tokens(&tokens)?;

    Ok(tokens)
}

fn check_tokens(token: &TokenStruct) -> Result<()>
{
    //Pre runtime checks
    match token.operands
    {
        Operands::RType4 { rd, rs1: _, rs2: _, rs3: _ } =>
        {
            ensure!(rd != u5::new(0), "Trying to write register 0, this is not allowed!");
        }
        Operands::RType3 { rd, rs1: _, rs2: _ } =>
        {
            ensure!(rd != u5::new(0), "Trying to write register 0, this is not allowed!");
        }
        Operands::RType2 { rd, rs1: _ } =>
        {
            ensure!(rd != u5::new(0), "Trying to write register 0, this is not allowed!");
        }
        Operands::IType3 { rd, rs1: _, imm: _ } =>
        {
            ensure!(rd != u5::new(0), "Trying to write register 0, this is not allowed!");
        }
        Operands::IType2 { rd, imm: _ } =>
        {
            ensure!(rd != u5::new(0), "Trying to write register 0, this is not allowed!");
        }
    }
    Ok(())
}
pub fn process_imm(imm_str: &str) -> Result<Imm>
{
    let imm_spilt_str: Vec<&str> = imm_str.split(":").map(|s| s.strip_suffix(";").unwrap_or(s)).collect();

    if imm_spilt_str.len() == 1
    {
        bail!(
            "Immediate did not spilt, does not contain type annotation or does not contain \":\"\nImmediate seen was:\n{imm_str}\nand was spilt into\n {imm_spilt_str:?}",
        );
    }

    let imm_type: ImmTypeLabel =
        ImmTypeLabel::from_str(imm_spilt_str[1]).map_err(|e| anyhow!("Couldn't convert immediate type due to {e}"))?;
    let imm_str = imm_spilt_str[0];

    let (digits, base): (&str, u32) = if imm_str.starts_with("0X")
    {
        (imm_str.strip_prefix("0X").unwrap(), 16)
    }
    else if imm_str.to_ascii_uppercase().starts_with("0B")
    {
        (imm_str.strip_prefix("0B").unwrap(), 16)
    }
    else
    {
        (imm_str, 10)
    };

    let parsed_fixed = |frac_bits: u64| -> Result<u64> {
        if base != 10
        {
            bail!("Fixed-point immediates must be base 10");
        }
        let float_repr: f64 =
            digits.parse().map_err(|e| anyhow!("\nCouldn't parse fixed-point immediate '{digits}'\nError: {e}"))?;
        let scaled = (float_repr * (1u64 << frac_bits) as f64).round();
        Ok(scaled as i64 as u64)
    };

    let parse_ipacked = || -> Result<u64> {
        // 5,4,3,2,1
        let mut ret = 0u64;
        let mut packed_vals: Vec<String> = imm_str.split(',').map(|s| s.trim().to_string()).collect();

        if packed_vals.len() != 5
        {
            bail!("Packed value contains too few lanes {} instead of 5", packed_vals.len());
        }

        packed_vals[0] =
            packed_vals[0].strip_prefix("[").context("No opening brace for packed immediate.")?.to_string();
        packed_vals[4] =
            packed_vals[4].strip_suffix("]").context("No closing brace for packed immediate.")?.to_string();

        for (i, v) in packed_vals.iter().enumerate()
        {
            let v_i8: i8 = v
                .parse::<i8>()
                .map_err(|e| anyhow!("\nCannot process signed packed value {v}, does not fit into i8: {e}"))?;
            ret |= (v_i8 as u8 as u64) << (32 - (8 * i));
        }

        Ok(ret)
    };

    let parse_upacked = || -> Result<u64> {
        // 5,4,3,2,1
        let mut ret = 0u64;
        let mut packed_vals: Vec<String> = imm_str.split(',').map(|s| s.trim().to_string()).collect();

        if packed_vals.len() != 5
        {
            bail!("Packed value contains too few lanes {} instead of 5", packed_vals.len());
        }

        packed_vals[0] =
            packed_vals[0].strip_prefix("[").context("No opening brace for packed immediate.")?.to_string();
        packed_vals[4] =
            packed_vals[4].strip_suffix("]").context("No closing brace for packed immediate.")?.to_string();

        for (i, v) in packed_vals.iter().enumerate()
        {
            let v_u8: u8 = v
                .parse::<u8>()
                .map_err(|e| anyhow!("Cannot process unsigned packed value {v}, does not fit into u8: {e}"))?;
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
                bail!("\nInvalid bool, only TRUE and FALSE are valid. Got {_others}");
            }
        },
        ImmTypeLabel::UINT | ImmTypeLabel::UMOD => match u64::from_str_radix(digits, base)
        {
            Ok(r) => r,
            Err(e) =>
            {
                bail!(
                    "\nCould not convert unsigned immediate to number\nNumber: {}\nType: {}\nError: {e}",
                    digits,
                    <&str>::from(imm_type)
                );
            }
        },
        ImmTypeLabel::SINT | ImmTypeLabel::SMOD =>
        {
            let tmp = match i64::from_str_radix(digits, base)
            {
                Ok(r) => r,
                Err(e) =>
                {
                    bail!(
                        "\nCould not convert unsigned immediate to number:\nNumber: {}\nType: {}\nError: {e}",
                        digits,
                        <&str>::from(imm_type)
                    );
                }
            };
            tmp as u64
        }
        ImmTypeLabel::Q31_8 => parsed_fixed(8)?,
        ImmTypeLabel::Q23_16 => parsed_fixed(16)?,
        ImmTypeLabel::Q19_20 => parsed_fixed(20)?,
        ImmTypeLabel::Q15_24 => parsed_fixed(24)?,
        ImmTypeLabel::Q7_32 => parsed_fixed(32)?,
        ImmTypeLabel::SPACKED => parse_ipacked()?,
        ImmTypeLabel::UPACKED => parse_upacked()?,
    };

    const UNSIGNED_SHORT_RANGE: RangeInclusive<u64> = 0..=((1u64 << 18) - 1);
    const UNSIGNED_LONG_RANGE: RangeInclusive<u64> = 0..=((1u64 << 23) - 1);
    const UNSIGNED_FULL_RANGE: RangeInclusive<u64> = 0..=(1u64 << 40) - 1;

    const SIGNED_SHORT_RANGE: RangeInclusive<i64> = -(1i64 << 17)..=((1i64 << 17) - 1);
    const SIGNED_LONG_RANGE: RangeInclusive<i64> = -(1i64 << 22)..=((1i64 << 22) - 1);
    const SIGNED_FULL_RANGE: RangeInclusive<i64> = -(1i64 << 39)..=((1i64 << 39) - 1);

    let imm_val: ImmVal;

    if isa::constants::SIGNED_ARIMETHIC_TYPES_IMM.contains(&imm_type)
        && !(imm_type == ImmTypeLabel::UPACKED || imm_type == ImmTypeLabel::SPACKED)
    {
        let val = val as i64;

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
                "Error signed immediate {}  of type {} does not fit into long immediate. Min is {} and Max is {}",
                val as i64,
                <&str>::from(imm_type),
                SIGNED_FULL_RANGE.min().unwrap(),
                SIGNED_FULL_RANGE.max().unwrap()
            );
        }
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
            bail!("Unsigned Immediate {val} is too large to fit!");
        }
    }

    Ok(Imm { imm_val, datatype: imm_type })
}
