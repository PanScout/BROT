use super::*;
#[derive(Debug, Clone, Copy, Default, Hash, PartialEq, Eq)]
pub struct Reg(pub u5);
#[derive(Debug, Clone, Copy, Default, Hash, PartialEq, Eq)]
pub struct VReg(pub u5);
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum EncodingType
{
    HexC,
    #[default]
    Hex,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum ImmVal
{
    Short(u18),
    Long(u23),
    Full(u40),
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Imm
{
    pub imm_val: ImmVal,
    pub datatype: ImmTypeLabel,
}
impl Imm
{
    fn sext_to_i40(&self) -> i40
    {
        assert!(SIGNED_ARIMETHIC_TYPES_IMM.contains(&self.datatype));
        match self.imm_val
        {
            ImmVal::Short(uint) => i40::masked_new(((uint.value() as i64) << 46) >> 46),
            ImmVal::Long(uint) => i40::masked_new(((uint.value() as i64) << 41) >> 41),
            ImmVal::Full(uint) => i40::from_bits(uint.value()),
        }
    }

    //TODO This is a sign extension bug
    pub fn to_u40(&self) -> u40
    {
        if SIGNED_ARIMETHIC_TYPES_IMM.contains(&self.datatype)
        {
            u40::masked_new(self.sext_to_i40())
        }
        else
        {
            match self.imm_val
            {
                ImmVal::Short(uint) =>
                {
                    if SIGNED_ARIMETHIC_TYPES_IMM.contains(&self.datatype)
                    {
                        u40::masked_new(self.sext_to_i40().value())
                    }
                    else
                    {
                        u40::new(uint.value() as u64)
                    }
                }

                ImmVal::Long(uint) =>
                {
                    if SIGNED_ARIMETHIC_TYPES_IMM.contains(&self.datatype)
                    {
                        u40::masked_new(self.sext_to_i40().value())
                    }
                    else
                    {
                        u40::new(uint.value() as u64)
                    }
                }
                ImmVal::Full(uint) => u40::new(uint.value()),
            }
        }
    }

    pub fn to_word(&self) -> Word
    {
        Word { tag: TypeLabel::from(self.datatype), data: self.to_u40() }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Copy)]
pub enum Operands
{
    RType4
    {
        rd: Reg,
        rs1: Reg,
        rs2: Reg,
        rs3: Reg,
    },
    RType3
    {
        rd: Reg,
        rs1: Reg,
        rs2: Reg,
    },
    RType2
    {
        rd: Reg,
        rs1: Reg,
    },
    IType3
    {
        rd: Reg,
        rs1: Reg,
        imm: Imm,
    },
    IType2
    {
        rd: Reg,
        imm: Imm,
    },
    Stype0,
    JIType1
    {
        imm: Imm,
    },
    Jtype1
    {
        rs1: Reg,
    },
    JItype2
    {
        rd: Reg,
        imm: Imm,
    },
    Jtype2
    {
        rd: Reg,
        rs1: Reg,
    },
    Btype2
    {
        rs1: Reg,
        imm: Imm,
    },
    Qtype1
    {
        rd: Reg,
    },
    QRtype1
    {
        rs1: Reg,
    },
    VRtype2
    {
        rd: Reg,
        vs1: VReg,
    },
    VMtype3
    {
        vd: VReg,
        vs1: VReg,
        rs2: Reg,
    },
    VMItype3
    {
        vd: VReg,
        vs1: VReg,
        imm: Imm,
    },
    MIType3
    {
        rd: Reg,
        vs1: VReg,
        imm: Imm,
    },
    MRType3
    {
        rd: Reg,
        vs1: VReg,
        rs2: Reg,
    },
    VMRType3
    {
        vd: VReg,
        vs1: VReg,
        rs2: Reg,
    },
    VMEMIType3
    {
        vd: VReg,
        vs1: VReg,
        imm: Imm,
    },
    VRType4
    {
        vd: VReg,
        vs1: VReg,
        rs2: Reg,
        rs3: Reg,
    },
    RVRType2
    {
        vd: VReg,
        vs1: VReg,
    },
}

#[derive(Clone, PartialEq, Eq, Debug, Copy)]
pub struct TokenStruct
{
    pub label: InstructionLabel,
    pub group: InstructionGroup,
    pub operands: Operands,
}
