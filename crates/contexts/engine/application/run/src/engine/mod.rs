// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine as a run asks it: what answers a question in the engine's own words.
//!
//! `port.rs` holds the trait, `asked.rs` what a question is asked of and
//! why one has no answer, `building.rs` the engine that builds the graph
//! asked from the outside, `asking.rs` the graph that it answers a question of, `frozen.rs` the codebase as read linked and
//! frozen, `contracts.rs` the file of import-linter's contracts that it reads, `migrating.rs` the files that their migration writes and, beneath it, the configuration of a draft, `freezing.rs` the flat file that a folder's declarations freeze to, `judging.rs` and `impacting.rs` what it answers of a change, `declaring.rs` what it judges a change on in place of a tree's declarations, and `memory.rs` the engine in memory, which
//! stands for the engine in tests.

mod asked;
mod asking;
mod building;
mod contracts;
mod declaring;
mod freezing;
mod frozen;
mod heads;
mod impacting;
mod judging;
mod memory;
mod migrating;
mod port;
mod scoped;

#[cfg(test)]
mod tests;

pub use crate::question::Unanswered;
pub use asked::Asked;
pub use building::{Building, NoRecordings, Outside};
#[cfg(test)]
pub(crate) use heads::{seen_heads, written_heads};
pub use memory::InMemory;
pub use port::Engine;
