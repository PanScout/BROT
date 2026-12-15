use arbitrary_int::u5;
use isa::{
    constants::*,
    types::{TypeLabel, Word},
};
use strum::*;

use std::fmt::Write;

use anyhow::Result;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Display, IntoStaticStr)]
pub enum BvmFlags
{
    Saturated(bool),
    ModularWrap(bool),
    Null(),
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StatusReg
{
    pub sat: bool,
    pub wrap: bool,
}
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct BvmState
{
    pub pc: usize,
    pub status: StatusReg,
    gpr: [Word; NUM_OF_GPR],
    viewr: [(Word, Word); 16],
    mem: Vec<Word>,
}

impl BvmState
{
    pub fn write_gpr(&mut self, val: Word, idx: u5)
    {
        self.gpr[idx.value() as usize] = val;
    }

    pub fn read_gpr(&self, idx: u5) -> Word
    {
        self.gpr[idx.value() as usize]
    }

    pub fn print_status(&self, trace_string: &mut String) -> Result<()>
    {
        const BORDER: &str = concat!(
            "================",
            "================",
            "================",
            "================",
            "================",
            "================",
        );
        const _: () = assert!(BORDER.len() == 96);

        fn frac_bits(tag: TypeLabel) -> Option<u32>
        {
            use TypeLabel::*;
            match tag
            {
                Q31_8 => Some(8),
                Q23_16 => Some(16),
                Q19_20 => Some(20),
                Q15_24 => Some(24),
                Q7_32 => Some(32),
                FREE | UINT | SINT | UMOD | SMOD | UPACKED | SPACKED | BOOL | VIEWB | VIEWBW | VIEWL | INSTRUCTION
                | INERT => None,
            }
        }

        fn format_value(tag: TypeLabel, raw: u64) -> String
        {
            const PACKED_LANES: u64 = 4;
            let width = DATA_FIELD.width();
            let shift = 64 - width;
            let sext = |r: u64| ((r << shift) as i64) >> shift;
            use isa::TypeLabel::*;
            match tag
            {
                TypeLabel::UPACKED =>
                {
                    let v: Vec<String> = (0..=PACKED_LANES).map(|i| ((raw >> (8 * i)) as u8).to_string()).collect();
                    format!("[{}]", v.join(","))
                }
                TypeLabel::SPACKED =>
                {
                    let v: Vec<String> =
                        (0..=PACKED_LANES).map(|i| ((raw >> (8 * i)) as u8 as i8).to_string()).collect();
                    format!("[{}]", v.join(","))
                }
                t if FIXED_TYPES.contains(&t) =>
                {
                    let n = frac_bits(t).expect("FIXED_TYPES and frac_bits out of sync");
                    (sext(raw) as f64 / (1u64 << n) as f64).to_string()
                }
                t if SIGNED_ARIMETHIC_TYPES.contains(&t) => sext(raw).to_string(),
                FREE | UINT | SINT | UMOD | SMOD | BOOL | Q31_8 | Q23_16 | Q19_20 | Q15_24 | Q7_32 | VIEWB | VIEWBW
                | VIEWL | INSTRUCTION | INERT => raw.to_string(),
            }
        }
        writeln!(trace_string, "\n\n")?;
        writeln!(trace_string, "{BORDER}")?;
        writeln!(
            trace_string,
            "‖ PC: {:>20} ‖ SAT: {} WRAP: {} ‖",
            self.pc, self.status.sat as u8, self.status.wrap as u8
        )?;
        writeln!(trace_string, "{BORDER}")?;
        for i in 0..=MAX_GPR_INDEX
        {
            let w = self.read_gpr(u5::new(i as u8));
            let raw = u64::from(w.get_data()) & MASK_40;
            writeln!(
                trace_string,
                "‖ GPR {:2}: {:>8} {:046b} | {:>26} ‖",
                i,
                <&str>::from(w.tag),
                raw,
                format_value(w.tag, raw)
            )?;
        }
        writeln!(trace_string, "{BORDER}\n")?;
        Ok(())
    }
}

impl Default for BvmState
{
    fn default() -> Self
    {
        let mem: Vec<Word> = Vec::with_capacity(MEM_SIZE);
        Self {
            pc: Default::default(),
            status: Default::default(),
            gpr: Default::default(),
            viewr: Default::default(),
            mem,
        }
    }
}
