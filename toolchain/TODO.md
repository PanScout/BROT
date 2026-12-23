# TODO

- [x] Convert code to use anyhow.
- [x] Finish fixed point. Rounds on fractional part saturates on integer part. Pull out function
- [x] Implement status register for overflow and modular wrap
- [x] Convert instruction constructors to static methods.
- [x] Define encodings for MAC and packed instructions (trinary ) -> rs3 field just continues, no immediates for trinary
- [x] Packed accessors are trinary instructions, create separate flow.
- [x] Fixed packed immediates with spaces breaking operand spiltter.
- [x] Spilt immediate expansion into its own phase
- [x] Rewrite as a single binary wiring everthing together
- [x] Intergrate instructions as lower half of memory space fo Bvm VM
- [x] Fix process types to switch on operands entirely, no option desstructing hackery
- [x] Convert conversion functions to TryFrom and From
- [x] Accept functions/Closures for packed stuff
- [x] Multi-base immediate for packed.
- [ ] Finish all ALU ops
- [ ] Do intergration test String -> Execution.

## PHASE 1 - V0

- [ ] Fully specified ISA
- [ ] Fully working assembler for single file input and output
- [ ] Fully Working Emulator
- [ ] Multi-cycle VHDL core

# New Instructions

JAS

BT RS1, IMM
