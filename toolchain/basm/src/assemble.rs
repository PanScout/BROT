use std::collections::HashMap;
use std::os::unix::raw::ino_t;
use std::vec;

use anyhow::{Context, Result, anyhow, bail, ensure};
use arbitrary_int::{u5, u23, u40};
use isa::InstructionGroup::{BTYPE, ITYPE, JITYPE, JTYPE, MITYPE, VMITYPE};
use isa::constants::*;
use isa::types::{Imm, ImmTypeLabel, ImmVal, InstructionLabel, Operands, TokenStruct, TypeLabel, Word, WordAndComment};
use isa::utils::*;

use owo_colors::OwoColorize;
use proptest::num;

use crate::ProcessingState::{Processed, Unprocessed};
use crate::{SourceLine, tokenize_only_label};
#[derive(Debug, Clone, Copy)]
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

pub fn assemble_tokens(tokens: &TokenStruct) -> Result<InstructionsExpanded>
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

    //let tokens: TokenStruct = super::tokenize_instruction(instruction_struct)
    //    .with_context(|| format!("Could not tokenize instruction '{instruction_struct}'"))?;

    use InstructionsExpanded::*;
    use Operands::*;
    let op = tokens.label;
    let ret = match tokens.operands
    {
        RType4 { rd, rs1, rs2, rs3 } => Single(Word::construct_rtype_4(op, rd, rs1, rs2, rs3)),
        RType3 { rd, rs1, rs2 } => Single(Word::construct_rtype_3(op, rd, rs1, rs2)),
        RType2 { rd, rs1 } => Single(Word::construct_rtype_2(op, rd, rs1)),
        IType3 { rd, rs1, imm } =>
        {
            //Short case nothing needed to do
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
                LiLuiExpansion(li, lui, r_word)
            }
            else
            //Long Case
            {
                let li = Word::construct_itype_2(InstructionLabel::LI, rd, imm);
                LiExpansion(li, r_word)
            }
        }
        IType2 { rd, imm } => match imm.imm_val
        {
            ImmVal::Full(full) =>
            {
                ensure!(
                    tokens.label != InstructionLabel::LUI,
                    "Can't expand LUI value into two instructions. Please use LI instead."
                );
                let (li, lui) = split_full(rd, full, imm.datatype);
                LiExpansion(li, lui)
            }
            _others @ ImmVal::Short(_) | _others @ ImmVal::Long(_) =>
            {
                let word = Word::construct_itype_2(tokens.label, rd, imm);
                Single(word)
            }
        },
        RType1 { rd } => Single(Word::construct_rtype_1(op, rd)),
        Stype0 => Single(Word::construct_stype_0(op)),
        JIType1 { imm } => Single(Word::construct_jitype_1(op, imm)),
        Jtype1 { rs1 } => Single(Word::construct_jtype_1(op, rs1)),
        JItype2 { rd, imm } => Single(Word::construct_jitype_2(op, rd, imm)),
        Jtype2 { rd, rs1 } => Single(Word::construct_jtype_2(op, rd, rs1)),
        Btype2 { rs1, imm } => Single(Word::construct_btype_2(op, rs1, imm)),
        Qtype1 { rd } => Single(Word::construct_qtype_1(op, rd)),
        QRtype1 { rs1 } => Single(Word::construct_qrtype_1(op, rs1)),
        VRtype2 { rd, vs1 } => Single(Word::construct_vr_type_2(op, rd, vs1)),
        VMtype3 { vd, vs1, vs2 } => Single(Word::construct_vm_type_3(op, vd, vs1, vs2)),
        VMItype3 { vd, vs1, imm } => Single(Word::construct_vmi_type_3(op, vd, vs1, imm)),
        MIType3 { rd, rs1, imm } => Single(Word::construct_mi_type_3(op, rd, rs1, imm)),
        MRType3 { rd, rs1, vs2 } => Single(Word::construct_mr_type_3(op, rd, rs1, vs2)),
    };
    Ok(ret)
}

pub fn assemble(instruction: &str) -> Result<InstructionsExpanded>
{
    let tokens: TokenStruct = super::tokenize_instruction(instruction)
        .with_context(|| format!("Could not tokenize instruction '{instruction}'"))?;

    assemble_tokens(&tokens)
        .with_context(|| format!("Could tokenize but could not assemble. Token struct was {:?}", tokens))
}

#[derive(Debug, Clone)]
pub struct ErrorMsg
{
    pub error_string: String,
    pub line: usize,
}
#[derive(Clone)]
pub enum ProcessingState
{
    Processed(Word),
    Unprocessed(SourceLine),
}
//This is O(n^3) and ass I know stfu
pub fn assemble_sourcelines(instruction_vector: &[ProcessingState], put_comments: bool) -> Result<Vec<WordAndComment>>
{
    //todod make the input a vec of ProcessingState
    fn is_flow_labal(label: &str) -> bool
    {
        label.ends_with(':') && !label.contains(|c: char| char::is_ascii_whitespace(&c))
    }
    //Map all the states to unprocessed
    let mut first_pass_buffer: Vec<ProcessingState> = Vec::with_capacity(instruction_vector.len());
    //Now we are to process only the I-type instructions
    for instr in instruction_vector
    {
        if let ProcessingState::Unprocessed(sline) = instr
        {
            let instruction_str = &sline.instruction;

            if is_flow_labal(instruction_str)
            {
                //This is a valid label skip and put it in the 2nd pass buffer.
                first_pass_buffer.push(instr.clone());
                continue;
            }

            let label: InstructionLabel = tokenize_only_label(&sline.instruction)?;
            let group = label.group();
            //We expand everything thats not a branch or loop
            if !matches!(group, BTYPE | JITYPE)
            {
                //We assemble, expand if needed and put in the buffer as processed
                let expanded = assemble(&sline.instruction)
                    .with_context(|| format!("Could not assemble '{instruction_str}' on line {}", sline.line_num))?
                    .to_vec();
                for w in expanded
                {
                    first_pass_buffer.push(Processed(w));
                }
            }
        }
    }

    //Build loop table
    let mut loop_hash_table: HashMap<String, u64> = HashMap::new();
    let mut number_of_labels = 0;
    for (index, ps) in first_pass_buffer.iter().enumerate()
    {
        if let Unprocessed(sl) = ps
        {
            if is_flow_labal(sl.instruction.as_str())
            {
                ensure!(
                    !loop_hash_table.contains_key(&sl.instruction),
                    "There are two loop labels with the same name. Conflict is '{}' on line {}",
                    sl.instruction,
                    sl.line_num
                );
                loop_hash_table.insert(
                    sl.instruction.strip_prefix(':').context("Loop label missing ':'!")?.to_string(),
                    index as u64,
                );
                number_of_labels += 1;
            }
        }
    }

    for (_, v) in loop_hash_table.iter_mut()
    {
        *v -= number_of_labels;
    }

    let mut second_pass_buffer: Vec<Word> = Vec::with_capacity(first_pass_buffer.len());
    for instr in first_pass_buffer.iter_mut()
    {
        match instr
        {
            Processed(word) =>
            {
                second_pass_buffer.push(*word);
            }
            Unprocessed(sline) =>
            {
                if is_flow_labal(&sline.instruction)
                {
                    //Skip labels
                    continue;
                }

                let label: InstructionLabel = tokenize_only_label(&sline.instruction)?;
                let group = label.group();
                //Ignore JR types
                if matches!(group, BTYPE | JITYPE)
                {
                    let loop_label = sline
                        .instruction
                        .split_ascii_whitespace()
                        .last()
                        .with_context(|| format!("Instruction '{} is missing a label!'", sline.instruction))?;
                    let address = loop_hash_table.get(loop_label).with_context(|| {
                        format!(
                            "Label {loop_label} refers to a branch that doesn't exist! In instruction '{} on line {}'",
                            sline.instruction, sline.line_num
                        )
                    })?.clone();
                    let address_string = format!("{}:UINT", address.to_string());
                    sline.instruction.replace(loop_label, &address_string);
                }
            }
        }
    }
    Ok(second_pass_buffer)

    //Now we go through and process all I types

    //let mut output_buffer: Vec<WordAndComment> = Vec::with_capacity(instruction_vector.len());
    //let mut error_vector: Vec<ErrorMsg> = Vec::with_capacity(100);
    //
    //let mut push_to_vec = |word: Word, c: String| {
    //    let comment = if put_comments { Some(c) } else { None };
    //    output_buffer.push(WordAndComment { word, comment });
    //};
    //
    //for SourceLine { line_num, instruction: source_instruction_string } in instruction_vector
    //{
    //    let instruction_bin = match assemble_tokens(source_instruction_string)
    //    {
    //        Ok(r) => r,
    //        Err(e) =>
    //        {
    //            error_vector.push(ErrorMsg { error_string: format!("{e:?}"), line: *line_num });
    //            continue;
    //        }
    //    };
    //
    //    let instruction_string_comment =
    //        if put_comments { format!(r"//{}", source_instruction_string) } else { String::default() };
    //
    //    let expansion_comment = |term: &str| {
    //        if put_comments { format!("{instruction_string_comment}: {term}") } else { String::default() }
    //    };
    //
    //    use InstructionsExpanded::*;
    //    match instruction_bin
    //    {
    //        Single(word) =>
    //        {
    //            push_to_vec(word, instruction_string_comment);
    //        }
    //        LiExpansion(word1, word2) =>
    //        {
    //            let li_comment = expansion_comment("LI Expansion Term");
    //            let r_comment = expansion_comment("R-type equivalent in expansion");
    //
    //            push_to_vec(word1, li_comment);
    //            push_to_vec(word2, r_comment);
    //        }
    //        LiLuiExpansion(word1, word2, word3) =>
    //        {
    //            let li_comment = expansion_comment("LI Expansion Term");
    //            let lui_comment = expansion_comment("LUI Expansion Term");
    //            let r_comment = expansion_comment("R-type equivalent in expansion");
    //
    //            push_to_vec(word1, li_comment);
    //            push_to_vec(word2, lui_comment);
    //            push_to_vec(word3, r_comment);
    //        }
    //    }
    //}
    //
    //if !error_vector.is_empty()
    //{
    //    for ErrorMsg { error_string, line } in error_vector
    //    {
    //        eprintln!("{} {}: {error_string}\n\n", "Error on line".red().bold(), line.red().bold());
    //    }
    //    bail!("");
    //}
    //Ok(output_buffer)
}
