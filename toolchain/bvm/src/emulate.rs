#[cfg(test)]
mod emulator_tests;

use std::fs::File;
use std::io::BufWriter;
use std::io::Write;

use anyhow::Context;
use arbitrary_int::{u5, u40};

use isa::TypeLabel;
use isa::constants::*;

use anyhow::Ok;

pub mod alu;
pub use alu::*;
pub mod bvm_def;
pub mod mem;
pub use bvm_def::*;

use isa::types::{Imm, InstructionLabel, Operands, TokenStruct, word_def::*};
use isa::utils::extract_bits;

use anyhow::{Result, bail, ensure};

fn perform_trinary_arimethic(label: InstructionLabel, a: &Word, b: &Word, c: &Word) -> Result<AluResult>
{
    //bail!("Non-trinary instruction {} in trinary path", <&str>::from(label))
    use InstructionLabel::*;
    let result = match label
    {
        INSRTB => alu::insert_byte(a, b, c)?,
        MAC => alu::mac(a, b, c)?,
        ADD | EXTB | SUB | XOR | OR | DIV | AND | NOT | SHL | SHR | SLT | SEQ | NEG | MUL | MULH | MV | MAX | MIN
        | ADDI | SUBI | XORI | ORI | ANDI | SHRI | SHLI | SEQI | SLTI | LI | LUI | MULI | CONVERT | VMINT_B
        | VMINT_E | VMINT_S | REM | VBASE | VEND | VLEN | VMINT_BI | VMINT_EI | VMINT_SI | LOADI | STOREI | LOAD
        | STORE =>
        {
            bail!("Non-trinary instruction {} in trinary path", <&str>::from(label))
        }
    };
    Ok(result)
}

fn perform_binary_arimethic(label: InstructionLabel, a: &Word, b: &Word) -> Result<AluResult>
{
    use isa::types::labels::InstructionLabel::*;

    let result: AluResult = match label
    {
        ADD | ADDI => alu::add(a, b)?,
        SUB | SUBI => alu::sub(a, b)?,
        XOR | XORI => alu::xor(a, b)?,
        OR | ORI => alu::or(a, b)?,
        AND | ANDI => alu::and(a, b)?,
        SHL | SHLI => alu::shl(a, b)?,
        SHR | SHRI => alu::shr(a, b)?,
        MUL | MULI => alu::mul(a, b)?,
        MULH => alu::mulh(a, b)?,
        SLT | SLTI => alu::slt(a, b)?,
        SEQ | SEQI => alu::seq(a, b)?,
        MAX => alu::max(a, b)?,
        MIN => alu::min(a, b)?,
        EXTB => alu::extract_byte(a, b)?,
        DIV => alu::div(a, b)?,
        REM => alu::rem(a, b)?,
        NEG | NOT | INSRTB | CONVERT | MV | LI | LUI | MAC =>
        {
            unreachable!("{} is a unary or trinary instruction. Wrong control flow!", <&str>::from(label))
        }
        //views
        VMINT_B => todo!(),
        VMINT_E => todo!(),
        VMINT_S => todo!(),
        VBASE => todo!(),
        VEND => todo!(),
        VLEN => todo!(),
        VMINT_BI => todo!(),
        VMINT_EI => todo!(),
        VMINT_SI => todo!(),
        LOADI => todo!(),
        STOREI => todo!(),
        LOAD => todo!(),
        STORE => todo!(),
    };
    Ok(result)
}

fn perform_unary_arimethic(label: InstructionLabel, a: &Word) -> Result<AluResult>
{
    use isa::types::labels::InstructionLabel::*;

    let result: AluResult = match label
    {
        NOT => alu::not(a)?,
        NEG => alu::neg(a)?,
        MV => (*a, BvmFlags::Null()),
        ADD | SUB | MAX | MIN | MULI | XOR | OR | AND | SHL | SHR | SLT | SEQ | MUL | MULH | MAC | EXTB | INSRTB
        | ADDI | SUBI | DIV | XORI | SEQI | VMINT_B | VMINT_E | VMINT_S | VBASE | VEND | VLEN | VMINT_BI | VMINT_EI
        | VMINT_SI | REM | LOADI | STOREI | LOAD | STORE | ORI | ANDI | SHRI | SHLI | SLTI | LI | LUI | CONVERT =>
        {
            unreachable!("Not a unary operation")
        }
    };
    Ok(result)
}

fn perform_load_op_imm(label: InstructionLabel, vm: &mut BvmState, rd: u5, imm: &Imm) -> Result<()>
{
    use isa::types::labels::InstructionLabel::*;
    use isa::types::word_def::*;
    match label
    {
        LI =>
        {
            vm.write_gpr(imm.to_word(), rd);
        }
        LUI =>
        {
            let rd_type = vm.read_gpr(rd).tag;
            let imm_type = TypeLabel::from(imm.datatype);

            ensure!(
                rd_type == imm_type,
                "Cannot load upper immediate into a different destination type.\nDest:{}\nSource:{}",
                rd_type,
                imm_type
            );

            let br_lower = BitRange::new(16, 0);
            let rd_lower = extract_bits(vm.read_gpr(rd).get_u40(), br_lower);
            let imm_upper = imm.to_u40() << 17;
            let insert: u40 = imm_upper | rd_lower;
            let w = Word { tag: rd_type, data: insert };
            vm.write_gpr(w, rd);
        }
        ADD | SUB | XOR | MULI | MAX | MIN | OR | AND | NOT | SHL | SHR | SLT | SEQ | NEG | MUL | MULH | MAC | MV
        | REM | EXTB | INSRTB | ADDI | SUBI | VMINT_B | VMINT_E | VMINT_S | VBASE | VEND | VLEN | VMINT_BI
        | VMINT_EI | VMINT_SI | LOADI | STOREI | LOAD | STORE | XORI | SEQI | ORI | ANDI | SHRI | SHLI | SLTI | DIV
        | CONVERT =>
        {
            bail!("{} is not a register immediate arithmetic instruction", <&str>::from(label));
        }
    };
    Ok(())
}

fn process_r_type(vm: &mut BvmState, token: &TokenStruct) -> Result<()>
{
    let (result, rd) = match token.operands
    {
        Operands::RType4 { rd, rs1, rs2, rs3 } =>
        {
            let rs1_word = vm.read_gpr(rs1);
            let rs2_word = vm.read_gpr(rs2);
            let rs3_word = vm.read_gpr(rs3);
            (perform_trinary_arimethic(token.label, &rs1_word, &rs2_word, &rs3_word)?, rd)
        }
        Operands::RType3 { rd, rs1, rs2 } =>
        {
            let rs1_word = vm.read_gpr(rs1);
            let rs2_word = vm.read_gpr(rs2);
            (perform_binary_arimethic(token.label, &rs1_word, &rs2_word)?, rd)
        }
        Operands::RType2 { rd, rs1 } =>
        {
            let rs1_word = vm.read_gpr(rs1);
            (perform_unary_arimethic(token.label, &rs1_word)?, rd)
        }
        Operands::IType3 { rd: _, rs1: _, imm: _ } | Operands::IType2 { rd: _, imm: _ } =>
        {
            unreachable!("Reached I type operand in process r type?")
        }
    };

    //let (rd, rs1, rs2, rs3) = match token.operands
    //{
    //    Operands::RType3 { rd, rs1, rs2 } => (rd, rs1, Some(rs2), None),
    //    Operands::RType2 { rd, rs1 } => (rd, rs1, None, None),
    //    Operands::RType4 { rd, rs1, rs2, rs3 } => (rd, rs1, Some(rs2), Some(rs3)),
    //    _others @ Operands::IType3 { .. } | _others @ Operands::IType2 { .. } => panic!("Non R-Type on R-type branch"),
    //};

    //let rs1_word: Word = vm.read_gpr(rs1);
    //
    //if token.label == InstructionLabel::MV
    //{
    //    vm.write_gpr(rs1_word, rd);
    //    return Ok(());
    //}

    //let result: AluResult = if rs2.is_some() && rs3.is_none()
    //{
    //    let rs2_word = vm.read_gpr(rs2.unwrap());
    //    //        ensure!(
    //    //            rs1_word.tag == rs2_word.tag,
    //    //            "Tag of rs1: {} and tag of rs2: {} don't match",
    //    //            <&str>::from(rs1_word.tag),
    //    //            <&str>::from(rs2_word.tag)
    //    //        );
    //    perform_binary_arimethic(token.label, &rs1_word, &rs2_word)?
    //}
    //else if rs2.is_some() && rs3.is_some()
    //{
    //    let rs2_word = vm.read_gpr(rs2.unwrap());
    //    let rs3_word = vm.read_gpr(rs3.unwrap());
    //
    //    perform_trinary_arimethic(token.label, &rs1_word, &rs2_word, &rs3_word)?
    //}
    //else
    //{
    //    perform_unary_arimethic(token.label, &rs1_word)?
    //};
    match result.1
    {
        BvmFlags::Saturated(b) => vm.status.sat = b,
        BvmFlags::ModularWrap(b) => vm.status.wrap = b,
        BvmFlags::Null() => vm.status = StatusReg::default(),
    };
    vm.write_gpr(result.0, rd);
    Ok(())
}

fn process_i_type(vm: &mut BvmState, token: &TokenStruct) -> Result<()>
{
    let (result, rd) = match token.operands
    {
        Operands::RType4 { rd: _, rs1: _, rs2: _, rs3: _ }
        | Operands::RType3 { rd: _, rs1: _, rs2: _ }
        | Operands::RType2 { rd: _, rs1: _ } =>
        {
            unreachable!("Reached R-type destructure in process i type")
        }
        Operands::IType3 { rd, rs1, imm } =>
        {
            let rs1_word = vm.read_gpr(rs1);
            let imm_word = imm.to_word();
            (perform_binary_arimethic(token.label, &rs1_word, &imm_word)?, rd)
        }
        Operands::IType2 { rd, imm } =>
        {
            perform_load_op_imm(token.label, vm, rd, &imm)?;
            return Ok(());
        }
    };

    match result.1
    {
        BvmFlags::Saturated(b) => vm.status.sat = b,
        BvmFlags::ModularWrap(b) => vm.status.wrap = b,
        BvmFlags::Null() => vm.status = StatusReg::default(),
    };
    vm.write_gpr(result.0, rd);
    Ok(())
}

fn step(vm: &mut BvmState, token: &TokenStruct) -> Result<()>
{
    use isa::types::labels::InstructionGroup::*;
    match token.group
    {
        RTYPE => process_r_type(vm, token)?,
        ITYPE => process_i_type(vm, token)?,
        VRTYPE => process_vr_type(vm, token)?,
        VITYPE => process_vi_type(vm, token)?,
        STYPE => todo!(),
        BTYPE => todo!(),
        UTYPE => todo!(),
        JTYPE => todo!(),
        CTYPE => todo!(),
        LTYPE => todo!(),
        PTYPE => todo!(),
        QTYPE => todo!(),
        MITYPE => todo!(),
        MRTYPE => todo!(),
    };
    vm.pc += 1;
    Ok(())
}

fn process_vr_type(_vm: &mut BvmState, _token: &TokenStruct) -> Result<()>
{
    todo!()
}

fn process_vi_type(_vm: &mut BvmState, _token: &TokenStruct) -> Result<()>
{
    todo!()
}

pub fn execute_code(
    vm: &mut BvmState,
    input_instructions: Vec<Word>,
    print_range: std::range::Range<usize>,
    trace_file_name: &Option<String>,
) -> Result<()>
{
    //let mut trace_buf = String::with_capacity(0);
    let mut trace_writer = if let Some(trace_name) = trace_file_name
    {
        println!("Writing to trace file '{trace_name}'..");
        Some(BufWriter::with_capacity(1 << 20, File::create(trace_name)?))
    }
    else
    {
        None
    };

    let mut trace_buf = String::with_capacity(3600);
    let mut write_status_to_trace = |vm: &BvmState, pc: &usize, trace_file_name: &Option<String>| -> Result<()> {
        trace_buf.clear();
        if print_range.contains(pc)
            && trace_file_name.is_some()
            && let Some(writer) = trace_writer.as_mut()
        {
            vm.print_status(&mut trace_buf)?;
            writeln!(writer, "{trace_buf}")?;
        }
        Ok(())
    };

    while vm.pc < input_instructions.len()
    {
        let tokens = input_instructions[vm.pc].disassemble().with_context(|| {
            format!("PC '{:?}': Could not disassemble instruction '{:?}''", vm.pc, input_instructions[vm.pc])
        })?;
        write_status_to_trace(vm, &vm.pc, trace_file_name)?;
        //hex_to_instr_word(&input_instructions[vm.pc]).context("Could not convert hex to word")?.disassemble()?;
        step(vm, &tokens).with_context(|| format!("VM faulted at step {}", vm.pc))?;
    }

    write_status_to_trace(vm, &vm.pc, trace_file_name)?;

    if let Some(writer) = trace_writer.as_mut()
    {
        writer.flush()?;
    }

    Ok(())

    //Ok(())
}
