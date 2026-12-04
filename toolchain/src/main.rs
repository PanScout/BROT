use std::{env, range::Range};

use anyhow::{Result, anyhow, bail, ensure};
use basm::read_and_clean_input;
use isa::{
    constants::MEM_SIZE,
    types::{
        EncodingType::{self, HexC},
        Word,
    },
    utils::hex_to_instr_word,
};

const HELP_MESSAGE: &str = r"brot - Toolchain for the BROT ISA. Includes assembler and emulator.

Usage:
    brot <input>.basm [OPTIONS] 
    brot asm  <input>.basm [-o <output>] [OPTIONS]
    brot run  <input>.bvm [OPTIONS]

Modes:
    (none) Assemble and run a source file directly. 
    asm:   Assemble a source file into a binary .bvm file.
    run:   Run a .bvm file in the emulator.

I/O:
    <input> : A .basm source file for compile and go or the assembler, a bvm file for the emulator.
    [output]: A .basm file or a .bvm file. If none is specfied a.bvm or a.basm is used.

Options
    -r BEGIN..END : Specifes the range of PC values in which the states are printed. If none is specfied, all states are printed.
        Range is [BEGIN,END). Valid for CAG and run
    -t [TRACE_NAME].txt: Outputs a text file containg a capture of the VM step at each step specfied by -r.
    -h : Print this message
    -hc: Assemble the file into a hex string per line, with comments.
    -h : Assemble the file into a hex string per line, without comments.
    -b : Assemble the file into a binary file.

Examples:
    brot pi.basm -r 0..101 -t pi_trace.txt
    brot asm pi.basm [OPTIONS] -o pi.bvm 
    brot run pi.bvm [OPTIONS]
";

#[derive(Debug, Clone)]
pub struct BasmArgs
{
    pub input_file: String, //You need this, not optional
    pub output_file: String,
    pub output_encoding: EncodingType,
}

impl Default for BasmArgs
{
    fn default() -> Self
    {
        Self { input_file: Default::default(), output_file: "a.bvm".to_owned(), output_encoding: Default::default() }
    }
}

#[derive(Debug, Clone)]
pub struct BvmArgs
{
    pub input_file: String,
    pub trace_file_name: Option<String>,
    pub pc_range: Range<usize>,
}
impl Default for BvmArgs
{
    fn default() -> Self
    {
        Self { input_file: Default::default(), trace_file_name: Default::default(), pc_range: Range::from(0..MEM_SIZE) }
    }
}

fn read_bvm_hex_to_strings(input: &String) -> Result<Vec<Word>>
{
    const HEX_LENGTH: usize = 12;
    let mut string_bin: Vec<String> = std::fs::read_to_string(input)
        .unwrap_or_else(|input| panic!("Could not open input file: {input}!"))
        .lines()
        .map(|s| s.to_string())
        .collect();
    let mut word_vec: Vec<Word> = Vec::with_capacity(string_bin.len());

    for line_string in string_bin.iter_mut()
    {
        ensure!(line_string != r"//", "Comment comes before instructions. Did you edit the binary file?");
        ensure!(!line_string.starts_with(r"//"), "Comment comes before instructions. Did you edit the binary file?");
        ensure!(!line_string.starts_with(r"\\"), "No backwards Slashes!");
        *line_string = line_string.split(r"//").next().unwrap().trim().to_string();
        pretty_assertions::assert_eq!(
            line_string.len(),
            HEX_LENGTH,
            "Final hex string is of improper length. String was:\n'{line_string}'"
        );
    }

    for line in string_bin
    {
        word_vec.push(hex_to_instr_word(&line)?);
    }
    Ok(word_vec)
}

fn run_bvm(word_vector: Vec<Word>, pc_range: Range<usize>, trace_file_name: &Option<String>) -> Result<()>
{
    let mut vm: bvm::BvmState = bvm::BvmState::default();
    let to_trace_flag = trace_file_name.is_some();
    let trace_string = match bvm::execute_code(&mut vm, word_vector, pc_range, to_trace_flag)
    {
        Ok(t) =>
        {
            println!("PROGRAM FINISHED!");
            t
        }
        Err(e) =>
        {
            panic!("Could not finish program due to {e}")
        }
    };
    match trace_string
    {
        Some(t) =>
        {
            assert!(
                trace_file_name.is_some(),
                "Has a trace string even though no file name for the trace was provided. BUG!"
            );
            let file_name = trace_file_name.clone().unwrap();
            println!("Writing trace to '{}'", file_name);
            std::fs::write(file_name, t)?;
        }
        None =>
        {
            println!("No trace provided, exiting");
        }
    }
    Ok(())
}
//Run a basm file straight to tracing.
fn compile_and_go(args: Vec<String>) -> Result<()>
{
    const PUT_COMMENTS: bool = false;
    const IS_COMPILE_AND_GO: bool = true;

    let arg_struct = bvm_args_parse(args, IS_COMPILE_AND_GO)?;
    let source_vector = read_and_clean_input(&arg_struct.input_file)?;
    let instruction_vector: Vec<Word> =
        basm::assemble_all(&source_vector, PUT_COMMENTS).iter().map(|wc| wc.word).collect();

    println!("ASSEMBLY SUCCESSFUL");
    println!("Running..");
    run_bvm(instruction_vector, arg_struct.pc_range, &arg_struct.trace_file_name)?;
    Ok(())
}

fn asm_invocation_parse(mut args: Vec<String>) -> Result<BasmArgs>
{
    let mut arg_struct = BasmArgs::default();
    args.remove(0);
    args.reverse();
    while let Some(word) = args.pop()
    {
        match word.as_str()
        {
            "-h" => arg_struct.output_encoding = EncodingType::Hex,
            "-hc" => arg_struct.output_encoding = EncodingType::HexC,
            "-b" =>
            {
                arg_struct.output_encoding = EncodingType::Bin;
                todo!("Binary encoding not implemented yet!");
            }
            "-o" =>
            {
                let output_file_name = args.pop().ok_or_else(|| anyhow!("No output file name provided with -o!"))?;
                arg_struct.output_file = output_file_name;
            }
            others =>
            {
                if others.ends_with(".basm")
                {
                    arg_struct.input_file = others.into();
                }
                else
                {
                    bail!("Invalid flag or file not ending in '.basm' found in compile and go invocation: '{others}'");
                }
            }
        }
    }
    Ok(arg_struct)
}
fn asm_invocation(args: Vec<String>) -> Result<()>
{
    let arg_struct = asm_invocation_parse(args)?;

    let put_comments = arg_struct.output_encoding == HexC;
    let source_vec = read_and_clean_input(&arg_struct.input_file)?;
    let word_comment_vec = basm::assemble_all(&source_vec, put_comments);
    let output_string: String =
        word_comment_vec.iter().map(|wc| wc.to_hex(arg_struct.output_encoding)).collect::<Vec<String>>().join("\n");

    std::fs::write(&arg_struct.output_file, output_string)?;
    println!("SUCESS: Wrote to '{}'", arg_struct.output_file);
    Ok(())
}

fn bvm_args_parse(mut args: Vec<String>, compile_and_go_flag: bool) -> Result<BvmArgs>
{
    args.remove(0);
    args.reverse();
    let mut arg_struct = BvmArgs::default();

    while let Some(word) = args.pop()
    {
        match word.as_str()
        {
            "-r" =>
            {
                let Some(pc_range) = args.pop()
                else
                {
                    bail!("Couldn't parse range, is missing.");
                };

                let Some((start, end)) = pc_range.split_once("..")
                else
                {
                    bail!("Provided range does not include '..' got '{pc_range}.\nSynatx is START..END.");
                };

                let Ok(start) = start.parse::<usize>()
                else
                {
                    bail!("Couldn't parse start range on index got {}.", start);
                };

                let Ok(end) = end.parse::<usize>()
                else
                {
                    bail!("Couldn't parse end range on index got {}.", end);
                };

                ensure!(start >= end, "Start is less than end! This is invalid got a range of '{start}..{end}'");

                arg_struct.pc_range = Range::from(start..end)
            }
            "-t" =>
            {
                let Some(trace_name) = args.pop()
                else
                {
                    bail!("Couldn't parse trace name! Doesn't exist");
                };

                ensure!(trace_name.ends_with(".txt"), "Trace file must be a text file for now. End it with .txt");
                arg_struct.trace_file_name = Some(trace_name);
            }
            others =>
            {
                if others.ends_with(".bvm") || (others.ends_with(".basm") && compile_and_go_flag)
                {
                    arg_struct.input_file = others.into();
                }
                else
                {
                    if compile_and_go_flag
                    {
                        bail!(
                            "Invalid flag or file not ending in '.basm' found in compile and go invocation: '{others}'"
                        );
                    }
                    else
                    {
                        bail!("Invalid flag or file not ending in '.bvm' found in run invocation: '{others}'");
                    }
                }
            }
        }
    }

    ensure!(!arg_struct.input_file.is_empty(), "No input file found!");
    Ok(arg_struct)
}

fn run_invocation(args: Vec<String>) -> Result<()>
{
    const IS_COMPILE_AND_GO: bool = false;
    let arg_struct = bvm_args_parse(args, IS_COMPILE_AND_GO)?;
    let word_vector = read_bvm_hex_to_strings(&arg_struct.input_file)?;
    run_bvm(word_vector, arg_struct.pc_range, &arg_struct.trace_file_name)?;
    Ok(())
}

fn main() -> Result<()>
{
    let args: Vec<String> = env::args().skip(1).collect();
    let argc = args.len();
    ensure!(!args.is_empty(), "No args supplied, exiting.\n{HELP_MESSAGE}");
    ensure!(argc >= 2, "Invalid number of args, got '{}' expected at least 2.\nPlease refer to -h", argc);

    match args[0].to_lowercase().as_str()
    {
        "-i" => compile_and_go(args)?,
        "asm" => asm_invocation(args)?,
        "run" => run_invocation(args)?,
        "-h" | "--help" => println!("{HELP_MESSAGE}"),
        _others => bail!("{_others} is not a valid flag. Must be either -i, asm, or run!"),
    }
    println!("INVOCATION SUCCESSFUL");
    Ok(())
}
