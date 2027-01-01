use std::{assert_matches, os::macos::raw::stat};

use anyhow::{Context, Ok, bail, ensure};
use arbitrary_int::u40;
use isa::{
    ImmTypeLabel,
    InstructionLabel::{self, INSRTB, RESMOD, RESSAT, SSAT},
    Operands, Reg, TypeLabel, Word,
    constants::{BitRange, ONE, ROM_SIZE, ZERO},
    utils::extract_bits,
};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct HaltFlag(bool);

use crate::{
    bvm_def::{BvmFlags, BvmState},
    emulate::alu::{self, AluResult},
};
use anyhow::Result;

impl BvmState
{
    fn set_reg_with_flag(&mut self, label: &InstructionLabel, rd: Reg)
    {
        use InstructionLabel::*;
        let flag = match label
        {
            SMOD => self.status.wrap,
            SSAT => self.status.sat,
            _others => panic!("Invalid instruction '{label}' in set_reg_with_flag at PC: {}", self.pc),
        };
        let flag_word = Word { tag: TypeLabel::BOOL, data: u40::new(flag as u64) };
        self.write_gpr(flag_word, rd);
    }

    fn set_flag_with_reg(&mut self, label: &InstructionLabel, rs1: Reg) -> Result<()>
    {
        let status_to_write = self.read_gpr(rs1);
        ensure!(status_to_write.tag == TypeLabel::BOOL, "Trying to write a non-BOOL to a status reg: {}", status_to_write.tag);
        assert_matches!(status_to_write.data, ZERO | ONE, "BOOL is not a 0/1 got {}", status_to_write.data);
        match label
        {
            RESMOD =>
            {
                self.status.wrap = status_to_write.data.value() != 0;
            }
            RESSAT =>
            {
                self.status.sat = status_to_write.data.value() != 0;
            }
            _others => panic!("Invalid instruction '{label}' in set_flag_with_reg at PC: {}", self.pc),
        }
        Ok(())
    }
    fn immediate_loads(&mut self, label: &InstructionLabel, a: &Word, rd: Reg) -> Result<()>
    {
        use InstructionLabel::*;
        match label
        {
            LI =>
            {
                self.write_gpr(*a, rd);
            }
            LUI =>
            {
                let rd_type = self.read_gpr(rd).tag;
                let imm_type = a.tag;
                //ensure!(rd_type == imm_type, "Cannot use LUI on a target register of a different type! RD was {rd_type}, LUI was {imm_type}");

                let br_lower = BitRange::new(22, 0);
                let rd_lower = extract_bits(self.read_gpr(rd).data, br_lower);
                let imm_upper = a.data << 23;
                let insert = Word { tag: imm_type, data: imm_upper | rd_lower };
                self.write_gpr(insert, rd);
            }
            _others => panic!("Not a pure register op: {label}"),
        }
        Ok(())
    }

    fn execute_tri_arimethic(label: &InstructionLabel, a: &Word, b: &Word, c: &Word) -> Result<AluResult>
    {
        use InstructionLabel::*;

        let result = match label
        {
            MAC => alu::mac(a, b, c),
            SEL => alu::sel(a, b, c),
            INSRTB => alu::insert_byte(a, b, c),
            _others => panic!("Invalid instruction '{label}' in execute_tri_arimethic"),
        }
        .with_context(|| format!("Issue executing trinary instruction {label}"))?;
        Ok(result)
    }
    fn execute_bi_arimethic(label: &InstructionLabel, a: &Word, b: &Word) -> Result<AluResult>
    {
        use InstructionLabel::*;

        let result = match label
        {
            ADD | ADDI => alu::add(a, b),
            SUB | SUBI => alu::sub(a, b),
            XOR | XORI => alu::xor(a, b),
            OR | ORI => alu::or(a, b),
            AND | ANDI => alu::and(a, b),
            SHL | SHLI => alu::shl(a, b),
            SHR | SHRI => alu::shr(a, b),
            SGT | SGTI => alu::sgt(a, b),
            SLT | SLTI => alu::slt(a, b),
            SEQ | SEQI => alu::seq(a, b),
            TAGEQ | TAGEQI => alu::tageq(a, b),
            MUL | MULI => alu::mul(a, b),
            MULH => alu::mulh(a, b),
            MAX => alu::max(a, b),
            MIN => alu::min(a, b),
            EXTB | EXTBI => alu::extract_byte(a, b),
            DIV => alu::div(a, b),
            REM => alu::rem(a, b),
            CONVERT => alu::convert(a, b),
            _others => panic!("Invalid instruction in binary path: {label}"),
        }
        .with_context(|| format!("Issue executing binary instruction {label}"))?;
        Ok(result)
    }

    fn execute_un_arimethic(label: &InstructionLabel, a: &Word) -> Result<AluResult>
    {
        use InstructionLabel::*;
        let result = match label
        {
            NOT => alu::not(a),
            CLZ => alu::clz(a),
            NEG => alu::neg(a),
            TAGOF => alu::tagof(a),
            MV => Ok((*a, BvmFlags::Null())),
            _others => panic!("Invalid isntruction in unary arimethic: {label}"),
        }
        .with_context(|| format!("Issue executing unary instruction {label}"))?;
        Ok(result)
    }

    fn update_with_alu_result(&mut self, result: &AluResult, rd: Reg)
    {
        match result.1
        {
            crate::bvm_def::BvmFlags::Saturated(f) => self.status.sat = f,
            crate::bvm_def::BvmFlags::ModularWrap(f) => self.status.wrap = f,
            crate::bvm_def::BvmFlags::Null() => (),
        }
        self.write_gpr(result.0, rd);
    }

    pub fn step(&mut self) -> Result<HaltFlag>
    {
        let token = self
            .get_instruction()
            .with_context(|| format!("Couldn't step function at PC:{}, got an invalid instruction", self.pc))?
            .disassemble()
            .with_context(|| format!("Couldn't disassemble instruction at PC:{}", self.pc))?;

        let instruction_label = &token.label;
        let mut next_pc = self.pc + 1;
        match token.operands
        {
            Operands::RType4 { rd, rs1, rs2, rs3 } =>
            {
                let a = self.read_gpr(rs1);
                let b = self.read_gpr(rs2);
                let c = self.read_gpr(rs3);

                let result = BvmState::execute_tri_arimethic(instruction_label, &a, &b, &c).context("Issue with trinary instruction")?;
                self.update_with_alu_result(&result, rd);
            }
            Operands::RType3 { rd, rs1, rs2 } =>
            {
                let a = self.read_gpr(rs1);
                let b = self.read_gpr(rs2);

                let result = BvmState::execute_bi_arimethic(instruction_label, &a, &b).context("Issue with binary instruction")?;
                self.update_with_alu_result(&result, rd);
            }
            Operands::RType2 { rd, rs1 } =>
            {
                let a = self.read_gpr(rs1);
                let result = BvmState::execute_un_arimethic(instruction_label, &a).context("Issue with unary instruction")?;
                self.update_with_alu_result(&result, rd);
            }
            Operands::IType3 { rd, rs1, imm } =>
            {
                let a = self.read_gpr(rs1);
                let b = imm.to_word();

                let result = BvmState::execute_bi_arimethic(instruction_label, &a, &b).context("Issue with binary instruction")?;
                self.update_with_alu_result(&result, rd);
            }
            Operands::IType2 { rd, imm } =>
            {
                let a = imm.to_word();
                self.immediate_loads(instruction_label, &a, rd).context("Issue with pure register op")?;
            }
            Operands::Stype0 => match instruction_label
            {
                InstructionLabel::HALT => return Ok(HaltFlag(true)),
                InstructionLabel::TRAP => todo!("traps not implemented"),
                _others => panic!("not an SType!"),
            },
            Operands::QRtype1 { rs1 } =>
            {
                self.set_flag_with_reg(instruction_label, rs1).context("Issue writing to status registers")?;
            }
            Operands::Qtype1 { rd } =>
            {
                self.set_reg_with_flag(instruction_label, rd);
            }
            Operands::JIType1 { imm } =>
            {
                let jump_address = imm.to_word().data.value() as usize;
                ensure!(imm.tag == ImmTypeLabel::UINT, "Trying to jump using a non UINT type, type was {}", imm.tag);
                next_pc = jump_address;
            }
            Operands::Jtype1 { rs1 } =>
            {
                let jump_address = self.read_gpr(rs1);
                ensure!(jump_address.tag == TypeLabel::UINT, "Trying to jump on a non-UINT type, type was {}", jump_address.tag);
                next_pc = jump_address.data.value() as usize;
            }
            Operands::JItype2 { rd, imm } =>
            {
                let return_address = Word { tag: TypeLabel::UINT, data: u40::new(self.pc as u64 + 1u64) };
                self.write_gpr(return_address, rd);

                let jump_address = imm.to_word().data.value() as usize;
                ensure!(imm.tag == ImmTypeLabel::UINT, "Trying to jump to a non UINT");
                next_pc = jump_address;
            }
            Operands::Jtype2 { rd, rs1 } =>
            {
                let return_address = Word { tag: TypeLabel::UINT, data: u40::new(self.pc as u64 + 1u64) };
                self.write_gpr(return_address, rd);

                let jump_address = self.read_gpr(rs1);
                ensure!(jump_address.tag == TypeLabel::UINT, "Trying to jump on a non-UINT type, type was {}", jump_address.tag);
                next_pc = jump_address.data.value() as usize;
            }
            Operands::Btype2 { rs1, imm } =>
            {
                let jump_address = imm.to_word().data.value() as usize;
                ensure!(imm.tag == ImmTypeLabel::UINT, "Trying to jump using a non UINT type, type was {}", imm.tag);

                let branch_flag = self.read_gpr(rs1);
                ensure!(branch_flag.tag == TypeLabel::BOOL, "Can only branch on BOOL types, got {}", branch_flag.tag);

                let bool_val = branch_flag.data.value() != 0;
                if (*instruction_label == InstructionLabel::BT && bool_val) || (*instruction_label == InstructionLabel::BF && !bool_val)
                {
                    next_pc = jump_address;
                }
            }
            Operands::VRtype2 { rd, vs1 } => todo!(),
            Operands::VMtype3 { vd, vs1, rs2 } => todo!(),
            Operands::VMItype3 { vd, vs1, imm } => todo!(),
            Operands::MIType3 { rd, vs1, imm } => todo!(),
            Operands::MRType3 { rd, vs1, rs2 } => todo!(),
            Operands::VMRType3 { vd, vs1, rs2 } => todo!(),
            Operands::VMEMIType3 { vd, vs1, imm } => todo!(),
            Operands::VRType4 { vd, vs1, rs2, rs3 } => todo!(),
            Operands::RVRType2 { vd, vs1 } => todo!(),
        }
        self.pc = next_pc;
        Ok(HaltFlag(false))
    }
    pub fn execute_code_no_trace(&mut self) -> Result<()>
    {
        while self.pc < std::cmp::min(ROM_SIZE, self.highest_code_addr)
        {
            let is_halted = self.step().with_context(|| format!("VM faulted at step {}", self.pc))?;
            if is_halted.0
            {
                break;
            }
        }

        Ok(())
    }

    pub fn execute_code(&mut self, print_range: std::range::Range<usize>, trace_file_name: Option<&str>) -> Result<()>
    {
        let mut trace_buf = String::with_capacity(3600);
        let trace_flag: bool = trace_file_name.is_some();

        while self.pc < std::cmp::min(ROM_SIZE, self.highest_code_addr)
        {
            if trace_flag && print_range.contains(&self.pc)
            {
                self.print_status(&mut trace_buf).with_context(|| format!("Issue printing status at PC:{}", self.pc))?;
            }

            let halt_flag = self.step().with_context(|| format!("VM faulted at step {}", self.pc))?;
            if halt_flag.0
            {
                break;
            }
        }

        if trace_flag && print_range.contains(&self.pc)
        {
            self.print_status(&mut trace_buf).with_context(|| format!("Issue printing status at PC:{}", self.pc))?;
        }

        if let Some(trace_path) = trace_file_name
        {
            std::fs::write(trace_path, trace_buf).with_context(|| format!("Issue writing trace to path {trace_path}"))?;
        }
        Ok(())
    }
}
