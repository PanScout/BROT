#![deny(clippy::wildcard_enum_match_arm)]
#[cfg(test)]
mod test_cases;

mod string_handling;

use isa::types::Word;
pub use string_handling::*;

mod assemble;
pub use assemble::*;

use anyhow::{Result, ensure};

pub fn assemble_single_instruction(instruction: &str) -> Result<Vec<Word>>
{
    ensure!(!instruction.contains('\n'), "Only single instructions! This has a new line character!");
    let tmp = assemble_tokens(instruction)?;
    Ok(tmp.to_vec())
}
