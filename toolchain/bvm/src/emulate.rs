#[cfg(test)]
mod alu_tests;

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

impl BvmState
{
    fn perform_trinary_arimethic(label: InstructionLabel, a: &Word, b: &Word, c: &Word) -> Result<AluResult>
    {
        //bail!("Non-trinary instruction {} in trinary path", <&str>::from(label))
        use InstructionLabel::*;
        let result = match label
        {
            INSRTB | INSRTBI => alu::insert_byte(a, b, c)?,
            MAC => alu::mac(a, b, c)?,
            SEL => alu::sel(a, b, c)?,
            ADD | EXTB | SGT | TAGEQ | TAGEQI | SMOD | SSAT | RESMOD | RESSAT | CLZ | TAGOF | EXTBI | SUB | BF
            | JASI | JASR | JR | HALT | TRAP | BT | XOR | OR | DIV | AND | NOT | SHL | SHR | SLT | SEQ | NEG | MUL
            | MULH | MV | MAX | MIN | ADDI | SUBI | XORI | ORI | ANDI | SHRI | SHLI | SEQI | SLTI | LI | LUI | MULI
            | CONVERT | VMINT_B | VMINT_E | VMINT_S | REM | VBASE | VEND | VLEN | VMINT_BI | VMINT_EI | VMINT_SI
            | READI | WRITEI | READ | WRITE =>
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
            EXTB | EXTBI => alu::extract_byte(a, b)?,
            DIV => alu::div(a, b)?,
            REM => alu::rem(a, b)?,
            SGT => alu::sgt(a, b)?,
            CLZ => todo!(),
            TAGEQ | TAGEQI => alu::tageq(a, b)?,
            NEG | NOT | SEL | INSRTB | INSRTBI | TAGOF | CONVERT | MV | LI | LUI | MAC =>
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
            READI => todo!(),
            WRITEI => todo!(),
            READ => todo!(),
            WRITE => todo!(),
            //Monsters
            SMOD => todo!(),
            SSAT => todo!(),
            RESMOD => todo!(),
            RESSAT => todo!(),
            BT => todo!(),
            BF => todo!(),
            JASI => todo!(),
            JR => todo!(),
            JASR => todo!(),
            HALT => todo!(),
            TRAP => todo!(),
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
            TAGOF => alu::tagof(a)?,
            MV => (*a, BvmFlags::Null()),
            SMOD => todo!(),
            SSAT => todo!(),
            RESMOD => todo!(),
            RESSAT => todo!(),
            ADD | SUB | MAX | MIN | MULI | XOR | OR | AND | SHL | SHR | SLT | SEQ | MUL | MULH | MAC | EXTB
            | INSRTB | ADDI | SUBI | DIV | XORI | SEQI | VMINT_B | VMINT_E | VMINT_S | VBASE | VEND | VLEN
            | VMINT_BI | VMINT_EI | VMINT_SI | REM | READI | WRITEI | READ | WRITE | ORI | ANDI | SHRI | SHLI
            | SLTI | LI | LUI | CONVERT | SGT | TAGEQ | CLZ | SEL =>
            {
                unreachable!("Not a unary operation")
            }
            TAGEQI => todo!(),
            EXTBI => todo!(),
            INSRTBI => todo!(),
            BT => todo!(),
            BF => todo!(),
            JASI => todo!(),
            JR => todo!(),
            JASR => todo!(),
            HALT => todo!(),
            TRAP => todo!(),
        };
        Ok(result)
    }

    fn perform_load_op_imm(&mut self, label: InstructionLabel, rd: u5, imm: &Imm) -> Result<()>
    {
        use isa::types::labels::InstructionLabel::*;
        use isa::types::word_def::*;
        match label
        {
            LI =>
            {
                self.write_gpr(imm.to_word(), rd);
            }
            LUI =>
            {
                let rd_type = self.read_gpr(rd).tag;
                let imm_type = TypeLabel::from(imm.datatype);

                ensure!(
                    rd_type == imm_type,
                    "Cannot load upper immediate into a different destination type.\nDest:{rd_type}\nSource:{imm_type}",
                );

                let br_lower = BitRange::new(16, 0);
                let rd_lower = extract_bits(self.read_gpr(rd).get_u40(), br_lower);
                let imm_upper = imm.to_u40() << 17;
                let insert: u40 = imm_upper | rd_lower;
                let w = Word { tag: rd_type, data: insert };
                self.write_gpr(w, rd);
            }
            ADD | SUB | XOR | MULI | MAX | MIN | OR | AND | NOT | SHL | SHR | SLT | SEQ | NEG | MUL | MULH | MAC
            | MV | REM | EXTB | INSRTB | ADDI | SUBI | VMINT_B | VMINT_E | VMINT_S | VBASE | VEND | VLEN | VMINT_BI
            | VMINT_EI | VMINT_SI | READI | WRITEI | READ | WRITE | XORI | SEQI | ORI | ANDI | SHRI | SHLI | SLTI
            | DIV | CONVERT =>
            {
                bail!("{} is not a register immediate arithmetic instruction", <&str>::from(label));
            }
        };
        Ok(())
    }

    fn process_r_type(&mut self, token: &TokenStruct) -> Result<()>
    {
        let (result, rd) = match token.operands
        {
            Operands::RType4 { rd, rs1, rs2, rs3 } =>
            {
                let rs1_word = self.read_gpr(rs1);
                let rs2_word = self.read_gpr(rs2);
                let rs3_word = self.read_gpr(rs3);
                (Self::perform_trinary_arimethic(token.label, &rs1_word, &rs2_word, &rs3_word)?, rd)
            }
            Operands::RType3 { rd, rs1, rs2 } =>
            {
                let rs1_word = self.read_gpr(rs1);
                let rs2_word = self.read_gpr(rs2);
                (Self::perform_binary_arimethic(token.label, &rs1_word, &rs2_word)?, rd)
            }
            Operands::RType2 { rd, rs1 } =>
            {
                let rs1_word = self.read_gpr(rs1);
                (Self::perform_unary_arimethic(token.label, &rs1_word)?, rd)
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
            BvmFlags::Saturated(b) => self.status.sat = b,
            BvmFlags::ModularWrap(b) => self.status.wrap = b,
            BvmFlags::Null() => self.status = StatusReg::default(),
        }
        self.write_gpr(result.0, rd);
        Ok(())
    }

    fn process_i_type(&mut self, token: &TokenStruct) -> Result<()>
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
                let rs1_word = self.read_gpr(rs1);
                let imm_word = imm.to_word();
                (Self::perform_binary_arimethic(token.label, &rs1_word, &imm_word)?, rd)
            }
            Operands::IType2 { rd, imm } =>
            {
                self.perform_load_op_imm(token.label, rd, &imm)?;
                return Ok(());
            }
        };

        match result.1
        {
            BvmFlags::Saturated(b) => self.status.sat = b,
            BvmFlags::ModularWrap(b) => self.status.wrap = b,
            BvmFlags::Null() => self.status = StatusReg::default(),
        }
        self.write_gpr(result.0, rd);
        Ok(())
    }

    fn process_vr_type(&mut self, _token: &TokenStruct) -> Result<()>
    {
        todo!()
    }

    fn process_vi_type(&mut self, _token: &TokenStruct) -> Result<()>
    {
        todo!()
    }
}
