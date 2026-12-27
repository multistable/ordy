// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the leaves `why`, `reach`, `dependents` and `query` share: how a leaf is declared, how its words and options become the question, and what it returns with the next actions made from what the application found.
//!
//! `leaf.rs` holds the declaration, `args.rs` the question read from the
//! command line, `run.rs` the answer, `next.rs` the next actions and `word.rs` the words they are written in.

mod args;
mod leaf;
mod next;
mod run;
pub(crate) mod word;

#[cfg(test)]
mod tests;

pub(crate) use leaf::{Declared, Of, command};
pub(crate) use next::nearest;
