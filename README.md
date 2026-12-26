# BROT

BROT is a custom 46 bit ISA inspired by RISC-V. Its intention is to bring the specificity and robustness of strongly typed software languages like Rust, Ada, and VHDL into hardware. This is a project done almost entirely for fun and for my own understanding, so nothing here is production grade (yet) or meant to be unique. While I wasn't aware of it while starting, having learned of it, CHERI is this project done for practical reasons. This is entirely non-practical in contrast because its semantics make it incompatible with every other software and language that currently exists.

With that out of the way the design intentions and features of BROT are as follows:

## Design Philosophy

The philosophy of BROT is the following principles

1.

## Semantics

### Types

To avoid type-related bugs, BROT does two things

1. All memory is word addressed only, you cannot access a subword through a memory operation.
2. All memory has an associated tag that describes the interpretation of the bits and/or can carry permissions.

Types can be broadly spilt into "system" types like instructions, and views (more on this later) and arithmetic types that you perform operations on. For example the signedness of an integer is carried with its type.

Types are stored in a 6 bit region next to the 40 bit word as follows:

| TAG | WORD |

### Views
