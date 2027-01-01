use std::collections::HashMap;
use std::{assert_matches, vec};

use anyhow::{Context, Result, bail, ensure};
use arbitrary_int::{u5, u18, u23, u40};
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
    // LI holds lower 23 bits, and LUI upper 17
    fn split_full(rd: Reg, full: u40, datatype: ImmTypeLabel) -> (Word, Word)
    {
        use isa::Operands::IType2;

        let lower = Imm { imm_val: ImmVal::Long(u23::new(extract_bits(full, LONG_IMM_VAL_FIELD).into())), tag: datatype };
        let upper_range = BitRange::new(39, 23);
        let upper = Imm { imm_val: ImmVal::Short(u18::new(extract_bits(full, upper_range).into())), tag: datatype };

        let li = Word::construct(InstructionLabel::LI, IType2 { rd, imm: lower });
        let lui = Word::construct(InstructionLabel::LUI, IType2 { rd, imm: upper });

        (li, lui)
    }

    use InstructionsExpanded::*;
    use isa::Operands::*;

    let op = tokens.label;

    let ret = match tokens.operands
    {
        IType3 { rd, rs1, imm } =>
        {
            // Short case: nothing to split
            if let ImmVal::Short(_) = imm.imm_val
            {
                Single(Word::construct(op, IType3 { rd, rs1, imm }))
            }
            else
            {
                // Immediate is loaded into rd first, so rd == rs1 would clobber the source
                ensure!(
                    rd != rs1,
                    "When destination and source registers are equal (R{} = R{}) it cannot be broken into a LI/LUI pair. Please load into a register before hand and use an R-type instruction.",
                    rd.0,
                    rs1.0
                );

                // rd = rs1 op rd, where rd now holds the immediate
                let r_word = Word::construct(op.itype_to_rtype_equivalent()?, RType3 { rd, rs1, rs2: rd });

                if let ImmVal::Full(full) = imm.imm_val
                {
                    let (li, lui) = split_full(rd, full, imm.tag);
                    LiLuiExpansion(li, lui, r_word)
                }
                else
                // Long case
                {
                    let li = Word::construct(InstructionLabel::LI, IType2 { rd, imm });
                    LiExpansion(li, r_word)
                }
            }
        }
        IType2 { rd, imm } => match imm.imm_val
        {
            ImmVal::Full(full) =>
            {
                ensure!(op != InstructionLabel::LUI, "Can't expand LUI value into two instructions. Please use LI instead.");
                let (li, lui) = split_full(rd, full, imm.tag);
                LiExpansion(li, lui)
            }
            _others @ ImmVal::Short(_) | _others @ ImmVal::Long(_) => Single(Word::construct(op, IType2 { rd, imm })),
        },
        //Normal words no expansions.
        operands => Single(Word::construct(op, operands)),
    };

    Ok(ret)
}
pub fn assemble(instruction: &str) -> Result<InstructionsExpanded>
{
    let tokens: TokenStruct = super::tokenize_instruction(instruction).with_context(|| format!("Could not tokenize instruction '{instruction}'"))?;

    assemble_tokens(&tokens).with_context(|| format!("Could tokenize but could not assemble. Token struct was {:?}", tokens))
}

#[derive(Debug, Clone)]
pub struct ErrorMsg
{
    pub error_string: String,
    pub line: u64,
}
#[derive(Debug, Clone)]
pub enum ProcessingState
{
    Processed(WordPlusComment),
    Unprocessed(SourceLine),
}

fn is_flow_label(label: &str) -> bool
{
    label.ends_with(':') && !label.contains(|c: char| char::is_ascii_whitespace(&c))
}

fn generate_instruction_string_comment(instruction_str: &str, put_comments: bool) -> Option<String>
{
    if put_comments { Some(format!(r"//{}", instruction_str)) } else { None }
}

fn generate_expansion_comment(instruction_str: &str, term: &str, put_comments: bool) -> Option<String>
{
    if put_comments { Some(format!("{}: {term}", generate_instruction_string_comment(instruction_str, put_comments).unwrap_or_default())) } else { None }
}

fn insert_into_buffer(buf: &mut Vec<ProcessingState>, mut expanded: Vec<Word>, instruction_str: &str, put_comments: bool)
{
    expanded.reverse();
    if expanded.len() >= 2
    {
        buf.push(Processed(WordPlusComment {
            word: expanded.pop().unwrap(),
            comment: generate_expansion_comment(instruction_str, "LI Expansion of immediate", put_comments),
        }));
        if expanded.len() >= 2
        //cause we just popped!
        {
            buf.push(Processed(WordPlusComment {
                word: expanded.pop().unwrap(),
                comment: generate_expansion_comment(instruction_str, "LUI Expansion of immediate", put_comments),
            }));
        }
    }
    buf.push(Processed(WordPlusComment { word: *expanded.first().unwrap(), comment: generate_instruction_string_comment(instruction_str, put_comments) }));
}

//Expand all non loops
fn assemble_sourcelines_first_pass(instruction_vector: &[ProcessingState], put_comments: bool) -> Result<Vec<ProcessingState>>
{
    let mut ret: Vec<ProcessingState> = Vec::with_capacity(instruction_vector.len());
    let mut error_list: Vec<ErrorMsg> = Vec::with_capacity(instruction_vector.len());

    for instr in instruction_vector
    {
        if let Unprocessed(SourceLine { line_num, instruction: instruction_str }) = instr
        {
            if is_flow_label(instruction_str)
            {
                ret.push(Unprocessed(SourceLine { line_num: *line_num, instruction: instruction_str.clone() }));
                continue;
            }
            let (_label, group) = tokenize_only_label(instruction_str)?;
            //We expand everything thats not a branch or loop
            if !matches!(group, BTYPE | JITYPE)
            {
                //We assemble, expand if needed and put in the buffer as processed
                let expanded = assemble(instruction_str).with_context(|| format!("Could not assemble '{instruction_str}' on line {}", line_num));

                match expanded
                {
                    Ok(w) => insert_into_buffer(&mut ret, w.to_vec(), instruction_str, put_comments),
                    Err(e) => error_list.push(ErrorMsg { error_string: format!("{:?}", e), line: *line_num }),
                }
            }
            else
            {
                ret.push(Unprocessed(SourceLine { line_num: *line_num, instruction: instruction_str.to_string() }));
            }
        }
    }

    if !error_list.is_empty()
    {
        for ErrorMsg { error_string, line } in &error_list
        {
            eprintln!("Error on line {:>05}: {}", line, error_string)
        }
        bail!("Assembly Failed");
    }

    Ok(ret)
}
//Build hash table.
fn assemble_sourcelines_second_pass(instruction_vector: Vec<ProcessingState>) -> Result<(Vec<ProcessingState>, HashMap<String, u64>)>
{
    let mut ret: Vec<ProcessingState> = Vec::with_capacity(instruction_vector.len());
    let mut loop_hash_table: HashMap<String, u64> = HashMap::new();
    let mut number_of_labels = 0;

    for (index, instruction) in instruction_vector.iter().enumerate()
    {
        match instruction
        {
            Processed(word_plus_comment) => ret.push(Processed(word_plus_comment.clone())),
            Unprocessed(SourceLine { line_num, instruction: instruction_str }) =>
            {
                if is_flow_label(instruction_str)
                {
                    ensure!(
                        !loop_hash_table.contains_key(&instruction_str[..instruction_str.len() - 1]),
                        "There are two loop labels with the same name. Conflict is '{instruction_str}' on line {line_num}",
                    );
                    loop_hash_table.insert(instruction_str[..instruction_str.len() - 1].to_owned(), (index as u64) - number_of_labels);
                    number_of_labels += 1;
                    continue;
                }
                else
                {
                    ret.push(Unprocessed(SourceLine { line_num: *line_num, instruction: instruction_str.clone() }));
                }
            }
        }
    }
    Ok((ret, loop_hash_table))
}

fn replace_label(instruction_str: &str, address: u64) -> Result<String>
{
    let address_string: String = format!("{}:UINT", address);
    let mut beginning: Vec<&str> = instruction_str.split_ascii_whitespace().collect();
    beginning.pop();
    ensure!(beginning.len() == 2, "Label instruction is of improper format! Didn't spilt properly while mapping label. Was '{instruction_str}'");
    beginning.push(&address_string);
    Ok(beginning.join(" "))
}

fn assemble_sourcelines_third_pass(
    instruction_vector: Vec<ProcessingState>,
    loop_hash_table: HashMap<String, u64>,
    put_comments: bool,
) -> Result<Vec<WordPlusComment>>
{
    let mut ret: Vec<WordPlusComment> = Vec::with_capacity(instruction_vector.len());
    let mut error_list: Vec<ErrorMsg> = Vec::with_capacity(instruction_vector.len());

    for instruction in instruction_vector
    {
        match instruction
        {
            Processed(word_plus_comment) => ret.push(word_plus_comment.clone()),
            //Should only be the branch immediates now
            Unprocessed(SourceLine { line_num, instruction: instruction_str }) =>
            {
                let (_label, group) = tokenize_only_label(&instruction_str)?;
                assert_matches!(group, BTYPE | JITYPE);
                let loop_label =
                    instruction_str.split_ascii_whitespace().last().with_context(|| format!("Instruction '{}' is missing a label!'", instruction_str))?;

                let address = loop_hash_table.get(loop_label).with_context(|| {
                    format!("Label {loop_label} refers to a branch that doesn't exist! In instruction '{} on line {}'", instruction_str, line_num)
                })?;

                //let instruction_str = replace_label(instruction_str, *address).context("Issue mapping label");
                let instruction_str = match replace_label(&instruction_str, *address).context("Issue mapping label")
                {
                    Ok(s) => s,
                    Err(e) =>
                    {
                        error_list.push(ErrorMsg { error_string: format!("{:?}", e), line: line_num });
                        continue;
                    }
                };

                let assembled = assemble(&instruction_str).with_context(|| format!("Could not assemble '{instruction_str}' on line {}", line_num));

                match assembled
                {
                    Ok(w) =>
                    {
                        assert_eq!(w.to_vec().len(), 1);
                        ret.push(WordPlusComment {
                            word: *w.to_vec().last().unwrap(),
                            comment: generate_instruction_string_comment(&instruction_str, put_comments),
                        });
                    }
                    Err(e) => error_list.push(ErrorMsg { error_string: format!("{:?}", e), line: line_num }),
                }
            }
        }
    }
    if !error_list.is_empty()
    {
        for ErrorMsg { error_string, line } in &error_list
        {
            eprintln!("Error on line {:>05}: {}", line, error_string)
        }
        bail!("Assembly Failed");
    }
    Ok(ret)
}

pub fn assemble_passes(instruction_vector: &[ProcessingState], put_comments: bool) -> Result<Vec<WordPlusComment>>
{
    let first_pass = assemble_sourcelines_first_pass(instruction_vector, put_comments).context("Issue during first pass assembly")?;
    let (second_pass, loop_hash_table) = assemble_sourcelines_second_pass(first_pass).context("Issue during second pass assembly")?;
    let third_pass = assemble_sourcelines_third_pass(second_pass, loop_hash_table, put_comments).context("Issue during third pass assembly")?;
    Ok(third_pass)
}
