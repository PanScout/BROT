use isa::constants::{SIGNED_LONG_RANGE, SIGNED_SHORT_RANGE, UNSIGNED_LONG_RANGE, UNSIGNED_SHORT_RANGE};
use isa::types::Word;
use test_case::test_case;

use crate::string_handling::*;
use arbitrary_int::u5;
use arbitrary_int::{i18, traits::Integer, u18, u23, u40};
use isa::types::token_def::*;
use isa::types::*;

use crate::*;

fn neg_to_u18(x: i32) -> u18
{
    let tmp = i18::new(x);
    tmp.to_unsigned()
}
fn neg_to_u23(x: i32) -> u23
{
    let tmp = arbitrary_int::i23::new(x);
    tmp.to_unsigned()
}

fn neg_to_u40(x: i64) -> u40
{
    let tmp = arbitrary_int::i40::new(x);
    tmp.to_unsigned()
}
#[allow(dead_code)]
fn float_to_uint_form(x: f64, frac: i32) -> u40
{
    let ret = u40::new((f64::abs(x) * 2.0_f64.powi(frac)).round() as u64);
    if x < 0.0
    {
        return u40::masked_new(!ret.value() + 1);
    }
    ret
}
#[allow(dead_code)]
fn upacked_to_int(x: String) -> u40
{
    let y: Vec<u8> = x.split(" ").map(|s| s.parse::<u8>().unwrap()).collect();
    let mut or_sum: u64 = 0;
    let iter = 0..=4;
    for i in iter
    {
        or_sum |= (y[i] as u64) << (32u64 - 8u64 * (i as u64));
    }
    u40::new(or_sum)
}
#[allow(dead_code)]
fn spacked_to_int(x: String) -> u40
{
    let y: Vec<i8> = x.split(" ").map(|s| s.parse::<i8>().unwrap()).collect();
    let mut or_sum: u64 = 0;
    for i in 0..=4
    {
        or_sum |= (y[i] as u8 as u64) << (32u8 - 8u8 * (i as u8)) as u64;
    }
    u40::masked_new(or_sum)
}

// ---- unsigned integers ----
use isa::types::token_def::ImmVal::Full;
use isa::types::token_def::ImmVal::Long;
use isa::types::token_def::ImmVal::Short;

#[test_case("0", ImmTypeLabel::UINT => Short(u18::new(0)) ; "uint zero")]
#[test_case("40", ImmTypeLabel::UINT => ImmVal::Short(u18::new(40)) ; "uint 40")]
#[test_case("262143", ImmTypeLabel::UINT => ImmVal::Short(u18::new(UNSIGNED_SHORT_RANGE.max().unwrap() as u32)) ; "uint ImmVal::Short max")]
#[test_case("262144", ImmTypeLabel::UINT => ImmVal::Long(u23::new(262144)) ; "uint promotes to ImmVal::Long")]
// assumes LI zero-extends for unsigned types
#[test_case("8388607", ImmTypeLabel::UINT => Long(u23::new(8_388_607)) ; "uint ImmVal::Long max")]
#[test_case("8388608", ImmTypeLabel::UINT => ImmVal::Full(u40::new(8_388_608)) ; "uint promotes to ImmVal::Full")]
#[test_case("1099511627775", ImmTypeLabel::UINT => ImmVal::Full(u40::new((1 << 40) - 1)) ; "uint ImmVal::Full max")]
#[test_case("40", ImmTypeLabel::UMOD => ImmVal::Short(u18::new(40)) ; "umod 40")]
// ---- signed integers ----
#[test_case("-40", ImmTypeLabel::SINT => ImmVal::Short(neg_to_u18(-40)) ; "sint neg 40")]
#[test_case("-131072", ImmTypeLabel::SINT => ImmVal::Short(neg_to_u18(SIGNED_SHORT_RANGE.min().unwrap() as i32)) ; "sint ImmVal::Short min")]
#[test_case("131072", ImmTypeLabel::SINT => ImmVal::Long(neg_to_u23(131072)) ; "sint promotes to ImmVal::Long")]
#[test_case("-40", ImmTypeLabel::SMOD => ImmVal::Short(neg_to_u18(-40)) ; "smod neg 40")]
#[test_case("131071", ImmTypeLabel::SMOD => ImmVal::Short(neg_to_u18(SIGNED_SHORT_RANGE.max().unwrap() as i32)) ; "smod ImmVal::Short max")]
#[test_case("131072", ImmTypeLabel::SMOD => ImmVal::Long(neg_to_u23(131072)) ; "smod promotes to ImmVal::Long")]
#[test_case("-131073", ImmTypeLabel::SMOD => ImmVal::Long(neg_to_u23(-131073)) ; "smod neg promotes to ImmVal::Long")]
#[test_case("4194303", ImmTypeLabel::SMOD => ImmVal::Long(neg_to_u23(SIGNED_LONG_RANGE.max().unwrap() as i32)) ; "smod ImmVal::Long max")]
#[test_case("-4194304",ImmTypeLabel::SMOD => ImmVal::Long(neg_to_u23(SIGNED_LONG_RANGE.min().unwrap() as i32)) ; "smod ImmVal::Long min")]
#[test_case("4194304", ImmTypeLabel::SMOD => Full(u40::new(4194304)) ; "smod promotes to ImmVal::Full")]
#[test_case("-4194305", ImmTypeLabel::SMOD => ImmVal::Full(neg_to_u40(-4194305)) ; "smod neg promotes to ImmVal::Full")]
#[test_case("1073741824", ImmTypeLabel::SMOD => ImmVal::Full(u40::new(1073741824)) ; "smod ImmVal::Full")]
#[test_case("549755813887", ImmTypeLabel::SMOD => ImmVal::Full(u40::new((1 << 39) - 1)) ; "smod ImmVal::Full max")]
#[test_case("-549755813888", ImmTypeLabel::SMOD => ImmVal::Full(neg_to_u40(-(1 << 39))) ; "smod ImmVal::Full min")]
// ---- fixed point (assumes Q formats are signed) ----
#[test_case("54.632", ImmTypeLabel::Q15_24 => ImmVal::Full(u40::new(916572865)) ; "q15_24 pos")]
#[test_case("54.632", ImmTypeLabel::Q19_20 => ImmVal::Full(u40::new(57285804)) ; "q19_20 pos")]
#[test_case("-54.632", ImmTypeLabel::Q15_24 => ImmVal::Full(u40::new((1 << 40) - 916572865)) ; "q15_24 neg")]
#[test_case("54.6326231", ImmTypeLabel::Q7_32 => ImmVal::Full(u40::new(234645329509)) ; "q7_32 pos")]
#[test_case("-54.632", ImmTypeLabel::Q7_32 => ImmVal::Full(u40::new((1 << 40) - 234642653315)) ; "q7_32 neg")]
#[test_case("54.6326231", ImmTypeLabel::Q23_16 => ImmVal::Long(u23::new(3580404)) ; "q23_16 fits ImmVal::Long")]
#[test_case("-54.6326231", ImmTypeLabel::Q23_16 => ImmVal::Long(neg_to_u23(-3580404)) ; "q23_16 neg fits ImmVal::Long")]
#[test_case("54.6326231", ImmTypeLabel::Q31_8 => ImmVal::Short(u18::new(13986)) ; "q31_8 fits ImmVal::Short")]
#[test_case("-54.6326231", ImmTypeLabel::Q31_8 => ImmVal::Short(neg_to_u18(-13986)) ; "q31_8 neg fits ImmVal::Short")]
#[test_case("600.0", ImmTypeLabel::Q31_8 => ImmVal::Long(u23::new(153600)) ; "q31_8 past signed ImmVal::Short")]
// ---- packed / bool ----
#[test_case("[5,4,3, 2, 1]", ImmTypeLabel::UPACKED => ImmVal::Full(u40::new(0x05_04_03_02_01)) ; "upacked")]
#[test_case("[-5,-4,-3,-2,-1]", ImmTypeLabel::SPACKED => ImmVal::Full(u40::new(0xFB_FC_FD_FE_FF)) ; "spacked")]
#[test_case("TRUE", ImmTypeLabel::BOOL => ImmVal::Short(u18::new(1)) ; "bool true")]
#[test_case("FALSE", ImmTypeLabel::BOOL => ImmVal::Short(u18::new(0)) ; "bool false")]
fn process_imm_accepts(input: &str, label: isa::types::ImmTypeLabel) -> ImmVal
{
    let imm = process_imm(InstructionLabel::ADD, &format!("{input}:{}", <&str>::from(label))).unwrap();
    assert_eq!(imm.datatype, label);
    imm.imm_val
}

// ---- must be rejected ----
#[test_case("", ImmTypeLabel::UINT ; "empty")]
#[test_case("abc", ImmTypeLabel::UINT ; "not a number")]
#[test_case("54.6.3", ImmTypeLabel::Q15_24 ; "malformed float")]
#[test_case("MAYBE", ImmTypeLabel::BOOL ; "bad bool")]
#[test_case("1099511627776", ImmTypeLabel::UINT ; "uint exceeds 40 bits")]
// ---- must be rejected: assumptions, verify ----
#[test_case("-40", ImmTypeLabel::UINT ; "uint rejects negative")]
#[test_case("549755813888", ImmTypeLabel::SMOD ; "smod exceeds 40 bit signed")]
#[test_case("200.0",ImmTypeLabel:: Q7_32 ; "q7_32 out of range")]
#[test_case("5 4 3 2 256", ImmTypeLabel::UPACKED ; "upacked lane overflow")]
#[test_case("5 4 3 2", ImmTypeLabel::UPACKED ; "upacked too few lanes")]
fn process_imm_rejects(input: &str, label: ImmTypeLabel)
{
    let r = process_imm(InstructionLabel::ADD, &format!("{input}:{}", <&str>::from(label)));
    assert!(r.is_err(), "expected Err, got {r:?}");
}

#[test_case("ADD R1, R2, R3"; "accepts R-type")]
#[test_case("ADDI R1, R2, 45:UINT"; "accepts I-type")]
#[test_case("ADDI R31, R0, TRUE:BOOL"; "reg bounds")]
fn tokenize_instruction_accepts(instruction: &str)
{
    assert!(tokenize_instruction(instruction).is_ok());
}

#[test_case("ADD R40, R2, R3"; "Reg out of range")]
#[test_case("ADD R-40, R2, R3"; "Reg negative")]
#[test_case("ADDI R4, R2, R3"; "Immedaite with R")]
#[test_case("R4, R2, R3"; "No instruction")]
#[test_case("ADD R4, R2"; "Missing register")]
#[test_case("ADDI R4, R2"; "Missing immediate")]
#[test_case("ADDI R4, R2, -52:UINT"; "Wrong immediate")]
#[test_case("ADDI R4, R2, 11111111111111111111111111111111111111111111111111111:UINT"; "too big immediate")]
#[test_case("ADDI R4, R2, 0:BOOL"; "bool")]
#[test_case("NOT R4, R2, R3"; "not with 3 args")]
fn tokenize_instruction_fails(instruction: &str)
{
    assert!(tokenize_instruction(instruction).is_err());
}

fn r_four_helper(lab: InstructionLabel, rd: u8, rs1: u8, rs2: u8, rs3: u8) -> TokenStruct
{
    TokenStruct {
        label: lab,
        group: InstructionGroup::RTYPE,
        operands: Operands::RType4 { rd: u5::new(rd), rs1: u5::new(rs1), rs2: u5::new(rs2), rs3: u5::new(rs3) },
    }
}

fn r_helper(lab: InstructionLabel, rd: u8, rs1: u8, rs2: u8) -> TokenStruct
{
    TokenStruct {
        label: lab,
        group: InstructionGroup::RTYPE,
        operands: Operands::RType3 { rd: u5::new(rd), rs1: u5::new(rs1), rs2: u5::new(rs2) },
    }
}

fn r_two_helper(lab: InstructionLabel, rd: u8, rs1: u8) -> TokenStruct
{
    TokenStruct {
        label: lab,
        group: InstructionGroup::RTYPE,
        operands: Operands::RType2 { rd: u5::new(rd), rs1: u5::new(rs1) },
    }
}

/// Builds an expected instruction word from its 40-bit data field
fn instr_word(data: u64) -> Word
{
    Word::from_bin((u64::from(TypeLabel::INSTRUCTION) << 40) | data).unwrap()
}

#[test_case(&r_helper(InstructionLabel::ADD, 3, 4, 5) => instr_word(0b00000000_00011_00100_00101_00000000000000000) ; "basic ADD test")]
#[test_case(&r_helper(InstructionLabel::XOR, 3, 4, 5) => instr_word(0b00000010_00011_00100_00101_00000000000000000) ; "basic XOR test")]
#[test_case(&r_helper(InstructionLabel::EXTB, 3, 4, 5) => instr_word(0b00010001_00011_00100_00101_00000000000000000) ; "basic EXTB test")]
#[test_case(&r_two_helper(InstructionLabel::NOT, 3, 4) => instr_word(0b00000101_00011_00100_00000_00000000000000000) ; "basic NOT test")]
#[test_case(&r_two_helper(InstructionLabel::MV, 3, 4) => instr_word(0b00001110_00011_00100_00000_00000000000000000) ; "basic MV test")]
#[test_case(&r_four_helper(InstructionLabel::INSRTB, 3, 4, 5, 6) => instr_word(0b00010010_00011_00100_00101_00110_000000000000) ; "basic INSRTB test")]
fn test_r_type(instr: &TokenStruct) -> Word
{
    match instr
    {
        InstructionsExpanded::Single(word) => word,
        _ => panic!("R-type should assemble to a single word"),
    }
}

// ============================================================
// Encoding helpers for expected values
// ============================================================

/// opcode | rd | rs1 | rs2 in their fixed positions
fn fields(op: InstructionLabel, rd: u64, rs1: u64, rs2: u64) -> u64
{
    (u64::from(op) << 32) | (rd << 27) | (rs1 << 22) | (rs2 << 17)
}

#[allow(dead_code)]
/// ImmVal::Short immediate field: value in bits 0–17, type tag in 18–21
fn short_imm(val: u64, tag: ImmTypeLabel) -> u64
{
    val | (u64::from(tag) << 18)
}

/// ImmVal::Long immediate field: value in bits 0–22, type tag in 23–26
fn long_imm(val: u64, tag: isa::types::ImmTypeLabel) -> u64
{
    val | (u64::from(tag) << 23)
}

fn i3_helper(lab: isa::types::InstructionLabel, rd: u8, rs1: u8, imm_val: ImmVal, datatype: ImmTypeLabel)
-> TokenStruct
{
    TokenStruct {
        label: lab,
        group: isa::types::InstructionGroup::ITYPE,
        operands: Operands::IType3 { rd: u5::new(rd), rs1: u5::new(rs1), imm: Imm { imm_val, datatype } },
    }
}

fn i2_helper(lab: isa::types::InstructionLabel, rd: u8, imm_val: ImmVal, datatype: ImmTypeLabel) -> TokenStruct
{
    TokenStruct {
        label: lab,
        group: isa::types::InstructionGroup::ITYPE,
        operands: Operands::IType2 { rd: u5::new(rd), imm: Imm { imm_val, datatype } },
    }
}

fn words(ret: InstructionsExpanded) -> Vec<Word>
{
    match ret
    {
        InstructionsExpanded::Single(a) => vec![a],
        InstructionsExpanded::LiExpansion(a, b) => vec![a, b],
        InstructionsExpanded::LiLuiExpansion(a, b, c) => vec![a, b, c],
    }
}

// ImmVal::Full immediate whose halves are easy to check: upper 17 bits = 5, lower 23 bits = 7
const FULL_TEST_VAL: u64 = (5 << 23) | 7;

// ============================================================
// I-type assembler
// ============================================================

#[test_case(&i3_helper(InstructionLabel::ADDI, 3, 4, ImmVal::Long(u23::new(300_000)), ImmTypeLabel::UINT)
    => vec![
        instr_word(fields(InstructionLabel::LI, 3, 0, 0) | long_imm(300_000, ImmTypeLabel::UINT)),
        instr_word(fields(InstructionLabel::ADD, 3, 4, 3)),
    ] ; "addi ImmVal::Long becomes li plus add")]
#[test_case(&i3_helper(InstructionLabel::ADDI, 3, 4, ImmVal::Full(u40::new(FULL_TEST_VAL)), ImmTypeLabel::UINT)
    => vec![
        instr_word(fields(InstructionLabel::LI, 3, 0, 0) | long_imm(7, ImmTypeLabel::UINT)),
        instr_word(fields(InstructionLabel::LUI, 3, 0, 0) | long_imm(320, ImmTypeLabel::UINT)), // FULL_TEST_VAL >> 17
        instr_word(fields(InstructionLabel::ADD, 3, 4, 3)),
    ] ; "addi ImmVal::Full becomes li lui add")]
fn assemble_i_type_accepts(instr: &TokenStruct) -> Vec<Word>
{
    words(assemble_i_type(instr).unwrap())
}

#[test_case(&i2_helper(InstructionLabel::LUI, 3, ImmVal::Full(u40::new(FULL_TEST_VAL)), ImmTypeLabel::UINT) ; "lui ImmVal::Full rejected")]
#[test_case(&i3_helper(InstructionLabel::ADDI, 3, 3, ImmVal::Long(u23::new(300_000)), ImmTypeLabel::UINT) ; "ImmVal::Long with rd equal rs1")]
#[test_case(&i3_helper(InstructionLabel::ADDI, 3, 3, ImmVal::Full(u40::new(FULL_TEST_VAL)), ImmTypeLabel::UINT) ; "ImmVal::Full with rd equal rs1")]
// documents current behavior: SUBI has no R-type equivalent mapped yet
fn assemble_i_type_rejects(instr: &TokenStruct)
{
    let r = assemble_i_type(instr);
    assert!(r.is_err(), "expected Err, got Ok");
}

// ============================================================
// Tokenizer: more inputs and output structure
// ============================================================

#[test_case("NOT R1, R2" ; "two operand r-type")]
#[test_case("LI R1, 40:UINT" ; "li")]
#[test_case("LUI R1, 5:UINT" ; "lui")]
#[test_case("ADD R1, R31, R15" ; "register bounds r-type")]
fn tokenize_instruction_accepts_more(instruction: &str)
{
    tokenize_instruction(instruction).unwrap();
}

#[test_case("ADD R32, R1, R2" ; "register just past max")]
#[test_case("ADD 1, R2, R3" ; "register missing prefix")]
#[test_case("ADD,R1,R2,R3" ; "missing spaces")]
#[test_case("ADD" ; "mnemonic only")]
#[test_case("FOO R1, R2, R3" ; "unknown mnemonic")]
#[test_case("LI R1, R2, 5:UINT" ; "li with 3 operands")]
#[test_case("ADD R1, R2, R3, R4" ; "too many operands")]
fn tokenize_instruction_fails_more(instruction: &str)
{
    let r = tokenize_instruction(instruction);
    assert!(r.is_err(), "expected Err, got {r:?}");
}

#[test_case("ADD R1, R2, R3" => r_helper(InstructionLabel::ADD, 1, 2, 3) ; "add structure")]
#[test_case("NOT R4, R5" => r_two_helper(InstructionLabel::NOT, 4, 5) ; "not structure")]
#[test_case("ADDI R1, R2, 40:UINT" => i3_helper(InstructionLabel::ADDI, 1, 2, ImmVal::Short(u18::new(40)), ImmTypeLabel::UINT) ; "addi structure")]
#[test_case("LI R5, 40:UINT" => i2_helper(InstructionLabel::LI, 5, ImmVal::Short(u18::new(40)), ImmTypeLabel::UINT) ; "li structure")]
#[test_case("EXTB R1, R2, R3" => r_helper(InstructionLabel::EXTB, 1, 2, 3) ; "extb structure test")]
#[test_case("INSRTB R1, R2, R3, R4" => r_four_helper(InstructionLabel::INSRTB, 1, 2, 3, 4) ; "extb structure test")]
#[test_case("MAC R1, R2, R3, R4" => r_four_helper(InstructionLabel::MAC, 1, 2, 3, 4) ; "mac structure test")]
#[test_case("MAC R1 R2 R3 R4" => r_four_helper(InstructionLabel::MAC, 1, 2, 3, 4) ; "mac structure test, no commas")]
fn tokenize_instruction_structure(instruction: &str) -> TokenStruct
{
    tokenize_instruction(instruction).unwrap()
}

fn size_class(n: i128, label: ImmTypeLabel) -> &'static str
{
    match process_imm(&format!("{n}:{}", <&str>::from(label))).unwrap().imm_val
    {
        ImmVal::Short(_) => "ImmVal::Short",
        ImmVal::Long(_) => "ImmVal::Long",
        ImmVal::Full(_) => "ImmVal::Full",
    }
}

#[test_case(UNSIGNED_SHORT_RANGE.max().unwrap() as i128, ImmTypeLabel::UINT => "ImmVal::Short" ; "unsigned ImmVal::Short max")]
#[test_case(UNSIGNED_SHORT_RANGE.max().unwrap() as i128 + 1,  ImmTypeLabel::UINT => "ImmVal::Long" ; "unsigned short max plus one")]
#[test_case(isa::constants::UNSIGNED_LONG_RANGE.max().unwrap() as i128,  ImmTypeLabel::UINT => "ImmVal::Long" ; "unsigned ImmVal::Long max")]
#[test_case(UNSIGNED_LONG_RANGE.max().unwrap() as i128 + 1,  ImmTypeLabel::UINT => "ImmVal::Full" ; "unsigned ImmVal::Long max plus one")]
#[test_case(isa::constants::UNSIGNED_FULL_RANGE.max().unwrap() as i128,  ImmTypeLabel::UINT => "ImmVal::Full" ; "unsigned ImmVal::Full max")]
#[test_case(SIGNED_SHORT_RANGE.min().unwrap() as i128,  ImmTypeLabel::SINT => "ImmVal::Short" ; "signed ImmVal::Short min")]
#[test_case(SIGNED_SHORT_RANGE.max().unwrap()  as i128,  ImmTypeLabel::SINT => "ImmVal::Short" ; "signed ImmVal::Short max")]
#[test_case(SIGNED_SHORT_RANGE.min().unwrap()  as i128 - 1,  ImmTypeLabel::SINT => "ImmVal::Long" ; "signed ImmVal::Short min minus one")]
#[test_case(SIGNED_SHORT_RANGE.max().unwrap()  as i128 + 1,  ImmTypeLabel::SINT => "ImmVal::Long" ; "signed ImmVal::Short max plus one")]
#[test_case(SIGNED_LONG_RANGE.min().unwrap()  as i128 - 1,  ImmTypeLabel::SINT => "ImmVal::Full" ; "signed ImmVal::Long min minus one")]
#[test_case(SIGNED_LONG_RANGE.max().unwrap()  as i128 + 1,  ImmTypeLabel::SINT => "ImmVal::Full" ; "signed ImmVal::Long max plus one")]
#[test_case(isa::constants::SIGNED_FULL_RANGE.min().unwrap()  as i128,  ImmTypeLabel::SINT => "ImmVal::Full" ; "signed ImmVal::Full min")]
#[test_case(isa::constants::SIGNED_FULL_RANGE.max().unwrap() as i128,  ImmTypeLabel::SINT => "ImmVal::Full" ; "signed ImmVal::Full max")]
fn imm_size_boundaries(n: i128, label: ImmTypeLabel) -> &'static str
{
    size_class(n, label)
}

#[test_case(1, 2, 3, 4      ; "ascending")]
#[test_case(31, 30, 29, 28  ; "high values")]
#[test_case(21, 10, 25, 6   ; "mixed bit patterns")]
fn rtype4_round_trip(rd: u8, rs1: u8, rs2: u8, rs3: u8)
{
    let w = Word::construct_rtype_4(InstructionLabel::MAC, u5::new(rd), u5::new(rs1), u5::new(rs2), u5::new(rs3));
    let t = w.disassemble().unwrap();

    assert_eq!(t.label, InstructionLabel::MAC);
    assert_eq!(
        t.operands,
        Operands::RType4 { rd: u5::new(rd), rs1: u5::new(rs1), rs2: u5::new(rs2), rs3: u5::new(rs3) }
    );
}
