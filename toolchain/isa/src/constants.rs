use std::ops::{Range, RangeInclusive};

use arbitrary_int::u40;

use crate::types::{ImmTypeLabel, InstructionLabel, TypeLabel};

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct BitRange
{
    hi: u8,
    low: u8,
}

impl BitRange
{
    pub const fn new(hi: u8, low: u8) -> BitRange
    {
        assert!(hi >= low, "Creating a backwards bit range!");
        assert!(hi < 46, "High range too high!");
        BitRange { hi, low }
    }

    pub const fn low(&self) -> u8
    {
        self.low
    }

    pub const fn hi(&self) -> u8
    {
        self.hi
    }

    pub const fn width(&self) -> u64
    {
        (self.hi - self.low + 1) as u64
    }

    pub const fn mask(&self) -> u64
    {
        (1u64 << self.width()) - 1
    }
}
pub const COMMENT_STR: &str = r"//";
pub const NUM_OF_GPR: usize = 32;
pub const NUM_OF_VR: usize = 16;
pub const MAX_GPR_INDEX: usize = NUM_OF_GPR - 1;

pub const WORD_FIELD: BitRange = BitRange::new(45, 0);
pub const TAG_FIELD: BitRange = BitRange::new(45, 40);
pub const OPCODE_FIELD: BitRange = BitRange::new(39, 32);
pub const RD_FIELD: BitRange = BitRange::new(31, 27);
pub const RS1_FIELD: BitRange = BitRange::new(26, 22);
pub const RS2_FIELD: BitRange = BitRange::new(21, 17);
pub const CONVERT_TARGET_TYPE_FIELD: BitRange = RS2_FIELD;
pub const RS3_FIELD: BitRange = BitRange::new(16, 12);

pub const SHORT_IMM_VAL_FIELD: BitRange = BitRange::new(17, 0);
pub const SHORT_IMM_TAG_FIELD: BitRange = BitRange::new(21, 18);
pub const SHORT_IMM_FIELD: BitRange = BitRange::new(21, 0);

pub const LONG_IMM_VAL_FIELD: BitRange = BitRange::new(22, 0);
pub const LONG_IMM_TAG_FIELD: BitRange = BitRange::new(26, 23);
pub const LONG_IMM_FIELD: BitRange = BitRange::new(26, 0);

pub const DATA_FIELD: BitRange = BitRange::new(39, 0);

pub const MEM_SIZE: usize = 1 << 16;
pub const ROM_SIZE: usize = MEM_SIZE / 4;
pub const ROM_RANGE: Range<usize> = 0usize..ROM_SIZE;
const _: () = assert!(ROM_SIZE < MEM_SIZE);

pub const MASK_46: u64 = WORD_FIELD.mask();
pub const MASK_40: u64 = DATA_FIELD.mask();
pub const LONG_IMM_MASK23: u64 = LONG_IMM_VAL_FIELD.mask();

pub const U8_RANGE: RangeInclusive<u64> = (u8::MIN as u64)..=(u8::MAX as u64);
pub const I8_RANGE: RangeInclusive<i64> = (i8::MIN as i64)..=(i8::MAX as i64);

pub const UNSIGNED_SHORT_RANGE: RangeInclusive<u64> = 0..=((1u64 << 18) - 1);
pub const UNSIGNED_LONG_RANGE: RangeInclusive<u64> = 0..=((1u64 << 23) - 1);
pub const UNSIGNED_FULL_RANGE: RangeInclusive<u64> = 0..=(1u64 << 40) - 1;
pub const UNSIGNED_LUI_RANGE: RangeInclusive<u64> = 0..=((1u64 << 17) - 1);

pub const SIGNED_SHORT_RANGE: RangeInclusive<i64> = -(1i64 << 17)..=((1i64 << 17) - 1);
pub const SIGNED_LONG_RANGE: RangeInclusive<i64> = -(1i64 << 22)..=((1i64 << 22) - 1);
pub const SIGNED_FULL_RANGE: RangeInclusive<i64> = -(1i64 << 39)..=((1i64 << 39) - 1);
pub const SIGNED_LUI_RANGE: RangeInclusive<i64> = -(1i64 << 16)..=((1i64 << 16) - 1);

pub const PACKED_LANES: u64 = 5;

pub const VALID_OP_COUNTS: [usize; 5] = [0, 1, 2, 3, 4];
pub const MAX_OP_COUNT: usize = *VALID_OP_COUNTS.last().unwrap();

pub const ZERO: u40 = u40::new(0);
pub const ONE: u40 = u40::new(1);

pub const ARIMETHIC_TYPES_IMM: [ImmTypeLabel; 11] = {
    use ImmTypeLabel::*;
    [UINT, SINT, UMOD, SMOD, UPACKED, SPACKED, Q31_8, Q23_16, Q19_20, Q15_24, Q7_32]
};

pub const ARIMETHIC_TYPES: [TypeLabel; 11] = {
    use TypeLabel::*;
    [UINT, SINT, UMOD, SMOD, UPACKED, SPACKED, Q31_8, Q23_16, Q19_20, Q15_24, Q7_32]
};

pub const INTEGRAL_TYPES: [TypeLabel; 4] = {
    use TypeLabel::*;
    [UINT, SINT, UMOD, SMOD]
};

pub const FIXED_TYPES: [TypeLabel; 5] = {
    use TypeLabel::*;
    [Q31_8, Q23_16, Q19_20, Q15_24, Q7_32]
};

pub const PACKED_TYPES: [TypeLabel; 2] = {
    use TypeLabel::*;
    [UPACKED, SPACKED]
};

pub const SIGNED_ARIMETHIC_TYPES_IMM: [ImmTypeLabel; 7] = {
    use ImmTypeLabel::*;
    [SINT, SMOD, Q31_8, Q23_16, Q19_20, Q15_24, Q7_32]
};

pub const SIGNED_ARIMETHIC_TYPES: [TypeLabel; 7] = {
    use TypeLabel::*;
    [SINT, SMOD, Q31_8, Q23_16, Q15_24, Q19_20, Q7_32]
};

pub const UNSIGNED_ARIMETHIC_TYPES_IMM: [ImmTypeLabel; 3] = {
    use ImmTypeLabel::*;
    [UINT, UMOD, UPACKED]
};

pub const UNSIGNED_ARIMETHIC_TYPES: [TypeLabel; 3] = {
    use TypeLabel::*;
    [UINT, UMOD, UPACKED]
};

pub const REGISTER_LOAD_OPS: [InstructionLabel; 3] = {
    use InstructionLabel::*;
    [MV, LI, LUI]
};
//Instructions that cannot be spilt into a pair, and cannot store a short immediate
pub const LONG_IMM_INSTRUCTIONS: [InstructionLabel; 4] = {
    use InstructionLabel::*;
    [BT, BF, JASI, JMPI]
};
