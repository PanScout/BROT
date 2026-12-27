use std::collections::HashMap;
use std::vec;

use anyhow::{Context, Result, bail, ensure};
use arbitrary_int::{u5, u23, u40};
use isa::InstructionGroup::{BTYPE, JITYPE};
use isa::types::{Imm, ImmTypeLabel, ImmVal, InstructionLabel, TokenStruct, Word, WordPlusComment};
use isa::utils::*;
use isa::{Reg, constants::*};
use smallvec::SmallVec;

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
    fn split_full(rd: Reg, full: u40, datatype: ImmTypeLabel) -> (Word, Word)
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
    use isa::Operands::*;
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
                "When destination and source registers are equal (R{} = R{}) it cannot be broken into a LI/LUI pair. Please load into a register before hand and use an R-type instruction.",
                rd.0,
                rs1.0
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
        Stype0 => Single(Word::construct_stype_0(op)),
        JIType1 { imm } => Single(Word::construct_jitype_1(op, imm)),
        Jtype1 { rs1 } => Single(Word::construct_jtype_1(op, rs1)),
        JItype2 { rd, imm } => Single(Word::construct_jitype_2(op, rd, imm)),
        Jtype2 { rd, rs1 } => Single(Word::construct_jtype_2(op, rd, rs1)),
        Btype2 { rs1, imm } => Single(Word::construct_btype_2(op, rs1, imm)),
        Qtype1 { rd } => Single(Word::construct_qtype_1(op, rd)),
        QRtype1 { rs1 } => Single(Word::construct_qrtype_1(op, rs1)),
        VRtype2 { rd, vs1 } => Single(Word::construct_vr_type_2(op, rd, vs1)),
        VMtype3 { vd, vs1, rs2 } => Single(Word::construct_vm_type_3(op, vd, vs1, rs2)),
        VMItype3 { vd, vs1, imm } => Single(Word::construct_vmi_type_3(op, vd, vs1, imm)),
        MIType3 { rd, vs1, imm } => Single(Word::construct_mi_type_3(op, rd, vs1, imm)),
        MRType3 { rd, vs1, rs2 } => Single(Word::construct_mr_type_3(op, rd, vs1, rs2)),
        VMRType3 { vd, vs1, rs2 } => Single(Word::construct_vmr_type_3(op, vd, vs1, rs2)),
        VMEMIType3 { vd, vs1, imm } => Single(Word::construct_vmemi_type_3(op, vd, vs1, imm)),
        VRType4 { vd, vs1, rs2, rs3 } => Single(Word::construct_vr_type_4(op, vd, vs1, rs2, rs3)),
        RVRType2 { vd, vs1 } => Single(Word::cosntruct_rvr_type_2(op, vd, vs1)),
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
    pub line: u64,
}
#[derive(Clone)]
pub enum ProcessingState
{
    Processed(WordPlusComment),
    Unprocessed(SourceLine),
}

fn is_flow_label(label: &str) -> bool
{
    label.ends_with(':') && !label.contains(|c: char| char::is_ascii_whitespace(&c))
}

pub fn assemble_sourcelines(instruction_vector: &[ProcessingState], put_comments: bool)
-> Result<Vec<WordPlusComment>>
{
    let mut error_list: Vec<ErrorMsg> = Vec::with_capacity(100);

    let generate_instruction_string_comment = |sline: &SourceLine| {
        if put_comments { Some(format!(r"//{}", sline.instruction)) } else { None }
    };

    let generate_expansion_comment = |sline: &SourceLine, term: &str| {
        if put_comments
        {
            Some(format!("{}: {term}", generate_instruction_string_comment(sline).unwrap_or_default()))
        }
        else
        {
            None
        }
    };

    let insert_into_buffer = |buf: &mut Vec<ProcessingState>, expanded: &Vec<Word>, sline: &SourceLine| {
        if expanded.len() == 1
        {
            buf.push(Processed(WordPlusComment {
                word: *expanded.first().unwrap(),
                comment: generate_instruction_string_comment(sline),
            }));
        }
        else if expanded.len() == 2
        {
            buf.push(Processed(WordPlusComment {
                word: *expanded.first().unwrap(),
                comment: generate_expansion_comment(sline, "LI Expansion of immediate"),
            }));
            buf.push(Processed(WordPlusComment {
                word: *expanded.first().unwrap(),
                comment: generate_instruction_string_comment(sline),
            }));
        }
        else if expanded.len() == 3
        {
            buf.push(Processed(WordPlusComment {
                word: *expanded.first().unwrap(),
                comment: generate_expansion_comment(sline, "LI Expansion of immediate"),
            }));
            buf.push(Processed(WordPlusComment {
                word: *expanded.first().unwrap(),
                comment: generate_expansion_comment(sline, "LUI Expansion of immediate"),
            }));

            buf.push(Processed(WordPlusComment {
                word: *expanded.first().unwrap(),
                comment: generate_instruction_string_comment(sline),
            }));
        }
    };

    let mut first_pass_buffer: Vec<ProcessingState> = Vec::with_capacity(instruction_vector.len());
    let mut loop_hash_table: HashMap<String, u64> = HashMap::new();
    let mut number_of_labels = 0;

    //Now we are to process only the I-type instructions
    for (index, instr) in instruction_vector.iter().enumerate()
    {
        if let ProcessingState::Unprocessed(sline) = instr
        {
            let instruction_str = &sline.instruction;

            if is_flow_label(instruction_str)
            {
                //This is a valid label skip and put it in the 2nd pass buffer.
                ensure!(
                    !loop_hash_table.contains_key(&instruction_str[..instruction_str.len() - 1]),
                    "There are two loop labels with the same name. Conflict is '{}' on line {}",
                    instruction_str,
                    sline.line_num
                );
                //first_pass_buffer.push(instr.clone());
                loop_hash_table
                    .insert(instruction_str[..instruction_str.len() - 1].to_owned(), (index as u64) - number_of_labels);
                number_of_labels += 1;
                continue;
            }

            let (_label, group) = tokenize_only_label(&sline.instruction)?;
            //We expand everything thats not a branch or loop
            if !matches!(group, BTYPE | JITYPE)
            {
                //We assemble, expand if needed and put in the buffer as processed
                let expanded = assemble(&sline.instruction)
                    .with_context(|| format!("Could not assemble '{instruction_str}' on line {}", sline.line_num));

                match expanded
                {
                    Ok(w) => insert_into_buffer(&mut first_pass_buffer, &w.to_vec(), sline),
                    Err(e) => error_list.push(ErrorMsg { error_string: format!("{:?}", e), line: sline.line_num }),
                }
            }
        }
    }

    let mut second_pass_buffer: Vec<WordPlusComment> = Vec::with_capacity(first_pass_buffer.len());
    for instr in first_pass_buffer.iter_mut()
    {
        match instr
        {
            Processed(word) =>
            {
                second_pass_buffer.push(word.clone());
            }
            Unprocessed(sline) =>
            {
                let instruction_str = &sline.instruction;

                let (_label, group) = tokenize_only_label(instruction_str)?;

                //Ignore JR types
                if matches!(group, BTYPE | JITYPE)
                {
                    let loop_label = instruction_str
                        .split_ascii_whitespace()
                        .last()
                        .with_context(|| format!("Instruction '{}' is missing a label!'", instruction_str))?;

                    let address = loop_hash_table.get(loop_label).with_context(|| {
                        format!(
                            "Label {loop_label} refers to a branch that doesn't exist! In instruction '{} on line {}'",
                            instruction_str, sline.line_num
                        )
                    })?;

                    //let instruction_str = replace_label(instruction_str, *address).context("Issue mapping label");
                    let instruction_str = match replace_label(instruction_str, *address).context("Issue mapping label")
                    {
                        Ok(s) => s,
                        Err(e) =>
                        {
                            error_list.push(ErrorMsg { error_string: format!("{:?}", e), line: sline.line_num });
                            continue;
                        }
                    };

                    let assembled = assemble(&instruction_str)
                        .with_context(|| format!("Could not assemble '{instruction_str}' on line {}", sline.line_num));

                    match assembled
                    {
                        Ok(w) =>
                        {
                            assert_eq!(w.to_vec().len(), 1);
                            second_pass_buffer.push(WordPlusComment {
                                word: *w.to_vec().last().unwrap(),
                                comment: generate_instruction_string_comment(sline),
                            });
                        }
                        Err(e) => error_list.push(ErrorMsg { error_string: format!("{:?}", e), line: sline.line_num }),
                    }
                }
            }
        }
    }

    if error_list.len() > 0
    {
        for ErrorMsg { error_string, line } in &error_list
        {
            eprintln!("Error on line {:>05}: {}", line, error_string)
        }
        bail!("Assembly Failed");
    }

    Ok(second_pass_buffer)
}

fn replace_label(instruction_str: &str, address: u64) -> Result<String>
{
    let address_string: String = format!("{}:UINT", address);

    let mut beginning: Vec<&str> = instruction_str.split_ascii_whitespace().rev().skip(1).collect();
    ensure!(
        beginning.len() == 2,
        "Label instruction is of improper format! Didn't spilt properly while mapping label. Was '{instruction_str}'"
    );
    beginning.push(&address_string);
    Ok(beginning.join(" "))
}
