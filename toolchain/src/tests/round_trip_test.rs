use std::fmt::format;

use anyhow::Context;
use anyhow::Ok;
use anyhow::Result;
use anyhow::ensure;
use basm::{assemble_tokens, tokenize_instruction};
use isa::ArgCount::Three;
use isa::ArgCount::Two;
use isa::TokenStruct;
use isa::{InstructionGroup, InstructionLabel, IntoEnumIterator};
use proptest::prelude::*;
use proptest::sample::select;

// str -> Tokens_str -> Word -> Tokens_word should be equal
// Returns err if not, ok if so. Assumes the word is not taken an immediate and is pure operand instruction
fn round_trip_no_immediates(input_instr: &str) -> Result<(TokenStruct, TokenStruct)>
{
    let token_str = tokenize_instruction(input_instr).with_context(|| format!("Issue tokenizing input '{input_instr}'",))?;
    let token_words = assemble_tokens(&token_str)
        .with_context(|| format!("Issue assembling from tokens for '{input_instr}'"))?
        .to_vec()
        .first()
        .unwrap()
        .disassemble()
        .with_context(|| format!("Issue disassembling {input_instr}"))?;
    Ok((token_str, token_words))
}

prop_compose! {
    fn gpr()(idx in 0..32u8) -> String
    {
        format!("R{}", idx)
    }
}

fn rtype3() -> impl Strategy<Value = String>
{
    let r_types: Vec<String> =
        InstructionLabel::iter().filter(|s| s.group() == InstructionGroup::RTYPE).filter(|s| s.get_arg_count() == Three).map(|s| s.to_string()).collect();
    select(r_types)
}

proptest! {
    #[test]
    fn test_round_trip_rtype(label in rtype3(), rd in gpr(), rs1 in gpr(), rs2 in gpr())
    {
        let r_instruction = format!("{label} {rd} {rs1} {rs2}");
        let result = round_trip_no_immediates(&r_instruction);
        prop_assert!(result.is_ok());
        let (before, after) = result.unwrap();
        prop_assert_eq!(before, after);
    }
}
