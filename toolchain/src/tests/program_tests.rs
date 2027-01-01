use arbitrary_int::u40;
use basm::{assemble, assemble_passes, clean_input, tokenize_instruction};
use bvm::bvm_def::BvmState;
use isa::{Reg, TypeLabel, Word};
use test_case::test_case;

const FIB_PROGRAM_NO_LOOP: &str = r"
LI R0 0:UINT
LI R1 1:UINT
ADD R2 R1 R0
ADD R3 R2 R1
ADD R4 R3 R2
ADD R5 R4 R3
ADD R6 R5 R4
ADD R7 R6 R5
ADD R8 R7 R6
ADD R9 R8 R7
ADD R10 R9 R8
ADD R11 R10 R9
ADD R12 R11 R10
MV R31 R12
HALT";

const FIB_PROGRAM_BRANCHES: &str = r"
LI R0 0:UINT
LI R1 1:UINT
LI R2 15:UINT //number of terms
LI R3 0:UINT //counter
loop:
ADD R5 R0, R1
MV R0 R1
MV R1 R5
ADDI R3, R3, 1:UINT
SEQ R4, R3, R2
BF R4 loop
MV R31 R0
HALT";

const LARGE_IMM: &str = r"
LI R0 0:UINT
ADDI R1 R0 1099511627775:UINT
MV R31 R1
HALT";

fn extract_r31(vm: &BvmState) -> (TypeLabel, i64)
{
    let (tag, data) = vm.read_gpr(Reg::new(31)).destructure();
    let data = if tag.is_signed() { ((data.value() << 24) as i64) >> 24 } else { data.value() as i64 };
    (tag, data)
}

fn convert_str_to_code(program: &str) -> Vec<Word>
{
    let ret = clean_input(program).unwrap();
    let ret: Vec<Word> = assemble_passes(&ret, false).unwrap().iter().map(|wc| wc.word).collect();
    ret
}

#[test_case(FIB_PROGRAM_NO_LOOP => 144)]
#[test_case(FIB_PROGRAM_BRANCHES => 610)]
#[test_case(LARGE_IMM => 1099511627775)]
fn execute_test_program(program: &str) -> i64
{
    let program = convert_str_to_code(program);
    let mut vm = BvmState::default();
    vm.insert_code(program).unwrap();
    assert!(vm.execute_code_no_trace().is_ok());
    extract_r31(&vm).1
}
