use arbitrary_int::prelude::*;
use arbitrary_int::{i40, u5, u40};
use basm::{assemble, tokenize_instruction};
use bvm::bvm_def::BvmState;
use isa::{Reg, TokenStruct, Word, instruction};
use test_case::test_case;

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
