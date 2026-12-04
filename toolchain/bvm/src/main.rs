#![deny(clippy::wildcard_enum_match_arm)]
use clap::Parser;
use std::path::PathBuf;

use bvm::*;

use anyhow::{Result, ensure};

#[derive(Parser, Debug)]
struct Args
{
    #[arg(required = true, short)]
    input: PathBuf,
    //#[arg(short)]
    //output: PathBuf,
}

fn main()
{
    let args = Args::parse();

    let Ok(string_vec) = path_into_vector(&args.input.to_str().expect("No file provided!").to_string())
    else
    {
        panic!("Could not file into vector!");
    };
}
