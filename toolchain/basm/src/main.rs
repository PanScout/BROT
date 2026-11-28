use std::path::PathBuf;
use std::process::ExitCode;
use std::process::exit;

use anyhow::Context;
use clap::Parser;

use basm::assemble_all;
use basm::clean_input;

use anyhow::{Result, bail};
fn write_binary(instructions: &[String], output_file: &PathBuf) -> Result<()>
{
    std::fs::write(output_file, instructions.join("\n"))?;
    Ok(())
}

#[derive(Parser, Debug)]
struct Args
{
    #[arg(required = true)]
    input: PathBuf,
    #[arg(short)]
    output: PathBuf,
}

fn run(input: &PathBuf, output: &PathBuf) -> Result<()>
{
    let file_as_string = std::fs::read_to_string(input).context("Couldn't open input file")?;
    let instruction_vector = clean_input(&file_as_string)?;
    let ret_vector: Vec<String> = match assemble_all(&instruction_vector)
    {
        Ok(r) => r,
        Err(e) =>
        {
            for (error, line) in e
            {
                eprintln!("Error one line {line:^5}: {error}")
            }

            bail!("Could not assemble!");
        }
    };
    write_binary(&ret_vector, output)?;
    Ok(())
}
fn main()
{
    //Gonaherra argument parsing
    let args = Args::parse();
    //Clean Input file and store inot a vector of lines and original line numbers
    match run(&args.input, &args.output)
    {
        Ok(_) => exit(0),
        Err(e) =>
        {
            eprintln!("ERROR: {e}");
            exit(-1)
        }
    };
}
