#[cfg(test)]
mod test_cases;

mod string_handling;

use isa::types::{EncodingType, Word, WordAndComment};
pub use string_handling::*;

mod assemble;
pub use assemble::*;

use anyhow::{Context, Result, bail};

pub fn assemble_single_instruction(instruction: &str) -> Result<Vec<Word>>
{
    let tmp = assemble(instruction)?;
    Ok(tmp.to_vec())
}
