use num_enum::{IntoPrimitive, TryFromPrimitive};
use strum::{EnumCount, EnumIter, EnumString, IntoStaticStr};

use crate::{
    ImmTypeLabel::{Q15_24, Q19_20, Q23_16, Q31_8},
    types::ArgCount::{Four, Three, Two},
};

use anyhow::{Context, Error, Result, bail, ensure};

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
    Hash,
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
    TAG,
}

impl TypeLabel
{
    pub fn get_fixed_frac(&self) -> u32
    {
        use TypeLabel::*;
        match &self
        {
            Q31_8 => 8,
            Q23_16 => 16,
            Q19_20 => 20,
            Q15_24 => 24,
            Q7_32 => 32,
            FREE | UINT | SINT | UMOD | SMOD | TAG | UPACKED | SPACKED | BOOL | VIEWB | VIEWBW | VIEWL
            | INSTRUCTION | INERT => panic!("Calling get-fixed_frac on fixed type: '{self}'"),
        }
    }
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
    TAG = 12,
    //Constrained subset of type for immediates
}

impl ImmTypeLabel
{
    pub fn get_fixed_frac(&self) -> u64
    {
        TypeLabel::from(*self).get_fixed_frac().into()
    }
}

impl TryFrom<TypeLabel> for ImmTypeLabel
{
    type Error = Error;

    fn try_from(label: TypeLabel) -> Result<ImmTypeLabel>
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
            TypeLabel::TAG => Ok(ImmTypeLabel::TAG),
            TypeLabel::FREE
            | TypeLabel::VIEWBW
            | TypeLabel::INSTRUCTION
            | TypeLabel::VIEWL
            | TypeLabel::VIEWB
            | TypeLabel::INERT => bail!("{label:?} is not a valid immediate type"),
        }
    }
}

impl From<ImmTypeLabel> for TypeLabel
{
    fn from(value: ImmTypeLabel) -> Self
    {
        match value
        {
            ImmTypeLabel::UINT => TypeLabel::UINT,
            ImmTypeLabel::UMOD => TypeLabel::UMOD,
            ImmTypeLabel::UPACKED => TypeLabel::UPACKED,
            ImmTypeLabel::BOOL => TypeLabel::BOOL,
            ImmTypeLabel::SINT => TypeLabel::SINT,
            ImmTypeLabel::SMOD => TypeLabel::SMOD,
            ImmTypeLabel::Q31_8 => TypeLabel::Q31_8,
            ImmTypeLabel::Q23_16 => TypeLabel::Q23_16,
            ImmTypeLabel::Q15_24 => TypeLabel::Q15_24,
            ImmTypeLabel::Q7_32 => TypeLabel::Q7_32,
            ImmTypeLabel::SPACKED => TypeLabel::SPACKED,
            ImmTypeLabel::Q19_20 => TypeLabel::Q19_20,
            ImmTypeLabel::TAG => TypeLabel::TAG,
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
    VRTYPE,
    VMTYPE,
    MITYPE,
    MRTYPE,
    VMITYPE,
    VMRType,
    VMEMIType,
    STYPE,  //System for HALT, ECALL, etc
    JTYPE,  //Jump with registers
    JITYPE, //Jump with immediates
    QTYPE,  //Query type for interacting with registers
    QRTYPE,
    BTYPE,
    RVRType,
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
    SGT,   // rd = 1 if rs1 > rs1 else o output is bool //TODO
    SLT,   // rd = 1 if rs1 < rs2 else 0, output is bool
    SEQ,   // rd = 1 if rs1 == rs2 else 0,
    TAGEQ, //tag1 == tag2
    //TODO Make the status flags sticky (set by any op that wraps/saturates, never cleared by ops).
    //     SMOD and SSAT then become read-and-clear: rd = flag as bool, then flag = 0.
    //     SMOD right after a UMOD ADD still works as carry-out.
    SMOD,   //Set if modular wrap //TODO
    SSAT,   //Set if satuared //TODO
    RESMOD, //Sets MOD flag equal to register, accepts only bools.
    RESSAT, //Sets SAT flag equal to register, accepts only bools.
    CLZ,    //count leading zeroes
    NEG,    // flip sign, error on unsigned.
    MUL,
    MULH,
    MAC, // ( rd <- rs1  * rs2 + rs3)
    //TODO SEL rd, rs1, rs2, rs3: rd = rs2 if rs1 else rs3. rs1 must be BOOL, traps otherwise.
    SEL, //     Same 3-source format as MAC. rd takes the tag of whichever source is chosen. //TODO
    MV,
    MAX,
    MIN,
    EXTB,   //Extract from packed into register
    INSRTB, //Insert from register into packed
    DIV,
    REM, //TODO
    //TODO (later) CLZ rd, rs1: count leading zeros. Add when writing software sqrt/log/normalization.
    //CLZ,
    //TODO (later) TAGOF rd, rs1: rd = numeric tag encoding of rs1 as a plain UINT (no TAG type needed).
    //     Only add if TAGEQI chains become a bottleneck for dynamic dispatch.
    TAGOF,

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
    SGTI,
    TAGEQI, //Tag equal immediate //TODO
    LI,
    LUI,
    MULI,
    EXTBI,
    //     Needs two source registers plus an immediate, so it does not fit plain I-type encoding.

    // C-type
    //TODO Finish CONVERT. Needs two modes: value conversion (SINT -8 -> UINT saturates to 0,
    //     Q -> int rounds) and bit reinterpretation (same 40 bits, new tag, e.g. UINT -> UPACKED).
    //     Must refuse INSTRUCTION and the VIEW types as a target, or programs can forge them.
    CONVERT,

    //VR Type
    VMINT_B,
    VMINT_E,
    VMINT_S,
    VMINT_R,
    VBASE,
    VEND, //last index
    VLEN, //last index + 1
    VMV,

    //VI Type
    //TODO when passed a postive number grab N elements from the beginning.
    VMINT_BI,
    VMINT_EI,
    VMINT_SI,

    //MI Type
    READI,
    WRITEI,

    //MR Type
    //TODO if write holds a view, writing it traps
    READ,
    WRITE,

    //VMI Type
    READVI,
    WRITEVI,

    //VMR Type
    READV,
    WRITEV,

    //Branches
    //TODO Fetch must trap if the word at PC is not tagged INSTRUCTION. This applies to every
    //     fetch, including plain fall-through, not just jump targets.
    //TODO BT rs1, target: if rs1 is true, PC = target. rs1 must be BOOL, traps otherwise.
    BT,
    //TODO BF rs1, target: if rs1 is false, PC = target. rs1 must be BOOL, traps otherwise.
    BF,
    //TODO JMP target: PC = target, unconditionally.

    //Calls
    //TODO JAL rd, target: rd = PC + 1 as UINT (return address), then PC = target. Function call.
    JASI,
    //TODO JR rs1: PC = value in rs1 (must be UINT). Function return, also used for jump tables.
    JR,
    //TODO JALR rd, rs1: rd = PC + 1 as UINT, then PC = value in rs1 (must be UINT).
    //     Call through a function pointer. Compute PC + 1 before overwriting PC, in case
    //     rd and rs1 are the same register.
    JASR,
    JMPI,

    //System
    //TODO HALT: stop execution.
    HALT,
    //TODO TRAP imm: raise a trap with code imm. Fatal for now. Use BT/BF to skip over it for asserts.
    TRAP,
    //TODO (with interrupts) ERET: return from a trap handler, restoring PC and the status register
    //     that the hardware shadowed on trap entry. Also needs interrupt enable/disable.
    //ERET,
}

pub enum TypeGroup
{
    Fixed
    {
        frac: u32,
    },

    Integral
    {
        signed: bool,
        sat: bool,
    },

    Packed
    {
        signed: bool,
    },
    Bool,
    Free,
    Inert,
    Tag,
}
impl TryFrom<TypeLabel> for TypeGroup
{
    type Error = Error;
    fn try_from(value: TypeLabel) -> Result<TypeGroup>
    {
        use TypeGroup::*;
        use TypeLabel::*;
        let ret = match value
        {
            FREE => Free,
            UINT => Integral { signed: false, sat: true },
            UMOD => Integral { signed: false, sat: false },
            SINT => Integral { signed: true, sat: true },
            SMOD => Integral { signed: true, sat: false },
            UPACKED => Packed { signed: false },
            SPACKED => Packed { signed: true },
            BOOL => Bool,
            Q31_8 => Fixed { frac: 8 },
            Q23_16 => Fixed { frac: 16 },
            Q19_20 => Fixed { frac: 20 },
            Q15_24 => Fixed { frac: 24 },
            Q7_32 => Fixed { frac: 32 },
            INERT => Inert,
            TAG => Tag,
            VIEWB | VIEWBW | VIEWL => todo!("Views not done"),
            INSTRUCTION => bail!("Cannot convert instructions. Has no valid groups."),
        };
        Ok(ret)
    }
}

impl InstructionLabel
{
    fn get_arg_count_and_group(&self) -> (ArgCount, InstructionGroup)
    {
        use ArgCount::*;
        use InstructionGroup::*;
        use InstructionLabel::*;

        match self
        {
            // ZERO
            HALT | TRAP => (Zero, STYPE),

            // ONE ARG
            //Format is RD
            SMOD | SSAT => (One, QTYPE),
            //Format is RS1
            RESMOD | RESSAT => (One, QRTYPE),

            //Format is IMM
            JMPI => (One, JITYPE),
            //Format is RS1
            JR => (One, JTYPE),

            // TWO ARG
            //Format is RD, Imm
            JASI => (Two, JITYPE),
            //Format is RD, RS1
            JASR => (Two, JTYPE),
            //Format is RD, VS1
            VBASE | VEND | VLEN => (Two, VRTYPE),

            //Format is RVR
            VMV => (Two, RVRType),

            //RD RS1
            NOT | NEG | MV | TAGOF | CLZ => (Two, RTYPE),
            //RD IMM
            LI | LUI => (Two, ITYPE),
            //RS1 Imm
            BT | BF => (Two, BTYPE),

            // THREE ARG
            //Format is RD, RS1, RS2
            ADD | SUB | XOR | OR | AND | SHL | SHR | SLT | SEQ | MUL | MULH | EXTB | MAX | MIN | DIV | REM | SGT
            | TAGEQ => (Three, RTYPE),

            //Format is RD, RS1, Imm
            ADDI | SUBI | MULI | XORI | SEQI | ORI | ANDI | SHRI | SHLI | SLTI | SGTI | TAGEQI => (Three, ITYPE),
            CONVERT | EXTBI => (Three, ITYPE),
            //Format is VD, VS1, RS1
            VMINT_B | VMINT_E | VMINT_S => (Three, VMTYPE),
            //Format is VD, VS1, IMM
            VMINT_BI | VMINT_EI | VMINT_SI => (Three, VMITYPE),
            //Format is RD, VS1, IMM
            READI | WRITEI => (Three, MITYPE),
            //Format is RD, VS1, RS2
            READ | WRITE => (Three, MRTYPE),
            //Format is VD, VS1, RS2
            READV | WRITEV => (Three, VMRType),
            //Format is VD, VS1, Imm
            READVI | WRITEVI => (Three, VMEMIType),

            // Four-arg
            //Format is RD, RS1, RS2, RS3
            MAC | INSRTB | SEL => (Four, RTYPE),
            //Format is VD, VS1, RS1, RS2
            VMINT_R => (Four, VMTYPE),
            //There's no INSRTBI due to how complex and unique its encoding is.
        }
    }

    pub fn group(&self) -> InstructionGroup
    {
        self.get_arg_count_and_group().1
    }

    pub fn get_arg_count(&self) -> ArgCount
    {
        self.get_arg_count_and_group().0
    }

    pub fn itype_to_rtype_equivalent(&self) -> Result<InstructionLabel>
    {
        //Possibly very jank? Relies on every I type ending with an I.
        use InstructionLabel::*;

        ensure!(!matches!(self, LI | LUI | JASI | JMPI), "Cannot map {self} to an RTYPE! Invalid");

        let instruction = self
            .to_string()
            .strip_suffix("I")
            .with_context(|| format!("Could not convert {self} to an ITYPE, does not does not have an I suffix"))?
            .to_string();

        InstructionLabel::try_from(instruction.as_str())
            .with_context(|| format!("Could not map {instruction} to an RTYPE!"))

        // use InstructionLabel::*;
        // match self
        // {
        //     //todo add the views
        //     ADDI => Ok(ADD),
        //     SUBI => Ok(SUB),
        //     XORI => Ok(XOR),
        //     ORI => Ok(OR),
        //     ANDI => Ok(AND),
        //     SHRI => Ok(SHR),
        //     SHLI => Ok(SHL),
        //     SEQI => Ok(SEQ),
        //     SLTI => Ok(SLT),
        //     MULI => Ok(MUL),
        //     LOADI => Ok(LOAD),
        //     STOREI => Ok(STORE),
        //     TAGEQI => Ok(TAGEQ),
        //     SGT | ADD | TAGEQ | SMOD | SSAT | RESMOD | RESSAT | CLZ | SEL | TAGOF | BT | BF | JAS | JR | JASR
        //     | HALT | JMP | TRAP | SUB | XOR | OR | AND | NOT | SHL | SHR | SLT | SEQ | NEG | MUL | MULH | MAC | MV
        //     | MAX | MIN | EXTB | INSRTB | CONVERT | VMINT_B | VMINT_E | VMINT_S | VBASE | VEND | VLEN | VMINT_BI
        //     | VMINT_EI | VMINT_SI | LOAD | STORE | DIV | REM | LI | LUI =>
        //     {
        //         bail!("'{}' is not an I-type instruction to map from or has no mapping", <&str>::from(self));
        //     }
        //}
    }
}

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, IntoPrimitive, TryFromPrimitive, EnumIter)]
pub enum ArgCount
{
    Zero = 0,
    One = 1,
    Two = 2,
    Three = 3,
    Four = 4,
}
