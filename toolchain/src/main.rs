use anyhow::{Context, Result, anyhow, bail, ensure};
use basm::{clean_input, read_input};
use isa::{
    constants::MEM_SIZE,
    types::{
        EncodingType::{self, HexC},
        Word,
    },
};
use std::{env, range::Range};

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

fn read_bvm_hex_to_strings(input: &str) -> Result<Vec<Word>>
{
    const HEX_LENGTH: usize = 12;
    let file_as_string =
        std::fs::read_to_string(input).with_context(|| format!("Could not open input file: {input}!"))?;

    let mut string_bin: Vec<&str> = file_as_string.lines().collect();
    let mut word_vec: Vec<Word> = Vec::with_capacity(string_bin.len());

    for line_string in string_bin.iter_mut()
    {
        ensure!(*line_string != r"//", "Comment comes before instructions. Did you edit the binary file?");
        ensure!(!line_string.starts_with(r"//"), "Comment comes before instructions. Did you edit the binary file?");
        ensure!(!line_string.starts_with(r"\\"), "No backwards Slashes!");
        *line_string = line_string.split(r"//").next().unwrap().trim();
        ensure!(
            line_string.len() == HEX_LENGTH,
            "Final hex string is of improper length. String was:\n'{line_string}'"
        );
    }

    for line in string_bin
    {
        word_vec.push(Word::try_from(line)?);
    }
    Ok(word_vec)
}

fn run_bvm(word_vector: Vec<Word>, pc_range: Range<usize>, trace_file_name: &Option<String>) -> Result<()>
{
    let mut vm: bvm::BvmState = bvm::BvmState::default();
    bvm::execute_code(&mut vm, word_vector, pc_range, trace_file_name)?;
    println!("PROGRAM FINISHED!");
    Ok(())
}
//Run a basm file straight to tracing.
fn compile_and_go(args: Vec<String>) -> Result<()>
{
    const PUT_COMMENTS: bool = false;
    const IS_COMPILE_AND_GO: bool = true;

    let arg_struct = bvm_args_parse(args, IS_COMPILE_AND_GO)?;
    let source_string = read_input(&arg_struct.input_file)?;
    let source_vector = clean_input(&source_string)?;
    let instruction_vector: Vec<Word> = basm::assemble_all(&source_vector, PUT_COMMENTS)
        .with_context(|| "ASSEMBLY FAILED")?
        .iter()
        .map(|wc| wc.word)
        .collect();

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
            "-c" => arg_struct.output_encoding = EncodingType::HexC,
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

    let source_string = read_input(&arg_struct.input_file)?;
    let source_vec = clean_input(&source_string)?;

    let word_comment_vec = basm::assemble_all(&source_vec, put_comments).with_context(|| "ASSEMBLY FAILED")?;
    let output_string: String =
        word_comment_vec.iter().map(|wc| wc.to_hex(arg_struct.output_encoding)).collect::<Vec<String>>().join("\n");

    std::fs::write(&arg_struct.output_file, output_string)
        .with_context(|| format!("Write to output file '{}' failed", arg_struct.output_file))?;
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
    ensure!(argc >= 1, "Invalid number of args, got '{}' expected at least 1.\nPlease refer to -h", argc);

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
