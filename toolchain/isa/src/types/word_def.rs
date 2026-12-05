use std::fmt;

use arbitrary_int::u40;
use num_enum::TryFromPrimitive;

use pretty_assertions::assert_eq;

use super::*;
use crate::types::{
    ArgCount::{Four, Two},
    InstructionGroup::ITYPE,
    labels::{
        ArgCount::Three,
        InstructionGroup::{self, RTYPE},
        *,
    },
};
use anyhow::{Context, Result, ensure};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Default)]
pub struct Word
{
    pub tag: TypeLabel,
    pub data: u40,
}

impl Word
{
    pub fn from_bin(bin: u64) -> Result<Word>
    {
        ensure!(bin >> 46 == 0, "Binary value of {bin} is too large to be a valid word");

        Ok(Word {
            tag: TypeLabel::try_from_primitive(extract_bits_u64(bin, TAG_FIELD))
                .context("Could not map binary value to word")?,
            data: u40::new(extract_bits_u64(bin, DATA_FIELD)),
        })
    }

    pub fn to_u64(self) -> u64
    {
        ((self.tag as u64) << 40) | (self.data.value())
    }

    pub fn get_data(self) -> u40
    {
        self.data
    }

    fn set_rd(&mut self, index: u5)
    {
        assert_eq!(extract_bits(self.data, RD_FIELD), u40::new(0));
        self.data = insert_bits(self.data, index.value() as u64, RD_FIELD);
    }

    fn set_rs1(&mut self, index: u5)
    {
        assert_eq!(extract_bits(self.data, RS1_FIELD), u40::new(0));
        self.data = insert_bits(self.data, index.value() as u64, RS1_FIELD);
    }

    fn set_rs2(&mut self, index: u5)
    {
        assert_eq!(extract_bits(self.data, RS2_FIELD), u40::new(0));
        self.data = insert_bits(self.data, index.value() as u64, RS2_FIELD);
    }

    fn set_rs3(&mut self, index: u5)
    {
        assert_eq!(extract_bits(self.data, RS3_FIELD), u40::new(0));
        self.data = insert_bits(self.data, index.value() as u64, RS3_FIELD);
    }

    fn get_rd(self) -> u5
    {
        u5::new(extract_bits(self.data, RD_FIELD).value() as u8)
    }

    fn get_rs1(self) -> u5
    {
        u5::new(extract_bits(self.data, RS1_FIELD).value() as u8)
    }

    fn get_rs2(self) -> u5
    {
        u5::new(extract_bits(self.data, RS2_FIELD).value() as u8)
    }
    fn get_rs3(self) -> u5
    {
        u5::new(extract_bits(self.data, RS3_FIELD).value() as u8)
    }

    fn get_imm(self) -> Result<Imm>
    {
        assert_eq!(self.get_label()?.group(), InstructionGroup::ITYPE);
        let arg_count = self.get_label()?.get_arg_count();
        let imm: Imm = match arg_count
        {
            Two =>
            {
                let bin = self.data;
                let imm_type = <ImmTypeLabel>::try_from(extract_bits(bin, LONG_IMM_TAG_FIELD).value())
                    .context("Could not map immediate to type")?;
                let imm_val = u23::new(extract_bits(bin, LONG_IMM_VAL_FIELD).value() as u32);
                Imm { imm_val: ImmVal::Long(imm_val), datatype: imm_type }
            }
            Three =>
            {
                let bin = self.data;
                let imm_type = <ImmTypeLabel>::try_from(extract_bits(bin, SHORT_IMM_TAG_FIELD).value())
                    .context("Could not map immediate to type")?;
                let imm_val = u18::new(extract_bits(bin, SHORT_IMM_VAL_FIELD).value() as u32);
                Imm { imm_val: ImmVal::Short(imm_val), datatype: imm_type }
            }
            _others => panic!("How'd you get here? Inside get_imm function."),
        };
        Ok(imm)
    }

    fn get_label(self) -> Result<InstructionLabel>
    {
        let bin = self.data;
        let label = InstructionLabel::try_from_primitive(extract_bits(bin, OPCODE_FIELD).value())
            .context("Couldn't map opcode to instruction!")?;
        Ok(label)
    }

    pub fn disassemble(self) -> Result<TokenStruct>
    {
        let bits: u40 = self.data;
        let label = InstructionLabel::try_from_primitive(extract_bits(bits, OPCODE_FIELD).value())
            .context("Couldn't map opcode to instruction!")?;
        let group: InstructionGroup = label.group();

        let arg_count = label.get_arg_count();
        let rd = self.get_rd();

        match (group, arg_count)
        {
            (RTYPE, Four) =>
            {
                let rs1 = self.get_rs1();
                let rs2 = self.get_rs2();
                let rs3 = self.get_rs3();
                Ok(TokenStruct { label, group, operands: Operands::RType4 { rd, rs1, rs2, rs3 } })
            }
            (RTYPE, Three) =>
            {
                let rs1 = self.get_rs1();
                let rs2 = self.get_rs2();
                Ok(TokenStruct { label, group, operands: Operands::RType3 { rd, rs1, rs2 } })
            }
            (RTYPE, Two) =>
            {
                let rs1 = self.get_rs1();
                Ok(TokenStruct { label, group, operands: Operands::RType2 { rd, rs1 } })
            }
            (ITYPE, Three) =>
            {
                let rs1 = self.get_rs1();
                let imm = self.get_imm()?;
                Ok(TokenStruct { label, group, operands: Operands::IType3 { rd, rs1, imm } })
            }
            (ITYPE, Two) =>
            {
                let imm = self.get_imm()?;
                Ok(TokenStruct { label, group, operands: Operands::IType2 { rd, imm } })
            }
            _others => todo!("not done yet"),
        }
    }

    pub fn set_imm(&mut self, imm: Imm)
    {
        fn sign_extend(v: u64) -> u64
        {
            ((((v << 46) as i64) >> 46) as u64) & LONG_IMM_MASK23
        }

        let op_bits = extract_bits(self.data, OPCODE_FIELD).value();
        let is_load = op_bits == u64::from(InstructionLabel::LI) || op_bits == u64::from(InstructionLabel::LUI);

        let (imm_val, imm_field, tag_start) = match imm.imm_val
        {
            ImmVal::Short(uint) =>
            {
                let v = uint.value() as u64;
                if is_load
                {
                    // LI/LUI: short value goes in the long field
                    let v = if SIGNED_ARIMETHIC_TYPES_IMM.contains(&imm.datatype) { sign_extend(v) } else { v };
                    (v, LONG_IMM_FIELD, LONG_IMM_TAG_FIELD.low())
                }
                else
                {
                    (v, SHORT_IMM_FIELD, SHORT_IMM_TAG_FIELD.low())
                }
            }
            ImmVal::Long(uint) => (uint.value() as u64, LONG_IMM_FIELD, LONG_IMM_TAG_FIELD.low()),
            ImmVal::Full(_) => panic!("Why are you trying to insert a long into a single word?"),
        };

        let imm_bin = imm_val | (<u64>::from(imm.datatype) << tag_start);

        assert_eq!(extract_bits(self.data, imm_field), u40::new(0));
        self.data = insert_bits(self.data, imm_bin, imm_field)
    }

    fn set_opcode(&mut self, op: InstructionLabel)
    {
        assert_eq!(extract_bits(self.data, OPCODE_FIELD), u40::new(0));
        let op_bin = u64::from(op);
        self.data = insert_bits(self.data, op_bin, OPCODE_FIELD);
    }

    pub fn construct_rtype_4(op: InstructionLabel, rd: u5, rs1: u5, rs2: u5, rs3: u5) -> Word
    {
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_rd(rd);
        ret.set_rs1(rs1);
        ret.set_rs2(rs2);
        ret.set_rs3(rs3);
        ret
    }

    pub fn construct_rtype_3(op: InstructionLabel, rd: u5, rs1: u5, rs2: u5) -> Word
    {
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_rd(rd);
        ret.set_rs1(rs1);
        ret.set_rs2(rs2);
        ret
    }

    pub fn construct_rtype_2(op: InstructionLabel, rd: u5, rs1: u5) -> Word
    {
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.tag = TypeLabel::INSTRUCTION;
        ret.set_opcode(op);
        ret.set_rd(rd);
        ret.set_rs1(rs1);
        ret
    }

    pub fn construct_itype_3(op: InstructionLabel, rd: u5, rs1: u5, imm: Imm) -> Word
    {
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_rd(rd);
        ret.set_rs1(rs1);
        ret.set_imm(imm);
        ret
    }

    pub fn construct_itype_2(op: InstructionLabel, rd: u5, imm: Imm) -> Word
    {
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_rd(rd);
        ret.set_imm(imm);
        ret
    }

    pub fn get_i40(&self) -> i40
    {
        assert!(self.is_signed());
        i40::from_bits(self.data.value())
    }

    pub fn get_u40(&self) -> u40
    {
        self.data
    }

    pub fn is_signed(&self) -> bool
    {
        SIGNED_ARIMETHIC_TYPES.contains(&self.tag)
    }
    //NOTE: The get packed functions work with index 0 being right most and 4 being leftmost. This is backwards from array indexing
    pub fn get_upacked(&self, index: u64) -> u8
    {
        assert_eq!(self.tag, TypeLabel::UPACKED);
        assert!(index < 5);
        let br: BitRange = BitRange::new((8 * index + 7).try_into().unwrap(), (8 * index).try_into().unwrap());
        let val: u8 = u8::new(extract_bits(self.data, br).into());
        val
    }

    pub fn get_spacked(&self, index: u64) -> i8
    {
        assert_eq!(self.tag, TypeLabel::SPACKED);
        assert!(index < 5);
        let br: BitRange = BitRange::new((8 * index + 7).try_into().unwrap(), (8 * index).try_into().unwrap());
        let val: i8 = i8::masked_new(extract_bits(self.data, br));
        val
    }

    pub fn set_upacked(&mut self, val: u8, index: u64) -> u8
    {
        assert_eq!(self.tag, TypeLabel::UPACKED);
        assert!(index < 5);
        let br: BitRange = BitRange::new((8 * index + 7).try_into().unwrap(), (8 * index).try_into().unwrap());
        self.data = insert_bits(self.data, val as u64, br);
        val
    }

    pub fn set_spacked(&mut self, val: i8, index: u64) -> i8
    {
        const MASK: u64 = (1 << 8) - 1;
        assert_eq!(self.tag, TypeLabel::SPACKED);
        assert!(index < 5);
        let br: BitRange = BitRange::new((8 * index + 7).try_into().unwrap(), (8 * index).try_into().unwrap());
        self.data = insert_bits(self.data, (val as u64) & MASK, br);
        val
    }
}

impl fmt::Debug for Word
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result
    {
        write!(f, "{:}|{:040b}", <&str>::from(self.tag), self.data)
    }
}

#[derive(Debug, Clone)]
pub struct WordAndComment
{
    pub word: Word,
    pub comment: Option<String>,
}

impl WordAndComment
{
    pub fn to_hex(&self, encoding: EncodingType) -> String
    {
        //assert_ne!(encoding, EncodingType::Bin, "Bin encoding in to_hex() call");
        let comment = self.clone().comment.unwrap_or_default();
        if encoding == EncodingType::Hex
        {
            assert_eq!(comment, "");
        }
        format!("{:012X} {comment}", self.word.to_u64())
    }

    pub fn to_bytes(&self) -> [u8; 6]
    {
        assert_eq!(self.comment, None, "ERROR: Trying to create a binary encoding but it has a comment. This is a bug");
        let ret: [u8; 6] = self.word.to_u64().to_le_bytes()[..6].try_into().unwrap();
        assert_eq!(ret[5] >> 6, 0, "In 'to_bytes' to_u64 did not work correctly");
        ret
    }
}
