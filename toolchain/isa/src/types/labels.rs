use num_enum::{IntoPrimitive, TryFromPrimitive};
use strum::{EnumCount, EnumIter, EnumString, IntoStaticStr};

use crate::types::ArgCount::{Four, Three, Two};

use anyhow::{Result, bail};

#[repr(u64)]
#[derive(
    Debug,
    PartialEq,
    PartialOrd,
    Eq,
    Clone,
    Copy,
    strum::Display,
    IntoPrimitive,
    TryFromPrimitive,
    EnumString,
    IntoStaticStr,
    EnumCount,
    Default,
)]

pub enum TypeLabel
{
    #[default]
    //DEFAULT
    FREE = 0,
    //INT types
    UINT,
    SINT,
    UMOD,
    SMOD,
    //PACKED
    UPACKED,
    SPACKED,
    //BOOL
    BOOL,
    //FIXED
    Q31_8,
    Q23_16,
    Q19_20,
    Q15_24,
    Q7_32,
    //VIEWS
    VIEWB,
    VIEWBW,
    VIEWL,
    //SYSTEM TYPES/MEM
    INSTRUCTION,
    INERT,
}

#[repr(u64)]
#[derive(
    Debug,
    PartialEq,
    strum::Display,
    Eq,
    Clone,
    Copy,
    IntoPrimitive,
    TryFromPrimitive,
    EnumString,
    IntoStaticStr,
    EnumIter,
)]
pub enum ImmTypeLabel
{
    UINT = 0,
    UMOD = 1,
    UPACKED = 2,
    BOOL = 3,
    SINT = 4,
    SMOD = 5,
    Q31_8 = 6,
    Q23_16 = 7,
    Q19_20 = 8,
    Q15_24 = 9,
    Q7_32 = 10,
    SPACKED = 11,
    //Constrained subset of type for immediates
}

impl ImmTypeLabel
{
    pub fn type_label_to_imm_label(label: TypeLabel) -> Result<ImmTypeLabel>
    {
        match label
        {
            TypeLabel::UINT => Ok(ImmTypeLabel::UINT),
            TypeLabel::UMOD => Ok(ImmTypeLabel::UMOD),
            TypeLabel::UPACKED => Ok(ImmTypeLabel::UPACKED),
            TypeLabel::BOOL => Ok(ImmTypeLabel::BOOL),
            TypeLabel::SINT => Ok(ImmTypeLabel::SINT),
            TypeLabel::SMOD => Ok(ImmTypeLabel::SMOD),
            TypeLabel::Q31_8 => Ok(ImmTypeLabel::Q31_8),
            TypeLabel::Q23_16 => Ok(ImmTypeLabel::Q23_16),
            TypeLabel::Q15_24 => Ok(ImmTypeLabel::Q15_24),
            TypeLabel::Q7_32 => Ok(ImmTypeLabel::Q7_32),
            TypeLabel::SPACKED => Ok(ImmTypeLabel::SPACKED),
            TypeLabel::Q19_20 => Ok(ImmTypeLabel::Q19_20),
            TypeLabel::FREE
            | TypeLabel::VIEWBW
            | TypeLabel::INSTRUCTION
            | TypeLabel::VIEWL
            | TypeLabel::VIEWB
            | TypeLabel::INERT => bail!("{label:?} is not a valid immediate type"),
        }
    }

    pub fn to_type_label(self) -> Result<TypeLabel>
    {
        match self
        {
            ImmTypeLabel::UINT => Ok(TypeLabel::UINT),
            ImmTypeLabel::UMOD => Ok(TypeLabel::UMOD),
            ImmTypeLabel::UPACKED => Ok(TypeLabel::UPACKED),
            ImmTypeLabel::BOOL => Ok(TypeLabel::BOOL),
            ImmTypeLabel::SINT => Ok(TypeLabel::SINT),
            ImmTypeLabel::SMOD => Ok(TypeLabel::SMOD),
            ImmTypeLabel::Q31_8 => Ok(TypeLabel::Q31_8),
            ImmTypeLabel::Q23_16 => Ok(TypeLabel::Q23_16),
            ImmTypeLabel::Q15_24 => Ok(TypeLabel::Q15_24),
            ImmTypeLabel::Q7_32 => Ok(TypeLabel::Q7_32),
            ImmTypeLabel::SPACKED => Ok(TypeLabel::SPACKED),
            ImmTypeLabel::Q19_20 => Ok(TypeLabel::Q19_20),
        }
    }
}

#[repr(u8)]
#[derive(
    Debug,
    PartialEq,
    Eq,
    Clone,
    Copy,
    strum::Display,
    TryFromPrimitive,
    IntoPrimitive,
    EnumString,
    IntoStaticStr,
    EnumCount,
)]
pub enum InstructionGroup
{
    //These are grouped by argument format
    RTYPE = 0,
    ITYPE,
    CTYPE,
    VRTYPE,
    VITYPE,
    MITYPE,
    MRTYPE,
    //sus beyond here
    STYPE,
    BTYPE,
    UTYPE,
    JTYPE,
    LTYPE,
    PTYPE,
    QTYPE,
}

#[repr(u64)]
#[derive(
    Debug,
    PartialEq,
    Eq,
    strum::Display,
    PartialOrd,
    Clone,
    Copy,
    TryFromPrimitive,
    IntoPrimitive,
    EnumString,
    IntoStaticStr,
)]
#[allow(non_camel_case_types)]
pub enum InstructionLabel
{
    // R-type
    ADD = 0,
    SUB,
    XOR,
    OR,
    AND,
    NOT,
    SHL,
    SHR,
    SLT, // rd = 1 if rs1 < rs2 else 0, output is bool
    SEQ, // rd = 1 if rs1 == rs2 else 0,
    NEG, // flip sign, error on unsigned.
    MUL,
    MULH,
    MAC, // ( rd <- rs1  * rs2 + rs3)
    MV,
    MAX,
    MIN,
    EXTB,   //Extract from packed into register
    INSRTB, //Insert from register into packed
    DIV,

    // I-type
    ADDI,
    SUBI,
    XORI,
    ORI,
    ANDI,
    SHRI,
    SHLI,
    SEQI,
    SLTI,
    LI,
    LUI,
    MULI,

    // C-type
    CONVERT,

    //VR Type
    VMINT_B,
    VMINT_E,
    VMINT_S,
    VBASE,
    VEND, //last index
    VLEN, //last index + 1

    //VI Type
    VMINT_BI,
    VMINT_EI,
    VMINT_SI,

    //MI Type
    LOADI,
    STOREI,

    //MR Type
    LOAD,
    STORE,
}

impl InstructionLabel
{
    pub fn group(&self) -> InstructionGroup
    {
        use InstructionGroup::*;
        use InstructionLabel::*;
        match self
        {
            ADD | SUB | XOR | OR | AND | NOT | SHL | SHR | SLT | SEQ | NEG | MUL | MULH | MAC | MV | EXTB | INSRTB
            | MAX | MIN | DIV => RTYPE,

            ADDI | SUBI | MULI | XORI | SEQI | ORI | ANDI | SHRI | SHLI | SLTI | LI | LUI => ITYPE,

            CONVERT => CTYPE,

            VMINT_B | VMINT_E | VMINT_S | VBASE | VEND | VLEN => VRTYPE,

            VMINT_BI | VMINT_EI | VMINT_SI => VITYPE,

            LOADI | STOREI => MITYPE,

            LOAD | STORE => MRTYPE,
        }
    }

    //Refactor to do label -> group -> arg count
    pub fn get_arg_count(&self) -> ArgCount
    {
        use InstructionLabel::*;
        match self
        {
            NOT | NEG | MV | LI | LUI => Two,
            MAC | INSRTB => Four,
            CONVERT => todo!(),
            _ => Three,
        }
    }

    pub fn itype_to_rtype_equivalent(&self) -> Result<InstructionLabel>
    {
        use InstructionLabel::*;
        match &self
        {
            ADDI => Ok(ADD),
            SUBI => Ok(SUB),
            XORI => Ok(XOR),
            ORI => Ok(OR),
            ANDI => Ok(AND),
            SHRI => Ok(SHR),
            SHLI => Ok(SHL),
            SEQI => Ok(SEQ),
            SLTI => Ok(SLT),
            LI => Ok(LI),
            LUI => Ok(LUI),
            MULI => Ok(MUL),
            LOADI => Ok(LOAD),
            STOREI => Ok(STORE),
            ADD | SUB | XOR | OR | AND | NOT | SHL | SHR | SLT | SEQ | NEG | MUL | MULH | MAC | MV | MAX | MIN
            | EXTB | INSRTB | CONVERT | VMINT_B | VMINT_E | VMINT_S | VBASE | VEND | VLEN | VMINT_BI | VMINT_EI
            | VMINT_SI | LOAD | STORE | DIV =>
            {
                bail!("{} is not an I-type instruction to map from", <&str>::from(self));
            }
        }
    }
}
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, IntoPrimitive)]
pub enum ArgCount
{
    Two = 2,
    Three = 3,
    Four = 4,
}
