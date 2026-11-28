use std::fmt::Write;

use arbitrary_int::u5;
use isa::{
    constants::*,
    types::{TypeLabel, Word},
};
use strum::*;

use anyhow::{Result, ensure};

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

#[derive(Debug, Clone)]
pub struct BvmState
{
    pub pc: usize,
    pub status: StatusReg,
    gpr: [Word; MAX_GPR_VAL + 1],
    pr: [(Word, Word); 13],
    mem: Vec<Word>,
}

impl BvmState
{
    pub fn write_gpr(&mut self, val: Word, idx: u5) -> Result<()>
    {
        self.gpr[idx.value() as usize] = val;
        Ok(())
    }

    pub fn read_gpr(&self, idx: u5) -> Result<Word>
    {
        Ok(self.gpr[idx.value() as usize])
    }

    pub fn print_status(&self, logfile: &mut impl std::io::Write) -> Result<()>
    {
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
                _ => None,
            }
        }

        fn format_value(tag: TypeLabel, raw: u64) -> String
        {
            let width = (DATA_FIELD.hi() - DATA_FIELD.low() + 1) as u32; // 40
            let lanes = width / 8; // 5
            let shift = 64 - width;
            let sext = |r: u64| ((r << shift) as i64) >> shift;

            match tag
            {
                TypeLabel::UPACKED =>
                {
                    let v: Vec<String> = (0..lanes).map(|i| ((raw >> (8 * i)) as u8).to_string()).collect();
                    format!("[{}]", v.join(","))
                }
                TypeLabel::SPACKED =>
                {
                    let v: Vec<String> = (0..lanes).map(|i| ((raw >> (8 * i)) as u8 as i8).to_string()).collect();
                    format!("[{}]", v.join(","))
                }
                t if FIXED_TYPES.contains(&t) =>
                {
                    let n = frac_bits(t).expect("FIXED_TYPES and frac_bits out of sync");
                    (sext(raw) as f64 / (1u64 << n) as f64).to_string()
                }
                t if SIGNED_ARIMETHIC_TYPES.contains(&t) => sext(raw).to_string(),
                _ => raw.to_string(),
            }
        }

        let border = "=".repeat(96);
        writeln!(logfile, "{border}")?;
        writeln!(logfile, "‖ PC: {:>20} ‖ SAT: {} WRAP: {} ‖", self.pc, self.status.sat as u8, self.status.wrap as u8)?;
        writeln!(logfile, "{border}")?;
        for i in 0..=MAX_GPR_VAL
        {
            let w = self.read_gpr(u5::new(i as u8))?;
            let raw = u64::from(w.get_data()) & MASK_40;
            writeln!(
                logfile,
                "‖ GPR {:2}: {:>8} {:046b} | {:>26} ‖",
                i,
                <&str>::from(w.tag),
                raw,
                format_value(w.tag, raw)
            )?;
        }
        writeln!(logfile, "{border}\n")?;
        Ok(())
    }
}

impl Default for BvmState
{
    fn default() -> Self
    {
        let mem: Vec<Word> = Vec::with_capacity(65_536);
        Self {
            pc: Default::default(),
            status: Default::default(),
            gpr: Default::default(),
            pr: Default::default(),
            mem,
        }
    }
}
