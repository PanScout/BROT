# TODO
- [x] Convert code to use anyhow.
- [x] Finish fixed point. Rounds on fractional part saturates on integer part. Pull out function
- [x] Implement status register for overflow and modular wrap
- [X] Convert instruction constructors to static methods. 
- [X] Define encodings for MAC and packed instructions (trinary ) -> rs3 field just continues, no immediates for trinary
- [X] Packed accessors are trinary instructions, create separate flow.
- [X] Fixed packed immediates with spaces breaking operand spiltter. 
- [X] Spilt immediate expansion into its own phase
- [ ] Do intergration test String -> Execution. 
- [ ] Rewrite as a single binary wiring everthing together
- [ ] Add check that any R/I type that uses r0 as rd
- [  ] Finish all ALU ops
- [  ] Multi-base immediate for packed.




## PHASE 1 - V0
- [ ] Fully specified ISA 
- [ ] Fully working assembler for single file input and output
- [ ] Fully Working Emulator 
- [ ] Multi-cycle VHDL core
