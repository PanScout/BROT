use std::fmt::format;
use std::ops::Shl;

use anyhow::Context;
use anyhow::Ok;
use anyhow::Result;
use anyhow::ensure;
use arbitrary_int::i18;
use arbitrary_int::i23;
use arbitrary_int::i40;
use arbitrary_int::traits::Integer;
use arbitrary_int::u5;
use arbitrary_int::u18;
use arbitrary_int::u23;
use arbitrary_int::u40;
use basm::assemble;
use basm::{assemble_tokens, tokenize_instruction};
use bvm::bvm_def::BvmState;
use isa::ArgCount;
use isa::ArgCount::Four;
use isa::ArgCount::One;
use isa::ArgCount::Three;
use isa::ArgCount::Two;
use isa::ArgCount::Zero;
use isa::InstructionGroup::JTYPE;
use isa::InstructionGroup::QRTYPE;
use isa::InstructionGroup::QTYPE;
use isa::InstructionGroup::RTYPE;
use isa::InstructionGroup::STYPE;
use isa::Reg;
use isa::SIGNED_FULL_RANGE;
use isa::SIGNED_LONG_RANGE;
use isa::SIGNED_LUI_RANGE;
use isa::SIGNED_SHORT_RANGE;
use isa::TokenStruct;
use isa::UNSIGNED_FULL_RANGE;
use isa::UNSIGNED_LONG_RANGE;
use isa::UNSIGNED_LUI_RANGE;
use isa::UNSIGNED_SHORT_RANGE;
use isa::utils::float_to_fixed;
use isa::{InstructionGroup, InstructionLabel, IntoEnumIterator};
use proptest::prelude::*;
use proptest::sample::select;

// str -> Tokens_str -> Word -> Tokens_word should be equal
// Returns err if not, ok if so. Assumes the word is not taken an immediate and is pure operand instruction
fn round_trip(input_instr: &str) -> Result<(TokenStruct, TokenStruct)>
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
    #![proptest_config(ProptestConfig::with_cases(16_384))]

    #[test]
    fn test_round_trip_stype(label in random_label(STYPE, Zero))
    {
        let instruction = label;
        let result = round_trip(&instruction);
        prop_assert!(result.is_ok(), "Error on construction!");
        let (before, after) = result.unwrap();
        prop_assert_eq!(before, after, "Not equal!");
    }

    #[test]
    fn test_round_trip_qtype(label in random_label(QTYPE, One), regs in gpr_list(1))
    {
        let instruction = format!("{label} {}", regs.join(" "));
        let result = round_trip(&instruction);
        prop_assert!(result.is_ok(), "Error on construction!");
        let (before, after) = result.unwrap();
        prop_assert_eq!(before, after, "Not equal!");
    }

    #[test]
    fn test_round_trip_qrtype(label in random_label(QRTYPE, One), regs in gpr_list(1))
    {
        let instruction = format!("{label} {}", regs.join(" "));
        let result = round_trip(&instruction);
        prop_assert!(result.is_ok(), "Error on construction!");
        let (before, after) = result.unwrap();
        prop_assert_eq!(before, after, "Not equal!");
    }

    #[test]
    fn test_round_trip_jtype(label in random_label(JTYPE, One), regs in gpr_list(1))
    {
        let instruction = format!("{label} {}", regs.join(" "));
        let result = round_trip(&instruction);
        prop_assert!(result.is_ok(), "Error on construction!");
        let (before, after) = result.unwrap();
        prop_assert_eq!(before, after, "Not equal!");
    }


    #[test]
    fn test_round_trip_rtype2(label in random_label(RTYPE, Two), regs in gpr_list(2))
    {
        let r_instruction = format!("{label} {}", regs.join(" "));
        let result = round_trip(&r_instruction);
        prop_assert!(result.is_ok());
        let (before, after) = result.unwrap();
        prop_assert_eq!(before, after);
    }
    #[test]
    fn test_round_trip_rtype3(label in random_label(RTYPE, Three), regs in gpr_list(3))
    {
        let r_instruction = format!("{label} {}", regs.join(" "));
        let result = round_trip(&r_instruction);
        prop_assert!(result.is_ok());
        let (before, after) = result.unwrap();
        prop_assert_eq!(before, after);
    }

    #[test]
    fn test_round_trip_rtype4(label in random_label(RTYPE, Four), regs in gpr_list(4))
    {
        let r_instruction = format!("{label} {}", regs.join(" "));
        let result = round_trip(&r_instruction);
        prop_assert!(result.is_ok());
        let (before, after) = result.unwrap();
        prop_assert_eq!(before, after);
    }
}

//Immediates

prop_compose! {
    fn lui_uint_short()(val in UNSIGNED_LUI_RANGE) -> String
    {
        format!("{val}:UINT")
    }
}
prop_compose! {
    fn lui_sint_short()(val in SIGNED_LUI_RANGE) -> String
    {
        format!("{val}:SINT")
    }
}

prop_compose! {
    fn lui_umod_short()(val in UNSIGNED_LUI_RANGE) -> String
    {
        format!("{val}:UMOD")
    }
}
prop_compose! {
    fn lui_smod_short()(val in SIGNED_LUI_RANGE) -> String
    {
        format!("{val}:SMOD")
    }
}
fn random_lui_immediate() -> impl Strategy<Value = String>
{
    prop_oneof![lui_sint_short(), lui_smod_short(), lui_uint_short(), lui_umod_short()]
}

prop_compose! {
    fn uint_full()(val in UNSIGNED_FULL_RANGE.prop_filter("Ignore results which are not full",|v| !UNSIGNED_LONG_RANGE.contains(v))) -> String
    {
        format!("{val}:UINT")
    }
}
prop_compose! {
    fn uint_long()(val in UNSIGNED_LONG_RANGE.prop_filter("Ignore results which are short",|v| !UNSIGNED_SHORT_RANGE.contains(v))) -> String
    {
        format!("{val}:UINT")
    }
}

prop_compose! {
    fn uint_short()(val in UNSIGNED_SHORT_RANGE) -> String
    {
        format!("{val}:UINT")
    }
}

prop_compose! {
    fn umod_full()(val in UNSIGNED_FULL_RANGE.prop_filter("Ignore results which are not full",|v| !UNSIGNED_LONG_RANGE.contains(v))) -> String
    {
        format!("{val}:UMOD")
    }
}
prop_compose! {
    fn umod_long()(val in UNSIGNED_LONG_RANGE.prop_filter("Ignore results which are short",|v| !UNSIGNED_SHORT_RANGE.contains(v))) -> String
    {
        format!("{val}:UMOD")
    }
}

prop_compose! {
    fn umod_short()(val in UNSIGNED_SHORT_RANGE) -> String
    {
        format!("{val}:UMOD")
    }
}

prop_compose! {
    fn sint_full()(val in SIGNED_FULL_RANGE.prop_filter("Ignore results which are not full",|v| !SIGNED_LONG_RANGE.contains(v))) -> String
    {
        format!("{val}:SINT")
    }
}
prop_compose! {
    fn sint_long()(val in SIGNED_LONG_RANGE.prop_filter("Ignore results which are short",|v| !SIGNED_SHORT_RANGE.contains(v))) -> String
    {
        format!("{val}:SINT")
    }
}

prop_compose! {
    fn sint_short()(val in SIGNED_SHORT_RANGE) -> String
    {
        format!("{val}:SINT")
    }
}
prop_compose! {
    fn smod_full()(val in (SIGNED_FULL_RANGE).prop_filter("Ignore results which are not full",|v| !SIGNED_LONG_RANGE.contains(v))) -> String
    {
        format!("{val}:SMOD")
    }
}
prop_compose! {
    fn smod_long()(val in SIGNED_LONG_RANGE.prop_filter("Ignore results which are short",|v| !SIGNED_SHORT_RANGE.contains(v))) -> String
    {
        format!("{val}:SMOD")
    }
}

prop_compose! {
    fn smod_short()(val in SIGNED_SHORT_RANGE) -> String
    {
        format!("{val}:SMOD")
    }
}

fn random_short_integral() -> impl Strategy<Value = String>
{
    prop_oneof![umod_short(), smod_short(), uint_short(), sint_short()]
}

fn random_long_integral() -> impl Strategy<Value = String>
{
    prop_oneof![umod_long(), smod_long(), uint_long(), sint_long()]
}

fn random_full_integral() -> impl Strategy<Value = String>
{
    prop_oneof![umod_full(), smod_full(), uint_full(), sint_full()]
}

fn random_any_integral() -> impl Strategy<Value = String>
{
    prop_oneof![
        umod_full(),
        umod_long(),
        umod_short(),
        sint_full(),
        sint_long(),
        sint_short(),
        uint_full(),
        uint_long(),
        uint_short(),
        sint_full(),
        sint_long(),
        sint_short()
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(100_000))]
    #[test]
    fn test_li_with_longs(gpr in gpr(), imm in random_long_integral())
    {
        let instruction = format!("LI {} {}", gpr, imm);
        let result = round_trip(&instruction);
        prop_assert!(result.is_ok(), "Valid input {} was an error!", instruction);
        let (before, after) = result.unwrap();
        prop_assert_eq!(before, after, "Before and after don't match!");
    }

    #[test]
    fn test_li_with_shorts(gpr in gpr(), imm in random_short_integral())
    {
        let instruction = format!("LI {} {}", gpr, imm);
        let result = round_trip(&instruction);
        prop_assert!(result.is_ok(), "Valid input {} was an error!", instruction);
        let (before, after) = result.unwrap();
        prop_assert_eq!(before, after, "Before and after don't match!");
    }

    #[test]
    fn test_spilts_with_li(imm in random_any_integral())
    {
        let instruction = format!("LI R0 {}", imm);
        let result = assemble(&instruction);
        prop_assert!(result.is_ok(), "Valid input {} was an error!", instruction);
        let code = result.unwrap().to_vec();

        let mut vm = BvmState::default();
        prop_assert!(vm.insert_code(code).is_ok());
        prop_assert!(vm.execute_code_no_trace().is_ok());
        let r0_word = vm.read_gpr(Reg(u5::new(0)));
        let imm_val: u40 = u40::masked_new(imm.split(":").next().unwrap().parse::<i64>().unwrap() as u64);
        prop_assert!(imm_val == r0_word.data);
    }

    #[test]
    fn test_spilts_with_lui(imm in random_lui_immediate())
    {
        let initial_instruction = format!("LI R0 0:{}", imm.split(':').next_back().unwrap());
        let initial_assembled = assemble(&initial_instruction).unwrap();

        let instruction = format!("LUI R0 {}", imm);
        let result = assemble(&instruction);
        prop_assert!(result.is_ok(), "Valid input {} was an error!", instruction);
        let mut code = result.unwrap().to_vec();
        code.insert(0, *initial_assembled.to_vec().first().unwrap());

        let mut vm = BvmState::default();
        prop_assert!(vm.insert_code(code).is_ok());
        prop_assert!(vm.execute_code_no_trace().is_ok());
        let r0_word = vm.read_gpr(Reg(u5::new(0)));
        let imm_val: u40 = u40::masked_new(imm.split(":").next().unwrap().parse::<i64>().unwrap() as u64).shl(23);
        prop_assert!(imm_val == r0_word.data);
        println!("Imm:{imm_val} Reg:{}",r0_word.data);
    }

}
