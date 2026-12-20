// SPDX-License-Identifier: MIT OR Apache-2.0
//! A decision's record: what a run answers of one change, as section 9 of `docs/spec/record.md` states it.
//!
//! [`decided`] holds the record and its parts, [`values`] the two closed
//! sets of `by` words, [`digest`] how a file's digest is written and the
//! record's `digests` read, [`read`] how a record is read, and [`schema`]
//! its committed schema.

mod decided;
mod digest;
mod read;
mod schema;
mod values;

#[cfg(test)]
mod tests;

pub use decided::{DECISION_VERSION, Decided, Decision, RecordingGiven, Tested, Unnarrowed};
pub use read::DecisionError;
pub use schema::{DECISION_SCHEMA, decision_schema};
pub use values::{TestedBy, UnnarrowedBy};
