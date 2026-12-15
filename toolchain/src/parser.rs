use std::range::Range;

use crate::BvmArgs;
use anyhow::{Result, anyhow, bail, ensure};

pub(crate) fn bvm_args_parse(mut args: Vec<String>, compile_and_go_flag: bool) -> Result<BvmArgs>
{
    args.remove(0);
    args.reverse();
    let mut arg_struct = BvmArgs::default();

    while let Some(word) = args.pop()
    {
        match word.as_str()
        {
            "-r" =>
            {
                let Some(pc_range) = args.pop()
                else
                {
                    bail!("Couldn't parse range, is missing.");
                };

                let Some((start, end)) = pc_range.split_once("..")
                else
                {
                    bail!("Provided range does not include '..' got '{pc_range}.\nSynatx is START..END.");
                };

                let Ok(start) = start.parse::<usize>()
                else
                {
                    bail!("Couldn't parse start range on index got {start}.");
                };

                let Ok(end) = end.parse::<usize>()
                else
                {
                    bail!("Couldn't parse end range on index got {end}.");
                };

                ensure!(start >= end, "Start is less than end! This is invalid got a range of '{start}..{end}'");

                arg_struct.pc_range = Range::from(start..end);
            }
            "-t" =>
            {
                let Some(trace_name) = args.pop()
                else
                {
                    bail!("Couldn't parse trace name! Doesn't exist");
                };

                ensure!(
                    trace_name.to_ascii_lowercase().ends_with(".txt"),
                    "Trace file must be a text file for now. End it with .txt"
                );
                arg_struct.trace_file_name = Some(trace_name);
            }
            others =>
            {
                if others.to_ascii_lowercase().ends_with(".bvm")
                    || (others.to_ascii_lowercase().ends_with(".basm") && compile_and_go_flag)
                {
                    arg_struct.input_file = others.into();
                }
                else
                {
                    if compile_and_go_flag
                    {
                        bail!(
                            "Invalid flag or file not ending in '.basm' found in compile and go invocation: '{others}'"
                        );
                    }
                    bail!("Invalid flag or file not ending in '.bvm' found in run invocation: '{others}'");
                }
            }
        }
    }

    ensure!(!arg_struct.input_file.is_empty(), "No input file found!");
    Ok(arg_struct)
}
pub(crate) fn asm_invocation_parse(mut args: Vec<String>) -> Result<crate::BasmArgs>
{
    let mut arg_struct = crate::BasmArgs::default();
    args.remove(0);
    args.reverse();
    while let Some(word) = args.pop()
    {
        match word.as_str()
        {
            "-c" => arg_struct.output_encoding = isa::EncodingType::HexC,
            "-o" =>
            {
                let output_file_name = args.pop().ok_or_else(|| anyhow!("No output file name provided with -o!"))?;
                arg_struct.output_file = output_file_name;
            }
            others =>
            {
                if others.to_ascii_lowercase().ends_with(".basm")
                {
                    arg_struct.input_file = others.into();
                }
                else
                {
                    bail!("Invalid flag or file not ending in '.basm' found in compile and go invocation: '{others}'");
                }
            }
        }
    }
    Ok(arg_struct)
}
