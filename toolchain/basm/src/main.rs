use std::path::PathBuf;
use std::process::exit;

use anyhow::Context;
use clap::Parser;

use basm::assemble_all;
use basm::clean_input;

use anyhow::{Result, bail};

#[derive(Parser, Debug)]
struct Args
{
    #[arg(required = true)]
    input: PathBuf,
    #[arg(short)]
    output: PathBuf,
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
