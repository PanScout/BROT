#![deny(clippy::wildcard_enum_match_arm)]
#[cfg(test)]
mod test_cases;

mod string_handling;

pub use string_handling::*;

mod assemble;
pub use assemble::*;
