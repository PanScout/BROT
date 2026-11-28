pub mod constants;
#[cfg(test)]
mod tests;
pub mod types;
pub mod utils;

use num_enum::TryFromPrimitive;

use arbitrary_int::{i40, traits::Integer, u5, u18, u23, u40};

pub use strum::IntoEnumIterator;

use constants::*;
use utils::*;
