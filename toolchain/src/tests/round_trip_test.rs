use std::fmt::format;

use anyhow::Context;
use anyhow::Ok;
use anyhow::Result;
use anyhow::ensure;
use basm::{assemble_tokens, tokenize_instruction};
use isa::ArgCount;
use isa::ArgCount::Four;
use isa::ArgCount::One;
use isa::ArgCount::Three;
use isa::ArgCount::Two;
use isa::ArgCount::Zero;
use isa::InstructionGroup::JTYPE;
use isa::InstructionGroup::QTYPE;
use isa::InstructionGroup::RTYPE;
use isa::InstructionGroup::STYPE;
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

fn gpr_list(size: usize) -> impl Strategy<Value = Vec<String>>
{
    proptest::collection::vec(gpr(), size)
}
/// Generate random instructions label given its group and argument count
fn random_label(group: InstructionGroup, arg: ArgCount) -> impl Strategy<Value = String>
{
    let r_types: Vec<String> = InstructionLabel::iter().filter(|s| s.group() == group).filter(|s| s.get_arg_count() == arg).map(|s| s.to_string()).collect();
    select(r_types)
}

//Tests R-types, S-types, Q-types, QR-types, JTYPE
proptest! {
    #![proptest_config(ProptestConfig::with_cases(100_000))]

    #[test]
    fn test_round_trip_stype(label in random_label(STYPE, Zero))
    {
        let instruction = label;
        let result = round_trip_no_immediates(&instruction);
        prop_assert!(result.is_ok(), "Error on construction!");
        let (before, after) = result.unwrap();
        prop_assert_eq!(before, after, "Not equal!");
    }

    #[test]
    fn test_round_trip_qtype(label in random_label(QTYPE, One), regs in gpr_list(1))
    {
        let instruction = format!("{label} {}", regs.join(" "));
        let result = round_trip_no_immediates(&instruction);
        prop_assert!(result.is_ok(), "Error on construction!");
        let (before, after) = result.unwrap();
        prop_assert_eq!(before, after, "Not equal!");
    }

    #[test]
    fn test_round_trip_qrtype(label in random_label(QTYPE, One), regs in gpr_list(1))
    {
        let instruction = format!("{label} {}", regs.join(" "));
        let result = round_trip_no_immediates(&instruction);
        prop_assert!(result.is_ok(), "Error on construction!");
        let (before, after) = result.unwrap();
        prop_assert_eq!(before, after, "Not equal!");
    }

    #[test]
    fn test_round_trip_jtype(label in random_label(JTYPE, One), regs in gpr_list(1))
    {
        let instruction = format!("{label} {}", regs.join(" "));
        let result = round_trip_no_immediates(&instruction);
        prop_assert!(result.is_ok(), "Error on construction!");
        let (before, after) = result.unwrap();
        prop_assert_eq!(before, after, "Not equal!");
    }


    #[test]
    fn test_round_trip_rtype2(label in random_label(RTYPE, Two), regs in gpr_list(2))
    {
        let r_instruction = format!("{label} {}", regs.join(" "));
        let result = round_trip_no_immediates(&r_instruction);
        prop_assert!(result.is_ok());
        let (before, after) = result.unwrap();
        prop_assert_eq!(before, after);
    }
    #[test]
    fn test_round_trip_rtype3(label in random_label(RTYPE, Three), regs in gpr_list(3))
    {
        let r_instruction = format!("{label} {}", regs.join(" "));
        let result = round_trip_no_immediates(&r_instruction);
        prop_assert!(result.is_ok());
        let (before, after) = result.unwrap();
        prop_assert_eq!(before, after);
    }

    #[test]
    fn test_round_trip_rtype4(label in random_label(RTYPE, Four), regs in gpr_list(4))
    {
        let r_instruction = format!("{label} {}", regs.join(" "));
        let result = round_trip_no_immediates(&r_instruction);
        prop_assert!(result.is_ok());
        let (before, after) = result.unwrap();
        prop_assert_eq!(before, after);
    }
}
