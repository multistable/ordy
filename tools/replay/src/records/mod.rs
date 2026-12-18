// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file of records, the engine's answers, read into the comparer's one form, each name of a fingerprint read as the module that it names under the codebase's roots.

mod module;
mod read;

#[cfg(test)]
mod tests;

pub use module::{Roots, TOP, is_file, module};
pub use read::read;
pub(crate) use read::{answered, cut};
