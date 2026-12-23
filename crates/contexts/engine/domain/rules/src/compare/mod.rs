// SPDX-License-Identifier: MIT OR Apache-2.0
//! Two graphs compared under the head's rules: each breach of the head new or owed, the base's breaches that the head pays, and the cause of each new breach (section 7 of `docs/spec/rules.md`).
//!
//! `states.rs` gives each breach of the head its state and lists the
//! breaches paid; `cause.rs` reads the cause of a new breach on the base,
//! through the alignment of the two graphs, and whether the base holds a
//! straight hop of an owed one.

mod cause;
mod states;

#[cfg(test)]
mod tests;

pub(crate) use cause::{Causes, Read};
pub(crate) use states::{Across, Certainties};
pub use states::{Compared, State, Stated, compare};
