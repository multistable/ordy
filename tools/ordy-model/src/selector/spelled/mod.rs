// SPDX-License-Identifier: MIT OR Apache-2.0
//! The written form of a selector (section 8 of `docs/spec/selector.md`): `words.rs` what a text's words are, `read.rs` the selector that a text writes, `refused.rs` why a text writes none, and `canonical.rs` the one canonical form of a selector.

mod canonical;
mod read;
mod refused;
mod words;

#[cfg(test)]
mod tests;

pub use canonical::canonical;
pub use read::read;
pub use refused::{Place, Refused, Why};
