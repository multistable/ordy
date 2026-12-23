// SPDX-License-Identifier: MIT OR Apache-2.0
//! The change that a check or a selection is asked of: its head, its base, and whether it edits a file (section 2 and 4.3 of `docs/spec/check.md`).
//!
//! [`answer`] holds the base and the refusals in the engine's own words;
//! [`resolved`] finds the head's commit and the base's; and [`edited`]
//! says whether a file that both sides hold is edited.

mod answer;
mod edited;
mod resolved;

pub use answer::{BaseAsked, Side, Unresolved};
pub(crate) use answer::{refused, unbuilt};
pub(crate) use edited::edited;
pub(crate) use resolved::{Resolved, resolved};
