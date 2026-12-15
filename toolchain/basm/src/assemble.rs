use std::vec;

use anyhow::{Context, Result, anyhow, ensure};
use arbitrary_int::{u5, u23, u40};
use isa::constants::*;
use isa::types::{Imm, ImmTypeLabel, ImmVal, InstructionLabel, Operands, TokenStruct, TypeLabel, Word, WordAndComment};
use isa::utils::*;

use owo_colors::OwoColorize;

use crate::SourceLine;

pub enum InstructionsExpanded
{
    Single(Word),
    LiExpansion(Word, Word),
    LiLuiExpansion(Word, Word, Word),
}

impl InstructionsExpanded
{
    pub fn to_vec(&self) -> Vec<Word>
    {
        match self
        {
            InstructionsExpanded::Single(word) => vec![*word],
            InstructionsExpanded::LiExpansion(word1, word2) => vec![*word1, *word2],
            InstructionsExpanded::LiLuiExpansion(word1, word2, word3) => vec![*word1, *word2, *word3],
        }
    }
}

pub fn assemble_r_type(tokens: &TokenStruct) -> Result<InstructionsExpanded>
{
    let encoding = match tokens.operands
    {
        Operands::RType4 { rd, rs1, rs2, rs3 } => Word::construct_rtype_4(tokens.label, rd, rs1, rs2, rs3),
        Operands::RType3 { rd, rs1, rs2 } => Word::construct_rtype_3(tokens.label, rd, rs1, rs2),
        Operands::RType2 { rd, rs1 } => Word::construct_rtype_2(tokens.label, rd, rs1),
        Operands::IType3 { .. } | Operands::IType2 { .. } => unreachable!("Non R-type entered into R type field"),
    };

    Ok(InstructionsExpanded::Single(encoding))
}

pub fn assemble_i_type(tokens: &TokenStruct) -> Result<InstructionsExpanded>
{
    // Split a 40-bit immediate into LI (bits 0–22) and LUI (bits 23–39) words
    fn split_full(rd: u5, full: u40, datatype: ImmTypeLabel) -> (Word, Word)
    {
        let lower = Imm { imm_val: ImmVal::Long(u23::new(extract_bits(full, LONG_IMM_VAL_FIELD).into())), datatype };
        let upper_range = BitRange::new(39, 17);
        let upper = Imm { imm_val: ImmVal::Long(u23::new(extract_bits(full, upper_range).into())), datatype };
        let li = Word::construct_itype_2(InstructionLabel::LI, rd, lower);
        let lui = Word::construct_itype_2(InstructionLabel::LUI, rd, upper);

        (li, lui)
    }

    match tokens.operands
    {
        // LI / LUI
        Operands::IType2 { rd, imm } => match imm.imm_val
        {
            ImmVal::Full(full) =>
            {
                ensure!(
                    tokens.label != InstructionLabel::LUI,
                    "Can't expand LUI value into two instructions. Please use LI instead."
                );
                let (li, lui) = split_full(rd, full, imm.datatype);
                Ok(InstructionsExpanded::LiExpansion(li, lui))
            }
            _others @ ImmVal::Short(_) | _others @ ImmVal::Long(_) =>
            {
                let word = Word::construct_itype_2(tokens.label, rd, imm);
                Ok(InstructionsExpanded::Single(word))
            }
        },

        // ADDI, XORI, etc.
        Operands::IType3 { rd, rs1, imm } =>
        {
            if let ImmVal::Short(_) = imm.imm_val
            {
                let word = Word::construct_itype_3(tokens.label, rd, rs1, imm);
                return Ok(InstructionsExpanded::Single(word));
            }

            // Immediate is loaded into rd first, so rd == rs1 would clobber the source
            ensure!(
                rd != rs1,
                "When destination and source registers are equal (R{rd} = R{rs1}) it cannot be broken into a LI/LUI pair. Please load into a register before hand and use an R-type instruction."
            );

            // rd = rs1 op rd, where rd now holds the immediate
            let r_word = Word::construct_rtype_3(tokens.label.itype_to_rtype_equivalent()?, rd, rs1, rd);

            if let ImmVal::Full(full) = imm.imm_val
            {
                let (li, lui) = split_full(rd, full, imm.datatype);
                Ok(InstructionsExpanded::LiLuiExpansion(li, lui, r_word))
            }
            else
            {
                let li = Word::construct_itype_2(InstructionLabel::LI, rd, imm);
                Ok(InstructionsExpanded::LiExpansion(li, r_word))
            }
        }

        _others @ Operands::RType4 { .. } | _others @ Operands::RType3 { .. } | _others @ Operands::RType2 { .. } =>
        {
            Err(anyhow!("Non I-type entered into I-type assembler"))
        }
    }
}
pub fn assemble_c_type(_instruction_tokens: &TokenStruct) -> Result<InstructionsExpanded>
{
    let mut word = Word::default();
    word.tag = TypeLabel::INSTRUCTION;
    Ok(InstructionsExpanded::Single(word))
}

pub fn assemble_s_type(_instruction_tokens: &TokenStruct) -> Result<InstructionsExpanded>
{
    let mut word = Word::default();
    word.tag = TypeLabel::INSTRUCTION;
    Ok(InstructionsExpanded::Single(word))
}

pub fn assemble_b_type(_instruction_tokens: &TokenStruct) -> Result<InstructionsExpanded>
{
    let word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
    Ok(InstructionsExpanded::Single(word))
}

pub fn assemble_u_type(_instruction_tokens: &TokenStruct) -> Result<InstructionsExpanded>
{
    let mut word = Word::default();
    word.tag = TypeLabel::INSTRUCTION;
    Ok(InstructionsExpanded::Single(word))
}

pub fn assemble_j_type(_instruction_tokens: &TokenStruct) -> Result<InstructionsExpanded>
{
    let mut word = Word::default();
    word.tag = TypeLabel::INSTRUCTION;
    Ok(InstructionsExpanded::Single(word))
}

pub fn assemble_l_type(_instruction_tokens: &TokenStruct) -> Result<InstructionsExpanded>
{
    let mut word = Word::default();
    word.tag = TypeLabel::INSTRUCTION;
    Ok(InstructionsExpanded::Single(word))
}

pub fn assemble_p_type(_instruction_tokens: &TokenStruct) -> Result<InstructionsExpanded>
{
    let mut word = Word::default();
    word.tag = TypeLabel::INSTRUCTION;
    Ok(InstructionsExpanded::Single(word))
}

pub fn assemble_q_type(_instruction_tokens: &TokenStruct) -> Result<InstructionsExpanded>
{
    let mut word = Word::default();
    word.tag = TypeLabel::INSTRUCTION;
    Ok(InstructionsExpanded::Single(word))
}

pub fn assemble(instruction: &str) -> Result<InstructionsExpanded>
{
    use isa::types::labels::InstructionGroup::*;
    let tokens: TokenStruct = super::tokenize_instruction(instruction)
        .with_context(|| format!("Could not tokenize instruction '{instruction}'"))?;
    match tokens.group
    {
        RTYPE => assemble_r_type(&tokens),
        CTYPE => assemble_c_type(&tokens),
        ITYPE => assemble_i_type(&tokens),
        STYPE => assemble_s_type(&tokens),
        BTYPE => assemble_b_type(&tokens),
        UTYPE => assemble_u_type(&tokens),
        JTYPE => assemble_j_type(&tokens),
        LTYPE => assemble_l_type(&tokens),
        PTYPE => assemble_p_type(&tokens),
        QTYPE => assemble_q_type(&tokens),
        VRTYPE => todo!(),
        VITYPE => todo!(),
        MITYPE => todo!(),
        MRTYPE => todo!(),
    }
    .with_context(|| format!("Could not assemble instruction '{instruction}' of group {}", tokens.group))

    //Ok(instruction_bin)
    //let r = instruction_bin?;
    //Ok(r)
}

#[derive(Debug, Clone)]
pub struct ErrorMsg
{
    pub error_string: String,
    pub line: usize,
}

//todo need to do a two pass. first pass assembles all instructions with immediates including branches,
//todo 2nd pass needs to resolve branch labels.
pub fn assemble_all(instruction_vector: &[SourceLine], put_comments: bool) -> Result<Vec<WordAndComment>>
{
    let mut output_buffer: Vec<WordAndComment> = Vec::with_capacity(instruction_vector.len());
    let mut error_vector: Vec<ErrorMsg> = Vec::with_capacity(100);

    for SourceLine { line_num, instruction: source_instruction_string } in instruction_vector
    {
        let instruction_bin = match assemble(source_instruction_string)
        {
            Ok(r) => r,
            Err(e) =>
            {
                error_vector.push(ErrorMsg { error_string: format!("{e:?}"), line: *line_num });
                continue;
            }
        };

        let mut push_to_vec = |word: Word, c: String| {
            //let instruction_string_comment = format!("{}{}", r"\\", source_instruction_string);
            let comment = if put_comments { Some(c) } else { None };
            output_buffer.push(WordAndComment { word, comment });
        };

        let instruction_string_comment =
            if put_comments { format!(r"//{}", source_instruction_string) } else { String::default() };

        use InstructionsExpanded::*;
        match instruction_bin
        {
            Single(word) =>
            {
                push_to_vec(word, instruction_string_comment);
                //let comment = if put_comments { None } else { Some(format!("{instruction_string_comment}")) };
                //output_buffer.push(WordAndComment { word, comment });
            }
            LiExpansion(word1, word2) =>
            {
                let (li_comment, r_comment) = if put_comments
                {
                    (
                        format!("{instruction_string_comment}: LI Expansion Term"),
                        format!("{instruction_string_comment}: R-type equivalent in expansion"),
                    )
                }
                else
                {
                    (String::default(), String::default())
                };
                push_to_vec(word1, li_comment);
                push_to_vec(word2, r_comment);
            }
            LiLuiExpansion(word1, word2, word3) =>
            {
                let (li_comment, lui_comment, r_comment) = if put_comments
                {
                    (
                        format!("{instruction_string_comment}: LI Expansion Term"),
                        format!("{instruction_string_comment}: LUI Expansion Term"),
                        format!("{instruction_string_comment}: R-type equivalent in expansion"),
                    )
                }
                else
                {
                    (String::default(), String::default(), String::default())
                };

                push_to_vec(word1, li_comment);
                push_to_vec(word2, lui_comment);
                push_to_vec(word3, r_comment);
            }
        }
    }

    if !error_vector.is_empty()
    {
        for ErrorMsg { error_string, line } in error_vector
        {
            eprintln!("{} {}: {error_string}\n\n", "Error on line".red().bold(), line.red().bold());
        }
        return Err(anyhow!("ASSEMBLY FAILED"));
    }
    Ok(output_buffer)
}
