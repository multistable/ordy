// SPDX-License-Identifier: MIT OR Apache-2.0
//! The change that a check or a selection is asked of: its head and its base (section 2 of `docs/spec/check.md`).
//!
//! [`answer`] holds the base and the refusals in the engine's own words,
//! and [`resolved`] finds the head's commit and the base's.

mod answer;
mod resolved;

pub use answer::{BaseAsked, Side, Unresolved};
pub(crate) use answer::{refused, unbuilt};
pub(crate) use resolved::{Resolved, resolved};
