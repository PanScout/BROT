//Take a path buffer and return a list of instructions paired with its original line numbers.

use std::str::FromStr;

use arbitrary_int::traits::Integer;
use arbitrary_int::{u4, u5, u18, u23, u40};
use isa::ImmTypeLabel::{Q7_32, Q15_24, Q19_20, Q23_16, SPACKED, UPACKED};
use isa::InstructionLabel::{LI, LUI};
use isa::Operands::{JItype2, Jtype1, QRtype1};
use isa::constants::{
    LONG_IMM_INSTRUCTIONS, MAX_OP_COUNT, SIGNED_FULL_RANGE, SIGNED_LONG_RANGE, SIGNED_SHORT_RANGE, UNSIGNED_FULL_RANGE, UNSIGNED_LONG_RANGE,
    UNSIGNED_SHORT_RANGE,
};
use isa::types::{Imm, ImmTypeLabel, ImmVal, InstructionLabel, Operands, TokenStruct};
use isa::{InstructionGroup, Reg, SIGNED_LUI_RANGE, UNSIGNED_LUI_RANGE, VReg, instruction};

use anyhow::{Context, Ok, Result, bail, ensure};
use smallvec::SmallVec;
//type OpVec<'a> = SmallVec<[&'a str; 10]>;
type OpVec<'a> = Vec<&'a str>;

use crate::ProcessingState::{self, Unprocessed};

#[derive(Debug, Clone, Hash)]
pub struct SourceLine
{
    pub line_num: u64,
    pub instruction: String,
}

pub fn read_input(input_path: &str) -> Result<String>
{
    let mut source_string = std::fs::read_to_string(input_path).with_context(|| format!("Failed to read input file '{}'", input_path))?;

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

pub fn clean_input(source_str: &str) -> Result<Vec<ProcessingState>>
{
    let file_as_vec: Vec<ProcessingState> = source_str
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
        .map(|(s, l)| SourceLine { line_num: l as u64, instruction: s.to_string() })
        .map(ProcessingState::Unprocessed)
        .collect();

    ensure!(!&file_as_vec.is_empty(), "File is empty or just comments!");

    for p in &file_as_vec
    {
        if let Unprocessed(SourceLine { line_num, instruction }) = p
        {
            ensure!(!instruction.starts_with('#'), "Line {line_num}: includes not implemented yet");
            assert!(!instruction.is_empty(), "An empty line fell through from line '{line_num}'! This is a bug");
        }
    }

    Ok(file_as_vec)
}

fn spilt_into_operands(instruction: &str) -> OpVec
{
    //Reasoning: Most instructions you can spilt on white space easily
    // like ADD r2 r3 r4. Packed however will spilt wrong ([5, 4 , 3 ,2 ,1]) because it contains
    // whitespace. Also single instructions like HALT don't have any whitespace
    let operands: OpVec = if instruction.contains('[') && instruction.contains('[')
    {
        let idx = instruction.find('[').unwrap();
        let mut before_packed: OpVec = instruction[..idx].split_ascii_whitespace().collect();
        let after_packed: &str = &instruction[idx..];
        before_packed.push(after_packed);
        before_packed
    }
    else if instruction.chars().any(char::is_whitespace)
    {
        let spilt_instruction: OpVec = instruction.split_ascii_whitespace().collect();
        spilt_instruction
    }
    else
    {
        let mut single: OpVec = Vec::default();
        single.push(instruction);
        single
    }
    .iter()
    .map(|s| s.strip_suffix(',').unwrap_or(s))
    .collect();

    operands
}
//Break the string form of an instruction into a struct of enums and ints.
pub fn tokenize_instruction(instruction: &str) -> Result<TokenStruct>
{
    use smallvec::SmallVec;

    fn parse_register_r(s: &str) -> Result<Reg>
    {
        let reg: Reg = Reg(u5::try_new(
            s.strip_prefix('R')
                .with_context(|| format!("Register '{}' missing 'R' prefix", s))?
                .parse()
                .with_context(|| format!("Couldn't map register to number, register was '{s}'"))?,
        )
        .with_context(|| format!("Couldn't map register index to a u5, register was '{s}'"))?);
        Ok(reg)
    }
    fn parse_register_v(s: &str) -> Result<VReg>
    {
        let reg: u4 = u4::try_new(
            s.strip_prefix('V')
                .with_context(|| format!("View Register '{}' missing 'V' prefix", s))?
                .parse()
                .with_context(|| format!("Couldn't map register to number, register was '{s}'"))?,
        )
        .with_context(|| format!("Couldn't map register index to a u4, register was '{s}'"))?;
        Ok(VReg(u5::new(reg.value())))
    }

    let instruction = instruction.trim_ascii();
    assert!(!instruction.is_empty(), "Inputted string was just whitespace!");

    let mut operands: OpVec = spilt_into_operands(instruction);
    let instruction_label =
        InstructionLabel::from_str(operands.first().context("Input was empty!")?).with_context(|| format!("Could not map '{instruction}' to a label"))?;
    operands.remove(0);
    let operands = operands;

    use isa::InstructionGroup::*;

    let (arg_count, group) = instruction_label.get_arg_count_and_group();
    let op_count = operands.len();

    ensure!(
        op_count == u32::from(instruction_label.get_arg_count()) as usize,
        "Parsed an invalid number of operands. Got '{}' expected {} for instruction {instruction_label}",
        op_count,
        u32::from(instruction_label.get_arg_count())
    );

    let label = instruction_label;
    let tokens: TokenStruct = match arg_count
    {
        isa::ArgCount::Zero => match group
        {
            STYPE => TokenStruct { label, group, operands: Operands::Stype0 },
            g =>
            {
                unreachable!("No instruction of group '{g}' has zero arguments!");
            }
        },
        isa::ArgCount::One => match group
        {
            JITYPE =>
            {
                let imm: Imm = process_imm(label, operands[0]).context("Could not parse immediate")?;
                TokenStruct { label: instruction_label, group: JITYPE, operands: Operands::JIType1 { imm } }
            }
            JTYPE =>
            {
                let rs1 = parse_register_r(operands[0]).context("Could not parse RS1")?;
                TokenStruct { label: instruction_label, group: JTYPE, operands: Jtype1 { rs1 } }
            }
            QRTYPE =>
            {
                let rs1 = parse_register_r(operands[0]).context("Could not parse RS1")?;
                TokenStruct { label: instruction_label, group: QRTYPE, operands: Operands::QRtype1 { rs1 } }
            }
            QTYPE =>
            {
                let rd = parse_register_r(operands[0])?;
                TokenStruct { label: instruction_label, group: QTYPE, operands: Operands::Qtype1 { rd } }
            }
            g =>
            {
                unreachable!("No instruction of group '{g}' has one arguments!");
            }
        },
        isa::ArgCount::Two => match group
        {
            RTYPE =>
            {
                let rd = parse_register_r(operands[0]).context("Could not parse RD")?;
                let rs1 = parse_register_r(operands[1]).context("Could not parse RS1")?;
                TokenStruct { label: instruction_label, group: RTYPE, operands: Operands::RType2 { rd, rs1 } }
            }
            ITYPE =>
            {
                let rd = parse_register_r(operands[0]).context("Could not parse RD")?;
                let imm = process_imm(label, operands[1]).context("Could not parse immediate")?;
                TokenStruct { label: instruction_label, group: ITYPE, operands: Operands::IType2 { rd, imm } }
            }
            JITYPE =>
            {
                let rd = parse_register_r(operands[0]).context("Could not parse RD")?;
                //TODO spilt into seperate function where you process it into a Long Immediate ONLY.
                let imm = process_imm(label, operands[1]).context("Could not parse immediate")?;
                TokenStruct { label: instruction_label, group: JITYPE, operands: Operands::JItype2 { rd, imm } }
            }
            JTYPE =>
            {
                let rd = parse_register_r(operands[0]).context("Could not parse RD")?;
                let rs1 = parse_register_r(operands[1]).context("Could not parse RS1")?;
                TokenStruct { label: instruction_label, group: JTYPE, operands: Operands::Jtype2 { rd, rs1 } }
            }
            BTYPE =>
            {
                let rs1 = parse_register_r(operands[0]).context("Could not parse RS1")?;
                //TODO spilt into seperate function where you process it into a Long Immediate ONLY.
                let imm = process_imm(label, operands[1]).context("Could not parse immediate")?;
                TokenStruct { label: instruction_label, group: BTYPE, operands: Operands::Btype2 { rs1, imm } }
            }
            VRTYPE =>
            {
                let rd = parse_register_r(operands[0]).context("Could not parse RD")?;
                let vs1 = parse_register_v(operands[1]).context("Could not parse VS1")?;
                TokenStruct { label, group, operands: Operands::VRtype2 { rd, vs1 } }
            }
            RVRType =>
            {
                todo!()
            }
            g =>
            {
                unreachable!("No instruction of group '{g}' has two arguments!");
            }
        },
        isa::ArgCount::Three => match group
        {
            RTYPE =>
            {
                let rd = parse_register_r(operands[0]).context("Could not parse RD")?;
                let rs1 = parse_register_r(operands[1]).context("Could not parse RS1")?;
                let rs2 = parse_register_r(operands[2]).context("Could not parse RS2")?;
                TokenStruct { label: instruction_label, group: RTYPE, operands: Operands::RType3 { rd, rs1, rs2 } }
            }
            ITYPE =>
            {
                let rd = parse_register_r(operands[0]).context("Could not parse RD")?;
                let rs1 = parse_register_r(operands[1]).context("Could not parse RS1")?;
                let imm: Imm = process_imm(label, operands[2]).context("Could not parse immediate")?;
                TokenStruct { label: instruction_label, group, operands: Operands::IType3 { rd, rs1, imm } }
            }
            VMTYPE =>
            {
                let vd = parse_register_v(operands[0]).context("Could not parse VD")?;
                let vs1 = parse_register_v(operands[1]).context("Could not parse VS1")?;
                let rs2 = parse_register_r(operands[2]).context("Could not parse VS2")?;
                TokenStruct { label, group, operands: Operands::VMtype3 { vd, vs1, rs2 } }
            }
            VMITYPE =>
            {
                let vd = parse_register_v(operands[0]).context("Could not parse VD")?;
                let vs1 = parse_register_v(operands[1]).context("Could not parse VS1")?;
                let imm: Imm = process_imm(label, operands[2]).context("Could not parse immediate")?;
                TokenStruct { label, group, operands: Operands::VMItype3 { vd, vs1, imm } }
            }
            MITYPE =>
            {
                let rd = parse_register_r(operands[0]).context("Could not parse RD")?;
                let vs1 = parse_register_v(operands[1]).context("Could not parse VS1")?;
                let imm: Imm = process_imm(label, operands[2]).context("Could not parse immediate")?;
                TokenStruct { label, group, operands: Operands::MIType3 { rd, vs1, imm } }
            }
            MRTYPE =>
            {
                let rd = parse_register_r(operands[0]).context("Could not parse RD")?;
                let vs1 = parse_register_v(operands[1]).context("Could not parse VS1")?;
                let rs2 = parse_register_r(operands[2]).context("Could not parse RS2")?;
                TokenStruct { label, group, operands: Operands::MRType3 { rd, vs1, rs2 } }
            }
            VMRType =>
            {
                let vd = parse_register_v(operands[0]).context("Could not parse VD")?;
                let vs1 = parse_register_v(operands[1]).context("Could not parse VS1")?;
                let rs2 = parse_register_r(operands[2]).context("Could not parse RS2")?;
                TokenStruct { label, group, operands: Operands::VMRType3 { vd, vs1, rs2 } }
            }
            VMEMIType =>
            {
                let vd = parse_register_v(operands[0]).context("Could not parse VD")?;
                let vs1 = parse_register_v(operands[1]).context("Could not parse VS1")?;
                let imm = process_imm(label, operands[2]).context("Could not parse immediate")?;
                TokenStruct { label, group, operands: Operands::VMEMIType3 { vd, vs1, imm } }
            }
            g =>
            {
                unreachable!("No instruction of group '{g}' has three arguments!");
            }
        },
        isa::ArgCount::Four => match group
        {
            RTYPE =>
            {
                let rd = parse_register_r(operands[0]).context("Could not parse RD")?;
                let rs1 = parse_register_r(operands[1]).context("Could not parse RS1")?;
                let rs2 = parse_register_r(operands[2]).context("Could not parse RS2")?;
                let rs3 = parse_register_r(operands[3]).context("Could not parse RS3")?;
                TokenStruct { label: instruction_label, group: RTYPE, operands: Operands::RType4 { rd, rs1, rs2, rs3 } }
            }
            VRTYPE =>
            {
                let vd = parse_register_v(operands[0]).context("Could not parse VD")?;
                let vs1 = parse_register_v(operands[1]).context("Could not parse VS1")?;
                let rs2 = parse_register_r(operands[2]).context("Could not parse rs2")?;
                let rs3 = parse_register_r(operands[3]).context("Could not parse rs3")?;
                TokenStruct { label, group, operands: Operands::VRType4 { vd, vs1, rs2, rs3 } }
            }
            g =>
            {
                unreachable!("No instruction of group '{g}' has four arguments!");
            }
        },
    };
    assert!(tokens.label.group() == tokens.group, "Label derivied from group doesn't match group");
    //check_tokens(&tokens)?;
    Ok(tokens)
}

pub fn tokenize_only_label(instruction: &str) -> Result<(InstructionLabel, InstructionGroup)>
{
    let label_str =
        instruction.split_whitespace().next().with_context(|| format!("Could not grab instruction label in first pass. Instruction was '{instruction}' "))?;
    let label = InstructionLabel::try_from(label_str).with_context(|| format!("Could not map {label_str} to instruction in first pass"))?;
    let group = label.group();
    Ok((label, group))
}
#[allow(dead_code)]
#[allow(unused)]
fn check_tokens(token: &TokenStruct) -> Result<()>
{
    //Pre runtime checks
    //Cannot write to R0 as this is the return address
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
        Operands::Stype0 => todo!(),
        Operands::JIType1 { imm } => todo!(),
        Operands::Jtype1 { rs1 } => todo!(),
        JItype2 { rd, imm } => todo!(),
        Operands::Jtype2 { rd, rs1 } => todo!(),
        Operands::Btype2 { rs1, imm } => todo!(),
        Operands::Qtype1 { rd } => todo!(),
        QRtype1 { rs1 } => todo!(),
        Jtype1 { rs1 } => todo!(),
        Operands::VRtype2 { rd, vs1 } => todo!(),
        Operands::VMtype3 { vd, vs1, rs2 } => todo!(),
        Operands::VMItype3 { vd, vs1, imm } => todo!(),
        Operands::MIType3 { rd, vs1, imm } => todo!(),
        Operands::MRType3 { rd, vs1, rs2 } => todo!(),
        Operands::VMRType3 { vd, vs1, rs2 } => todo!(),
        Operands::VMEMIType3 { vd, vs1, imm } => todo!(),
        Operands::VRType4 { vd, vs1, rs2, rs3 } => todo!(),
        Operands::RVRType2 { vd, vs1 } => todo!(),
    }
}

fn choose_imm_val_form(label: InstructionLabel, imm_type: ImmTypeLabel, val: u64) -> Result<ImmVal>
{
    //Instructions that are ALWAYS longs
    let imm_val = if LONG_IMM_INSTRUCTIONS.contains(&label)
    {
        if imm_type.is_signed()
        {
            ensure!(SIGNED_LONG_RANGE.contains(&(val as i64)), "Cannot fit immediate into {label}, too large");
        }
        else
        {
            ensure!(UNSIGNED_LONG_RANGE.contains(&val), "Cannot fit immediate into {label}, too large");
        }
        ImmVal::Long(u23::masked_new(val))
    }
    //LUIs hold 17 upper bits need a seperate case, they are always 17 bits.
    else if matches!(label, LUI)
    {
        if imm_type.is_signed()
        {
            ensure!(SIGNED_LUI_RANGE.contains(&(val as i64)), "Cannot fit immediate into {label}, too large");
        }
        else
        {
            ensure!(UNSIGNED_LUI_RANGE.contains(&val), "Cannot fit immediate into {label}, too large");
        }
        ImmVal::Short(u18::masked_new(val))
    }
    //LI's are always atleast LONG but can be a FULL.
    else if matches!(label, LI)
    {
        if imm_type.is_signed()
        {
            if SIGNED_LONG_RANGE.contains(&(val as i64))
            {
                ImmVal::Long(u23::masked_new(val as u32))
            }
            else if SIGNED_FULL_RANGE.contains(&(val as i64))
            {
                ImmVal::Full(u40::masked_new(val))
            }
            else
            {
                bail!("LI immediate {val}:{imm_type} is too large to fit! More than 40 bits needed!");
            }
        }
        else
        {
            if UNSIGNED_LONG_RANGE.contains(&val)
            {
                ImmVal::Long(u23::masked_new(val as u32))
            }
            else if UNSIGNED_FULL_RANGE.contains(&val)
            {
                ImmVal::Full(u40::masked_new(val))
            }
            else
            {
                bail!("LI immediate {val}:{imm_type} is too large to fit! More than 40 bits needed!");
            }
        }
    }
    //Packed Values are always expanded
    else if matches!(imm_type, UPACKED | SPACKED)
    {
        ensure!(UNSIGNED_FULL_RANGE.contains(&val));
        ImmVal::Full(u40::masked_new(val))
    }
    else if isa::constants::SIGNED_ARIMETHIC_TYPES_IMM.contains(&imm_type)
    {
        let val = val as i64;
        if SIGNED_SHORT_RANGE.contains(&val)
        {
            ImmVal::Short(u18::masked_new(val as i32))
        }
        else if SIGNED_LONG_RANGE.contains(&val)
        {
            ImmVal::Long(u23::masked_new(val as i32))
        }
        else if SIGNED_FULL_RANGE.contains(&val)
        {
            ImmVal::Full(u40::masked_new(val))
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
    else
    {
        //THEORETICALLY shorts will always used for tags
        if UNSIGNED_SHORT_RANGE.contains(&val)
        {
            ImmVal::Short(u18::new(val as u32))
        }
        else if UNSIGNED_LONG_RANGE.contains(&val)
        {
            ImmVal::Long(u23::new(val as u32))
        }
        else if UNSIGNED_FULL_RANGE.contains(&val)
        {
            ImmVal::Full(u40::new(val))
        }
        else
        {
            bail!("Unsigned Immediate {val} is too large to fit into a 40 bit word! ");
        }
    };
    Ok(imm_val)
}

//TODO B and J* types must always have the same encoding of LONG, you cannot expand them into Fulls or contract them into Shorts
pub fn process_imm(label: InstructionLabel, imm_str: &str) -> Result<Imm>
{
    let (imm_data_str, imm_type_str) = imm_str
        .split_once(':')
        .with_context(|| format!("Could not spilt immediate string '{imm_str}', missing ':' or type"))
        .map(|(s1, s2)| (s1.strip_suffix(';').unwrap_or(s1), s2.strip_suffix(';').unwrap_or(s2)))?;

    let imm_type: ImmTypeLabel =
        ImmTypeLabel::from_str(imm_type_str).with_context(|| format!("Couldn't convert immediate type. Immediate was '{}'", imm_type_str))?;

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
        let float_repr: f64 = digits.parse().with_context(|| format!("\nCouldn't parse fixed-point immediate '{digits} of type {imm_type}'"))?;
        let scaled = (float_repr * (1u64 << frac_bits) as f64).round();
        Ok(scaled as i64 as u64)
    };

    let parse_ipacked = || -> Result<u64> {
        // 5,4,3,2,1
        let mut ret = 0u64;
        let mut packed_vals: SmallVec<[&str; 5]> = imm_data_str.split(',').map(|s| s.trim_ascii()).collect();
        ensure!(packed_vals.len() == 5, "Signed packed did not parse properly got {} lanes instead of 5", packed_vals.len());
        packed_vals[0] = packed_vals[0].strip_prefix('[').with_context(|| format!("No opening brace for signed packed immediate: {:?}.", packed_vals))?;
        packed_vals[4] = packed_vals[4].strip_suffix(']').with_context(|| format!("No closing brace for signed packed immediate: {:?}", packed_vals))?;

        for (i, v) in packed_vals.iter().enumerate()
        {
            let v_i8: i8 = v.parse::<i8>().with_context(|| format!("Cannot process signed packed value {v}, does not fit into i8"))?;
            ret |= (v_i8 as u8 as u64) << (32 - (8 * i));
        }

        Ok(ret)
    };

    let parse_upacked = || -> Result<u64> {
        // 5,4,3,2,1
        let mut ret = 0u64;
        let mut packed_vals: SmallVec<[&str; 5]> = imm_data_str.split(',').map(|s| s.trim_ascii()).collect();
        ensure!(packed_vals.len() == 5, "Unsigned packed did not parse properly got {} lanes instead of 5", packed_vals.len());

        packed_vals[0] = packed_vals[0].strip_prefix('[').with_context(|| format!("No opening brace for unsigned packed immediate {:?}", packed_vals))?;
        packed_vals[4] = packed_vals[4].strip_suffix(']').with_context(|| format!("No closing brace for unsigned packed immediate '{:?}'", packed_vals))?;

        for (i, v) in packed_vals.iter().enumerate()
        {
            let v_u8: u8 = v.parse::<u8>().with_context(|| format!("Cannot process unsigned packed value {v}, does not fit into u8."))?;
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
        ImmTypeLabel::UINT | ImmTypeLabel::UMOD => u64::from_str_radix(digits, base)
            .with_context(|| format!("Could not map immediate digits '{digits} of type '{imm_type}' to number. Failed to decode base."))?,
        ImmTypeLabel::SINT | ImmTypeLabel::SMOD => i64::from_str_radix(digits, base)
            .with_context(|| format!("Could not map immediate digits '{digits} of type '{imm_type}' to number. Failed to decode base."))?
            as u64,
        ImmTypeLabel::Q31_8 | Q23_16 | Q19_20 | Q15_24 | Q7_32 => parsed_fixed(imm_type.get_fixed_frac())?,
        ImmTypeLabel::SPACKED => parse_ipacked()?,
        ImmTypeLabel::UPACKED => parse_upacked()?,
        ImmTypeLabel::TAG => u64::from(ImmTypeLabel::try_from(imm_data_str).with_context(|| format!("Could not parse {imm_data_str} into a tag."))?),
    };
    //Instructions which hold a long and cannot spilt.
    let imm_val: ImmVal = choose_imm_val_form(label, imm_type, val)?;
    Ok(Imm { imm_val, tag: imm_type })
}
