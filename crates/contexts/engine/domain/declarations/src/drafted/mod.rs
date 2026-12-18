// SPDX-License-Identifier: MIT OR Apache-2.0
//! A draft as a configuration declares it: `written.rs` writes the document of its units, and `held.rs` holds that a check keeps every rule that they make (section 3 of `docs/spec/init.md`).

mod held;
mod written;

#[cfg(test)]
mod tests;

pub use held::held;
pub use written::drafted;
