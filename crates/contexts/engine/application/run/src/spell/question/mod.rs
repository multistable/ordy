// SPDX-License-Identifier: MIT OR Apache-2.0
//! The questions in the published language (`docs/spec/questions.md`).
//!
//! `answered.rs` spells an engine's answer to `why`, `reach` and
//! `dependents`, or why there is none, and `opened.rs` asks the same of a
//! graph opened again, with the set that one selector names.

mod answered;
mod opened;

pub use answered::{Answered, dependents, query, reach, why};
pub(super) use answered::{Of, edge, hop, refused, unresolved};
