// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests that a change owes, of `docs/spec/impact.md`: its starts, what reaches them by a whole walk of each graph, and the chain of each test.
//!
//! `change.rs` holds a [`Change`], the graph of a base and the graph of a
//! head with the files that the change touches and those that may load any
//! file, and reads its starts; `owed.rs` each test that it owes, with its
//! [`Reason`], from two whole walks, one on each graph, and the files that
//! no test reaches.

mod change;
mod owed;

#[cfg(test)]
mod tests;

pub use change::{Change, test_module};
pub use owed::{Chain, End, Reason, owed, untested};
