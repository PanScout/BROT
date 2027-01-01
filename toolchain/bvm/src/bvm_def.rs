use arbitrary_int::u5;
use isa::{
    Reg, View,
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
    viewr: [View; NUM_OF_VR],
    mem: Vec<Word>,
    pub(crate) highest_code_addr: usize,
}

impl BvmState
{
    pub fn new(mem_size: usize) -> BvmState
    {
        let mem: Vec<Word> = vec![Word::default(); mem_size];
        let writeable = true;
        let root_view = View::new_from_u64(0, mem_size.try_into().unwrap(), writeable);
        let mut vm = Self {
            pc: Default::default(),
            status: StatusReg::default(),
            gpr: Default::default(),
            viewr: Default::default(),
            highest_code_addr: usize::default(),
            mem,
        };
        vm.viewr[0] = root_view;
        vm
    }

    pub fn write_gpr(&mut self, val: Word, idx: Reg)
    {
        self.gpr[idx.0.value() as usize] = val;
    }

    #[must_use]
    pub fn read_gpr(&self, idx: Reg) -> Word
    {
        self.gpr[idx.0.value() as usize]
    }

    pub fn get_instruction(&self) -> Result<Word>
    {
        ensure!(self.pc < ROM_SIZE, "PC out of bounds for ROM");
        let ret = self.mem[self.pc];
        ensure!(ret.tag == TypeLabel::INSTRUCTION, "Extracted a non-Instruction from ROM, got {} at address {}", ret.tag, self.pc);
        Ok(ret)
    }

    pub fn clear_code(&mut self)
    {
        self.mem[ROM_RANGE].iter_mut().for_each(|w| *w = Word::default());
    }

    pub fn insert_code(&mut self, code: Vec<Word>) -> Result<()>
    {
        ensure!(!self.mem[ROM_RANGE].iter().any(|w| w.tag == TypeLabel::INSTRUCTION), "VM already includes some code in ROM. Please clear first");
        ensure!(code.len() <= ROM_SIZE, "Code cannot fit into VM's ROM, max number of words is {ROM_SIZE} got {}", code.len());
        self.highest_code_addr = code.len();
        for (i, w) in code.into_iter().enumerate()
        {
            self.mem[i] = w;
        }
        Ok(())
    }

    pub fn print_status(&self, trace_string: &mut String) -> Result<()>
    {
        use std::fmt::Write;
        const BORDER: &str = concat!("================", "================", "================", "================", "================", "================",);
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
                FREE | UINT | TAG | SINT | UMOD | SMOD | UPACKED | SPACKED | BOOL | VIEWB | VIEWBW | VIEWL | INSTRUCTION | INERT => None,
            }
        }

        fn format_value(w: &Word) -> String
        {
            let width = DATA_FIELD.width();
            let shift = 64 - width;
            let sext = |r: u64| ((r << shift) as i64) >> shift;
            use isa::TypeLabel::*;
            match w.tag
            {
                TypeLabel::UPACKED =>
                {
                    let v_string: Vec<String> = w.as_upacked_array().iter().map(|i| i.to_string()).collect();
                    format!("[{}]", v_string.join(","))
                }
                TypeLabel::SPACKED =>
                {
                    let v_string: Vec<String> = w.as_spacked_array().iter().map(|i| i.to_string()).collect();
                    format!("[{}]", v_string.join(","))
                }
                t if FIXED_TYPES.contains(&t) =>
                {
                    let n = frac_bits(t).expect("FIXED_TYPES and frac_bits out of sync");
                    (sext(w.data.value()) as f64 / (1u64 << n) as f64).to_string()
                }
                t if SIGNED_ARIMETHIC_TYPES.contains(&t) => sext(w.to_u64()).to_string(),
                FREE | UINT | SINT | UMOD | SMOD | BOOL | Q31_8 | Q23_16 | Q19_20 | Q15_24 | Q7_32 | VIEWB | VIEWBW | VIEWL | INSTRUCTION | INERT =>
                {
                    w.data.value().to_string()
                }
                tag => tag.to_string(),
            }
        }
        writeln!(trace_string, "\n\n")?;
        writeln!(trace_string, "{BORDER}")?;
        writeln!(trace_string, "‖ PC: {:>20} ‖ SAT: {} WRAP: {} ‖", self.pc, self.status.sat as u8, self.status.wrap as u8)?;
        writeln!(trace_string, "{BORDER}")?;
        for i in 0..=MAX_GPR_INDEX
        {
            let w = self.read_gpr(Reg(u5::new(u8::try_from(i)?)));
            let raw = u64::from(w.get_data()) & MASK_40;
            writeln!(trace_string, "‖ GPR {:2}: {:>8} {:046b} | {:>26} ‖", i, <&str>::from(w.tag), raw, format_value(&w))?;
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
        let writeable = true;
        let root_view = View::new_from_u64(0, MEM_SIZE.try_into().unwrap(), writeable);
        let mut vm = Self {
            pc: Default::default(),
            status: StatusReg::default(),
            gpr: Default::default(),
            viewr: Default::default(),
            highest_code_addr: usize::default(),
            mem,
        };
        vm.viewr[0] = root_view;
        vm
    }
}
