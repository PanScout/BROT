use anyhow::{Context, Error, Result, bail, ensure};
use num_enum::{IntoPrimitive, TryFromPrimitive};
use strum::{EnumCount, EnumIter, EnumString, IntoStaticStr};

#[repr(u64)]
#[derive(
    Debug, PartialEq, PartialOrd, Eq, Clone, Copy, strum::Display, IntoPrimitive, TryFromPrimitive, EnumString, IntoStaticStr, EnumCount, Default, Hash,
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
            FREE | UINT | SINT | UMOD | SMOD | TAG | UPACKED | SPACKED | BOOL | VIEWB | VIEWBW | VIEWL | INSTRUCTION | INERT =>
            {
                panic!("Calling get-fixed_frac on fixed type: '{self}'")
            }
        }
    }
}

#[repr(u64)]
#[derive(Debug, PartialEq, strum::Display, Eq, Clone, Copy, IntoPrimitive, TryFromPrimitive, EnumString, IntoStaticStr, EnumIter)]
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

    pub fn is_signed(&self) -> bool
    {
        match self
        {
            ImmTypeLabel::UINT => false,
            ImmTypeLabel::UMOD => false,
            ImmTypeLabel::UPACKED => false,
            ImmTypeLabel::BOOL => false,
            ImmTypeLabel::SINT => true,
            ImmTypeLabel::SMOD => true,
            ImmTypeLabel::Q31_8 => true,
            ImmTypeLabel::Q23_16 => true,
            ImmTypeLabel::Q19_20 => true,
            ImmTypeLabel::Q15_24 => true,
            ImmTypeLabel::Q7_32 => true,
            ImmTypeLabel::SPACKED => true,
            ImmTypeLabel::TAG => false,
        }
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
            TypeLabel::FREE | TypeLabel::VIEWBW | TypeLabel::INSTRUCTION | TypeLabel::VIEWL | TypeLabel::VIEWB | TypeLabel::INERT =>
            {
                bail!("{label:?} is not a valid immediate type")
            }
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
