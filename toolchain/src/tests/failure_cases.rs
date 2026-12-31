use std::ops::{Shl, Shr};

use arbitrary_int::prelude::*;
use arbitrary_int::{i40, u5, u40};
use basm::{assemble, tokenize_instruction};
use bvm::bvm_def::BvmState;
use isa::{Reg, TokenStruct, Word, instruction};
use test_case::test_case;
//Everything in this file was a test failure. We add it as an explicit test case to debug.
//Note should really use a common function instead of copy pasting but oh well
#[test_case("HALT" => true)]
#[test_case("LI R0 0:UMOD" => true)]
#[test_case("LI R0 -1:SMOD" => true)]
#[test_case("LI R0 8388608:UINT" => true)]
fn test_tokenize_is_ok(input: &str) -> bool
{
    let res = tokenize_instruction(input);
    match res
    {
        Ok(_) => true,
        Err(e) =>
        {
            println!("{:?}", e);
            false
        }
    }
}
#[test_case("LI R0 -4194305:SMOD", u40::masked_new(i40::masked_new(-4194305).value() as u64))]
#[test_case("LI R0 4194304:SINT", u40::masked_new(i40::masked_new(4194304).value() as u64))]
fn test_spilts_with_li(instruction: &str, imm_val: u40)
{
    let result = assemble(instruction);
    assert!(result.is_ok(), "Valid input {} was an error!", instruction);
    let result = result.unwrap();
    println!("{:?}", result.to_vec().iter().map(|i| i.disassemble().unwrap()).collect::<Vec<TokenStruct>>());
    let code = result.to_vec();
    let mut vm = BvmState::default();
    assert!(vm.insert_code(code).is_ok());
    if let Err(e) = vm.execute_code_no_trace()
    {
        eprintln!("{:?}", e);
    }
    let r0_word = vm.read_gpr(Reg(u5::new(0)));
    assert_eq!(imm_val.value() as i64, r0_word.data.value() as i64);
}
#[test_case("-1:SINT")]
fn test_lui(imm: &str)
{
    let initial_instruction = format!("LI R0 0:{}", imm.split(':').next_back().unwrap());
    let initial_assembled = assemble(&initial_instruction).unwrap();

    let instruction = format!("LUI R0 {}", imm);
    let result = assemble(&instruction);
    assert!(result.is_ok(), "Valid input {} was an error!", instruction);
    let mut code = result.unwrap().to_vec();
    code.insert(0, *initial_assembled.to_vec().first().unwrap());

    let mut vm = BvmState::default();
    assert!(vm.insert_code(code).is_ok());
    assert!(vm.execute_code_no_trace().is_ok());
    let r0_word = vm.read_gpr(Reg(u5::new(0)));
    let imm_val: u40 = u40::masked_new(imm.split(":").next().unwrap().parse::<i64>().unwrap() as u64).shl(23);
    assert!((imm_val) == r0_word.data);
    println!("Imm:{imm_val} Reg:{}", r0_word.data);
}
