use std::fmt;

use arbitrary_int::u40;
use num_enum::TryFromPrimitive;

use pretty_assertions::assert_eq;

use super::*;
use crate::types::{
    InstructionGroup::ITYPE,
    labels::{
        InstructionGroup::{self, RTYPE},
        *,
    },
};
use anyhow::{Context, Ok, Result, ensure};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Default, Hash)]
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
                .with_context(|| format!("Could not map binary value '{:X}' to word", bin))?,
            data: u40::new(extract_bits_u64(bin, DATA_FIELD)),
        })
    }

    pub fn to_u64(self) -> u64
    {
        ((self.tag as u64) << 40) | (self.data.value())
    }

    pub fn get_data_as_i64(&self) -> i64
    {
        let data: u64 = self.data.value();
        let data_sext: i64 = ((data << 24) as i64) >> 24;
        data_sext
    }

    pub fn get_data(self) -> u40
    {
        self.data
    }

    fn set_rd(&mut self, index: Reg)
    {
        assert_eq!(extract_bits(self.data, RD_FIELD), ZERO);
        self.data = insert_bits(self.data, index.0.value() as u64, RD_FIELD);
    }

    fn set_vd(&mut self, index: VReg)
    {
        assert_eq!(extract_bits(self.data, RD_FIELD), ZERO);
        self.data = insert_bits(self.data, index.0.value() as u64, RD_FIELD);
    }

    fn set_rs1(&mut self, index: Reg)
    {
        assert_eq!(extract_bits(self.data, RS1_FIELD), ZERO);
        self.data = insert_bits(self.data, index.0.value() as u64, RS1_FIELD);
    }

    fn set_vs1(&mut self, index: VReg)
    {
        assert_eq!(extract_bits(self.data, RS1_FIELD), ZERO);
        self.data = insert_bits(self.data, index.0.value() as u64, RS1_FIELD);
    }

    fn set_rs2(&mut self, index: Reg)
    {
        assert_eq!(extract_bits(self.data, RS2_FIELD), ZERO);
        self.data = insert_bits(self.data, index.0.value() as u64, RS2_FIELD);
    }

    fn set_vs2(&mut self, index: VReg)
    {
        assert_eq!(extract_bits(self.data, RS2_FIELD), ZERO);
        self.data = insert_bits(self.data, index.0.value() as u64, RS2_FIELD);
    }

    fn set_rs3(&mut self, index: Reg)
    {
        assert_eq!(extract_bits(self.data, RS3_FIELD), ZERO);
        self.data = insert_bits(self.data, index.0.value() as u64, RS3_FIELD);
    }

    fn set_vs3(&mut self, index: VReg)
    {
        assert_eq!(extract_bits(self.data, RS3_FIELD), ZERO);
        self.data = insert_bits(self.data, index.0.value() as u64, RS3_FIELD);
    }

    fn get_rd(&self) -> Reg
    {
        Reg(u5::new(extract_bits(self.data, RD_FIELD).value() as u8))
    }

    fn get_vd(&self) -> VReg
    {
        VReg(u5::new(extract_bits(self.data, RD_FIELD).value() as u8))
    }

    fn get_rs1(&self) -> Reg
    {
        Reg(u5::new(extract_bits(self.data, RS1_FIELD).value() as u8))
    }

    fn get_vs1(&self) -> VReg
    {
        VReg(u5::new(extract_bits(self.data, RS1_FIELD).value() as u8))
    }

    fn get_rs2(&self) -> Reg
    {
        Reg(u5::new(extract_bits(self.data, RS2_FIELD).value() as u8))
    }

    fn get_vs2(&self) -> VReg
    {
        VReg(u5::new(extract_bits(self.data, RS2_FIELD).value() as u8))
    }

    fn get_rs3(&self) -> Reg
    {
        Reg(u5::new(extract_bits(self.data, RS3_FIELD).value() as u8))
    }

    fn get_vs3(&self) -> VReg
    {
        VReg(u5::new(extract_bits(self.data, RS3_FIELD).value() as u8))
    }

    pub fn get_convert_target_label(self) -> Result<TypeLabel>
    {
        let target_type = extract_bits(self.data, CONVERT_TARGET_TYPE_FIELD);
        let label = self.get_label()?;
        pretty_assertions::assert_eq!(
            label,
            InstructionLabel::CONVERT,
            "Trying to extract target type of a CONVERT on a non-CONVERT instruction. Instruction is {}",
            label
        );
        TypeLabel::try_from_primitive(target_type.value() as u64)
            .with_context(|| format!("C-type instruction has invalid target type of '{}'", target_type))
    }

    fn get_imm(self) -> Result<Imm>
    {
        use InstructionGroup::*;
        let label = self.get_label().context("Couldn't decode label in get_imm")?;
        let group = label.group();
        assert!(
            matches!(group, ITYPE | BTYPE | JITYPE | VMITYPE | MITYPE),
            "Trying to get immediate for {label} which does not have an immediate field!"
        );
        Ok(
            if LONG_IMM_INSTRUCTIONS.contains(&label)
            {
                let imm_val = ImmVal::Long(u23::masked_new(extract_bits(self.data, LONG_IMM_VAL_FIELD)));
                let imm_type_bits = extract_bits(self.data, LONG_IMM_TAG_FIELD).value();
                let imm_type = ImmTypeLabel::try_from_primitive(imm_type_bits).with_context(|| {
                    format!("Could not map Imm type bits in get_imm call to type label, got '{imm_type_bits:04b}', ")
                })?;
                Imm { imm_val, datatype: imm_type }
            }
            else
            {
                let imm_val = ImmVal::Short(u18::masked_new(extract_bits(self.data, SHORT_IMM_VAL_FIELD)));
                let imm_type_bits = extract_bits(self.data, SHORT_IMM_TAG_FIELD).value();
                let imm_type = ImmTypeLabel::try_from_primitive(imm_type_bits).with_context(|| {
                    format!("Could not map Imm type bits in get_imm call to type label, got '{imm_type_bits:04b}', ")
                })?;
                Imm { imm_val, datatype: imm_type }
            },
        )
    }

    fn get_label(self) -> Result<InstructionLabel>
    {
        let bin = self.data;
        let label =
            InstructionLabel::try_from_primitive(extract_bits(bin, OPCODE_FIELD).value()).with_context(|| {
                format!("Couldn't map opcode to instruction! Opcode value was {:X}", extract_bits(bin, OPCODE_FIELD))
            })?;
        Ok(label)
    }

    pub fn disassemble(self) -> Result<TokenStruct>
    {
        let bits: u40 = self.data;
        let label = InstructionLabel::try_from_primitive(extract_bits(bits, OPCODE_FIELD).value())
            .with_context(|| format!("Couldn't map opcode: {:X} to instruction!", extract_bits(bits, OPCODE_FIELD)))?;

        let arg_count = label.get_arg_count();
        let group: InstructionGroup = label.group();

        use crate::ArgCount::*;
        use crate::InstructionGroup::*;

        Ok(match arg_count
        {
            Zero => match group
            {
                STYPE => TokenStruct { label, group, operands: Operands::Stype0 },
                g @ RTYPE
                | g @ VMITYPE
                | g @ VMTYPE
                | g @ ITYPE
                | g @ VRTYPE
                | g @ JITYPE
                | g @ QRTYPE
                | g @ MITYPE
                | g @ MRTYPE
                | g @ BTYPE
                | g @ JTYPE
                | g @ QTYPE
                | g @ VMRType
                | g @ VMEMIType =>
                {
                    unreachable!("No instruction of group '{g}' has zero arguments!");
                }
            },
            One => match group
            {
                JITYPE =>
                {
                    let imm = self.get_imm().with_context(|| format!("Could not decode immediate for {label}"))?;
                    TokenStruct { label, group, operands: Operands::JIType1 { imm } }
                }
                JTYPE =>
                {
                    let rs1 = self.get_rs1();
                    TokenStruct { label, group: JTYPE, operands: Operands::Jtype1 { rs1 } }
                }
                QRTYPE =>
                {
                    let rs1 = self.get_rs1();
                    TokenStruct { label, group, operands: Operands::QRtype1 { rs1 } }
                }
                QTYPE =>
                {
                    let rd = self.get_rd();
                    TokenStruct { label, group, operands: Operands::RType1 { rd } }
                }
                g @ ITYPE
                | g @ VRTYPE
                | g @ MITYPE
                | g @ MRTYPE
                | g @ STYPE
                | g @ BTYPE
                | g @ RTYPE
                | g @ VMITYPE
                | g @ VMTYPE
                | g @ VMRType
                | g @ VMEMIType =>
                {
                    unreachable!("No instruction of group '{g}' has one arguments!");
                }
            },
            Two => match group
            {
                RTYPE =>
                {
                    let rd = self.get_rd();
                    let rs1 = self.get_rs1();
                    TokenStruct { label, group, operands: Operands::RType2 { rd, rs1 } }
                }
                ITYPE =>
                {
                    let rd = self.get_rd();
                    let imm: Imm = self.get_imm().with_context(|| format!("Could not decode immediate for {label}"))?;
                    TokenStruct { label, group, operands: Operands::IType2 { rd, imm } }
                }
                JITYPE =>
                {
                    let rd = self.get_rd();
                    let imm: Imm = self.get_imm().with_context(|| format!("Could not decode immediate for {label}"))?;
                    TokenStruct { label, group, operands: Operands::JItype2 { rd, imm } }
                }
                JTYPE =>
                {
                    let rd = self.get_rd();
                    let rs1 = self.get_rs1();
                    TokenStruct { label, group, operands: Operands::Jtype2 { rd, rs1 } }
                }
                BTYPE =>
                {
                    let rs1 = self.get_rs1();
                    let imm: Imm = self.get_imm().with_context(|| format!("Could not decode immediate for {label}"))?;
                    TokenStruct { label, group, operands: Operands::Btype2 { rs1, imm } }
                }
                VRTYPE =>
                {
                    let rd = self.get_rd();
                    let vs1 = self.get_vs1();
                    TokenStruct { label, group, operands: Operands::VRtype2 { rd, vs1 } }
                }
                g @ VMITYPE
                | g @ VMTYPE
                | g @ QRTYPE
                | g @ MITYPE
                | g @ MRTYPE
                | g @ STYPE
                | g @ QTYPE
                | g @ VMRType
                | g @ VMEMIType =>
                {
                    unreachable!("No instruction of group '{g}' has two arguments!");
                }
            },
            Three => match group
            {
                RTYPE =>
                {
                    let rd = self.get_rd();
                    let rs1 = self.get_rs1();
                    let rs2 = self.get_rs2();
                    TokenStruct { label, group, operands: Operands::RType3 { rd, rs1, rs2 } }
                }
                ITYPE =>
                {
                    let rd = self.get_rd();
                    let rs1 = self.get_rs1();
                    let imm: Imm = self.get_imm().with_context(|| format!("Could not decode immediate for {label}"))?;
                    TokenStruct { label, group, operands: Operands::IType3 { rd, rs1, imm } }
                }
                VMTYPE =>
                {
                    let vd = self.get_vd();
                    let vs1 = self.get_vs1();
                    let rs2 = self.get_rs2();
                    TokenStruct { label, group, operands: Operands::VMtype3 { vd, vs1, rs2 } }
                }
                VMITYPE =>
                {
                    let vd = self.get_vd();
                    let vs1 = self.get_vs1();
                    let imm: Imm = self.get_imm().with_context(|| format!("Could not decode immediate for {label}"))?;
                    TokenStruct { label, group, operands: Operands::VMItype3 { vd, vs1, imm } }
                }
                MITYPE =>
                {
                    let rd = self.get_rd();
                    let vs1 = self.get_vs1();
                    let imm: Imm = self.get_imm().with_context(|| format!("Could not decode immediate for {label}"))?;
                    TokenStruct { label, group, operands: Operands::MIType3 { rd, vs1, imm } }
                }
                MRTYPE =>
                {
                    let rd = self.get_rd();
                    let vs1 = self.get_vs1();
                    let rs2 = self.get_rs2();
                    TokenStruct { label, group, operands: Operands::MRType3 { rd, vs1, rs2 } }
                }
                VMRType =>
                {
                    let vd = self.get_vd();
                    let vs1 = self.get_vs1();
                    let rs2 = self.get_rs2();
                    TokenStruct { label, group, operands: Operands::VMRType3 { vd, vs1, rs2 } }
                }
                VMEMIType =>
                {
                    let vd = self.get_vd();
                    let vs1 = self.get_vs1();
                    let imm: Imm = self.get_imm().with_context(|| format!("Could not decode immediate for {label}"))?;
                    TokenStruct { label, group, operands: Operands::VMEMIType3 { vd, vs1, imm } }
                }
                g @ JITYPE | g @ VRTYPE | g @ QRTYPE | g @ STYPE | g @ BTYPE | g @ JTYPE | g @ QTYPE =>
                {
                    unreachable!("No instruction of group '{g}' has three arguments!");
                }
            },
            Four => match group
            {
                RTYPE =>
                {
                    let rd = self.get_rd();
                    let rs1 = self.get_rs1();
                    let rs2 = self.get_rs2();
                    let rs3 = self.get_rs3();
                    TokenStruct { label, group, operands: Operands::RType4 { rd, rs1, rs2, rs3 } }
                }
                g @ VMITYPE
                | g @ VMTYPE
                | g @ ITYPE
                | g @ VRTYPE
                | g @ JITYPE
                | g @ QRTYPE
                | g @ MITYPE
                | g @ MRTYPE
                | g @ STYPE
                | g @ BTYPE
                | g @ JTYPE
                | g @ QTYPE
                | g @ VMRType
                | g @ VMEMIType =>
                {
                    unreachable!("No instruction of group '{g}' has four arguments!");
                }
            },
        })
    }

    pub fn set_imm(&mut self, imm: Imm)
    {
        let op_bits = extract_bits(self.data, OPCODE_FIELD).value();
        let label = InstructionLabel::try_from(op_bits)
            .context("While trying to set immediate could not decode opcode into a label")
            .unwrap();

        use InstructionLabel::*;
        match imm.imm_val
        {
            ImmVal::Short(uint) =>
            {
                assert!(!matches!(label, LUI | LI | BF | BT | JASI | JMPI));
                assert_eq!(extract_bits(self.data, SHORT_IMM_VAL_FIELD), ZERO);
                self.data = insert_bits(self.data, uint.value() as u64, SHORT_IMM_VAL_FIELD);
                assert_eq!(extract_bits(self.data, SHORT_IMM_TAG_FIELD), ZERO);
                self.data = insert_bits(self.data, imm.datatype.into(), SHORT_IMM_TAG_FIELD);
            }
            ImmVal::Long(uint) =>
            {
                assert_eq!(extract_bits(self.data, LONG_IMM_VAL_FIELD), ZERO);
                self.data = insert_bits(self.data, uint.value() as u64, LONG_IMM_VAL_FIELD);
                assert_eq!(extract_bits(self.data, LONG_IMM_TAG_FIELD), ZERO);
                self.data = insert_bits(self.data, imm.datatype.into(), LONG_IMM_TAG_FIELD);
            }
            ImmVal::Full(_) =>
            {
                panic!(
                    "Trying to set a FULL immediate for a '{self:?}' which is a '{}' this should have been expanded",
                    label
                )
            }
        };
    }

    fn set_opcode(&mut self, op: InstructionLabel)
    {
        assert_eq!(extract_bits(self.data, OPCODE_FIELD), ZERO);
        let op_bin = u64::from(op);
        self.data = insert_bits(self.data, op_bin, OPCODE_FIELD);
    }

    pub fn construct_rtype_4(op: InstructionLabel, rd: Reg, rs1: Reg, rs2: Reg, rs3: Reg) -> Word
    {
        assert_eq!(op.group(), RTYPE);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_rd(rd);
        ret.set_rs1(rs1);
        ret.set_rs2(rs2);
        ret.set_rs3(rs3);
        ret
    }

    pub fn construct_rtype_3(op: InstructionLabel, rd: Reg, rs1: Reg, rs2: Reg) -> Word
    {
        assert_eq!(op.group(), RTYPE);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_rd(rd);
        ret.set_rs1(rs1);
        ret.set_rs2(rs2);
        ret
    }

    pub fn construct_rtype_2(op: InstructionLabel, rd: Reg, rs1: Reg) -> Word
    {
        assert_eq!(op.group(), RTYPE);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.tag = TypeLabel::INSTRUCTION;
        ret.set_opcode(op);
        ret.set_rd(rd);
        ret.set_rs1(rs1);
        ret
    }

    pub fn construct_rtype_1(op: InstructionLabel, rd: Reg) -> Word
    {
        assert_eq!(op.group(), RTYPE);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_rd(rd);
        ret
    }

    pub fn construct_itype_3(op: InstructionLabel, rd: Reg, rs1: Reg, imm: Imm) -> Word
    {
        assert_eq!(op.group(), ITYPE);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_rd(rd);
        ret.set_rs1(rs1);
        ret.set_imm(imm);
        ret
    }

    pub fn construct_itype_2(op: InstructionLabel, rd: Reg, imm: Imm) -> Word
    {
        assert_eq!(op.group(), ITYPE);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_rd(rd);
        ret.set_imm(imm);
        ret
    }

    pub fn construct_stype_0(op: InstructionLabel) -> Word
    {
        assert_eq!(op.group(), InstructionGroup::STYPE);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret
    }
    pub fn construct_jitype_1(op: InstructionLabel, imm: Imm) -> Word
    {
        assert_eq!(op.group(), InstructionGroup::JITYPE);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_imm(imm);
        ret
    }

    pub fn construct_jtype_1(op: InstructionLabel, rs1: Reg) -> Word
    {
        assert_eq!(op.group(), InstructionGroup::JTYPE);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_rs1(rs1);
        ret
    }

    pub fn construct_jitype_2(op: InstructionLabel, rd: Reg, imm: Imm) -> Word
    {
        assert_eq!(op.group(), InstructionGroup::JITYPE);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_rd(rd);
        ret.set_imm(imm);
        ret
    }
    pub fn construct_jtype_2(op: InstructionLabel, rd: Reg, rs1: Reg) -> Word
    {
        assert_eq!(op.group(), InstructionGroup::JTYPE);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_rd(rd);
        ret.set_rs1(rs1);
        ret
    }

    pub fn construct_btype_2(op: InstructionLabel, rs1: Reg, imm: Imm) -> Word
    {
        assert_eq!(op.group(), InstructionGroup::BTYPE);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_rs1(rs1);
        ret.set_imm(imm);
        ret
    }

    pub fn construct_qtype_1(op: InstructionLabel, rd: Reg) -> Word
    {
        assert_eq!(op.group(), InstructionGroup::QTYPE);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_rd(rd);
        ret
    }
    pub fn construct_qrtype_1(op: InstructionLabel, rs1: Reg) -> Word
    {
        assert_eq!(op.group(), InstructionGroup::QRTYPE);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_rs1(rs1);
        ret
    }
    pub fn construct_vr_type_2(op: InstructionLabel, rd: Reg, vs1: VReg) -> Word
    {
        assert_eq!(op.group(), InstructionGroup::VRTYPE);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_rd(rd);
        ret.set_vs1(vs1);
        ret
    }
    pub fn construct_vm_type_3(op: InstructionLabel, vd: VReg, vs1: VReg, rs2: Reg) -> Word
    {
        assert_eq!(op.group(), InstructionGroup::VMTYPE);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_vd(vd);
        ret.set_vs1(vs1);
        ret.set_rs2(rs2);
        ret
    }

    pub fn construct_vmi_type_3(op: InstructionLabel, vd: VReg, vs1: VReg, imm: Imm) -> Word
    {
        assert_eq!(op.group(), InstructionGroup::VMTYPE);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_vd(vd);
        ret.set_vs1(vs1);
        ret.set_imm(imm);
        ret
    }
    pub fn construct_mi_type_3(op: InstructionLabel, rd: Reg, vs1: VReg, imm: Imm) -> Word
    {
        assert_eq!(op.group(), InstructionGroup::MITYPE);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_rd(rd);
        ret.set_vs1(vs1);
        ret.set_imm(imm);
        ret
    }

    pub fn construct_mr_type_3(op: InstructionLabel, rd: Reg, vs1: VReg, rs2: Reg) -> Word
    {
        assert_eq!(op.group(), InstructionGroup::MRTYPE);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_rd(rd);
        ret.set_vs1(vs1);
        ret.set_rs2(rs2);
        ret
    }

    pub fn construct_vmr_type_3(op: InstructionLabel, vd: VReg, vs1: VReg, rs2: Reg) -> Word
    {
        assert_eq!(op.group(), InstructionGroup::VMRType);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_vd(vd);
        ret.set_vs1(vs1);
        ret.set_rs2(rs2);
        ret
    }

    pub fn construct_vmemi_type_3(op: InstructionLabel, vd: VReg, vs1: VReg, imm: Imm) -> Word
    {
        assert_eq!(op.group(), InstructionGroup::VMEMIType);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_vd(vd);
        ret.set_vs1(vs1);
        ret.set_imm(imm);
        ret
    }

    pub fn construct_vr_type_4(op: InstructionLabel, vd: VReg, vs1: VReg, rs2: Reg, rs3: Reg) -> Word
    {
        assert_eq!(op.group(), InstructionGroup::VMRType);
        let mut ret: Word = Word { tag: TypeLabel::INSTRUCTION, ..Default::default() };
        ret.set_opcode(op);
        ret.set_vd(vd);
        ret.set_vs1(vs1);
        ret.set_rs2(rs2);
        ret.set_rs3(rs3);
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

    pub fn apply_to_lane_unsigned(&self, b: &Word, f: fn(u8, u8) -> u8) -> Word
    {
        assert_eq!(self.tag, TypeLabel::UPACKED);
        assert_eq!(b.tag, TypeLabel::UPACKED);
        let mut y = Word { tag: b.tag, data: ZERO };

        for i in 0..PACKED_LANES
        {
            let lane_result: u8 = f(self.get_upacked(i), b.get_upacked(i));
            y.set_upacked(lane_result, i);
        }
        y
    }

    pub fn apply_to_lane_signed(&self, b: &Word, f: fn(i8, i8) -> i8) -> Word
    {
        assert_eq!(self.tag, TypeLabel::SPACKED);
        assert_eq!(b.tag, TypeLabel::SPACKED);
        let mut y = Word { tag: b.tag, data: ZERO };

        for i in 0..PACKED_LANES
        {
            let lane_result: i8 = f(self.get_spacked(i), b.get_spacked(i));
            y.set_spacked(lane_result, i);
        }
        y
    }

    pub fn as_upacked_array(&self) -> [u8; 5]
    {
        assert!(self.tag == TypeLabel::UPACKED);
        let mut ret: [u8; 5] = [0; 5];
        for i in 0..PACKED_LANES
        {
            ret[i as usize] = self.get_upacked(i);
        }
        ret
    }

    pub fn as_spacked_array(&self) -> [i8; 5]
    {
        assert!(self.tag == TypeLabel::SPACKED);
        let mut ret: [i8; 5] = [0; 5];
        for i in 0..PACKED_LANES
        {
            ret[i as usize] = self.get_spacked(i);
        }
        ret
    }
}

impl TryFrom<&str> for Word
{
    type Error = anyhow::Error;

    fn try_from(hex: &str) -> Result<Word>
    {
        const RADIX: u32 = 16;

        let bin: arbitrary_int::u46 = arbitrary_int::u46::try_new(u64::from_str_radix(hex, RADIX)?)?;
        let ret = Word {
            tag: TypeLabel::try_from_primitive(extract_bits_u64(bin.value(), TAG_FIELD).value())?,
            data: u40::masked_new(bin),
        };
        ensure!(ret.tag == TypeLabel::INSTRUCTION, "Instruction is not an instruction type, is {}", ret.tag);
        Ok(ret)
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
pub struct WordPlusComment
{
    pub word: Word,
    pub comment: Option<String>,
}

impl WordPlusComment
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
}
