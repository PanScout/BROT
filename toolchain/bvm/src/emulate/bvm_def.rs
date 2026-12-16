use std::cmp::min;

use arbitrary_int::u5;
use isa::{
    constants::*,
    types::{TypeLabel, Word},
};
use strum::*;

use anyhow::{Context, Result, ensure};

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
    highest_code_addr: usize,
}

impl BvmState
{
    pub fn write_gpr(&mut self, val: Word, idx: u5)
    {
        self.gpr[idx.value() as usize] = val;
    }

    #[must_use]
    pub fn read_gpr(&self, idx: u5) -> Word
    {
        self.gpr[idx.value() as usize]
    }

    pub fn get_instruction(&self) -> Result<Word>
    {
        ensure!(self.pc < ROM_SIZE, "PC out of bounds for ROM");
        let ret = self.mem[self.pc];
        ensure!(
            ret.tag == TypeLabel::INSTRUCTION,
            "Extracted a non-Instruction from ROM, got {} at address {}",
            ret.tag,
            self.pc
        );
        Ok(ret)
    }

    pub fn clear_code(&mut self)
    {
        self.mem[ROM_RANGE].iter_mut().for_each(|w| *w = Word::default());
    }

    pub fn insert_code(&mut self, code: Vec<Word>) -> Result<()>
    {
        const {
            assert!(ROM_SIZE < MEM_SIZE);
        }

        ensure!(
            !self.mem[ROM_RANGE].iter().any(|w| w.tag == TypeLabel::INSTRUCTION),
            "VM already includes some code in ROM. Please clear first"
        );
        ensure!(
            code.len() <= ROM_SIZE,
            "Code cannot fit into VM's ROM, max number of words is {ROM_SIZE} got {}",
            code.len()
        );
        self.highest_code_addr = code.len();
        for (i, w) in code.iter().enumerate()
        {
            self.mem[i] = *w;
        }
        Ok(())
    }
    pub fn step(&mut self) -> Result<()>
    {
        use crate::emulate::*;
        use isa::types::labels::InstructionGroup::*;
        let token = self
            .get_instruction()
            .with_context(|| format!("Couldn't step function at PC:{}, got an invalid instruction", self.pc))?
            .disassemble()
            .with_context(|| format!("Couldn't disassemble instruction at PC:{}", self.pc))?;

        match token.group
        {
            RTYPE => self.process_r_type(&token)?,
            ITYPE => self.process_i_type(&token)?,
            VRTYPE => self.process_vr_type(&token)?,
            VITYPE => self.process_vi_type(&token)?,
            STYPE => todo!(),
            BTYPE => todo!(),
            UTYPE => todo!(),
            JTYPE => todo!(),
            CTYPE => todo!(),
            LTYPE => todo!(),
            PTYPE => todo!(),
            QTYPE => todo!(),
            MITYPE => todo!(),
            MRTYPE => todo!(),
        }
        self.pc += 1;
        Ok(())
    }

    pub fn execute_code(
        &mut self,
        print_range: std::range::Range<usize>,
        trace_file_name: &Option<String>,
    ) -> Result<()>
    {
        let mut trace_buf = String::with_capacity(3600);
        let trace_flag: bool = trace_file_name.is_some();

        while self.pc < min(ROM_SIZE, self.highest_code_addr)
        {
            if trace_flag && print_range.contains(&self.pc)
            {
                self.print_status(&mut trace_buf)
                    .with_context(|| format!("Issue printing status at PC:{}", self.pc))?;
            }
            self.step().with_context(|| format!("VM faulted at step {}", self.pc))?;
        }

        if trace_flag && print_range.contains(&self.pc)
        {
            self.print_status(&mut trace_buf).with_context(|| format!("Issue printing status at PC:{}", self.pc))?;
        }

        if let Some(trace_path) = trace_file_name
        {
            std::fs::write(trace_path, trace_buf)
                .with_context(|| format!("Issue writing trace to path {trace_path}"))?;
        }
        Ok(())
    }

    pub fn print_status(&self, trace_string: &mut String) -> Result<()>
    {
        use std::fmt::Write;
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
            let w = self.read_gpr(u5::new(u8::try_from(i)?));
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
        let mem: Vec<Word> = vec![Word::default(); MEM_SIZE];
        Self {
            pc: Default::default(),
            status: StatusReg::default(),
            gpr: Default::default(),
            viewr: Default::default(),
            highest_code_addr: usize::default(),
            mem,
        }
    }
}
