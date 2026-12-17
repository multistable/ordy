// SPDX-License-Identifier: MIT OR Apache-2.0
//! The chain that proves an answer, its hops and its strength, and what a question reaches with how surely (3.11 to 3.18 of `docs/spec/graph.md`, sections 2 and 3 of `docs/spec/questions.md`).
//!
//! `chain.rs` holds the [`witness`] from one set to another: the chain on
//! the certain graph followed, and else on the possible one, each hop the
//! first of the edges that join its two nodes; `reached.rs` what a
//! question's reach or dependents holds, each member with its
//! [`Certainty`](crate::Certainty).

mod chain;
mod reached;

#[cfg(test)]
mod tests;

pub(crate) use chain::hops;
#[cfg(test)]
pub(crate) use chain::{Asked, witness_by};
pub use chain::{Hop, Witness, shown, witness};
pub use reached::{Reached, Way, reached};
