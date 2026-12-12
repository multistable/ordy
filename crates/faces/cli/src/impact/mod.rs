// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `impact`: which tests a change owes, with why, and the files of its decision where `--out` asks for them, as `docs/spec/impact.md` states it.

mod leaf;
mod out;
mod run;

#[cfg(test)]
mod tests;

pub use leaf::command;
