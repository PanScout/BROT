#[cfg(test)]
mod tests;

pub mod constants;
pub use constants::*;
pub mod types;
pub use types::*;

pub mod bits;
pub mod utils;

use arbitrary_int::{i40, traits::Integer, u5, u18, u23, u40};

pub use strum::IntoEnumIterator;
