// SPDX-License-Identifier: MIT OR Apache-2.0
//! The record: what a run leaves for a program to read, with the record of each rule that it judged and of each finding.
//!
//! [`run`] holds the record and its parts, [`check`] the parts that a
//! check writes beside them, [`values`] the sets of values that a record
//! gives a field, [`write`] how a record is written, [`read`] how it is
//! read, and [`schema`] its committed schema.

mod check;
mod held;
mod parts;
mod read;
mod run;
mod schema;
mod values;
mod write;

#[cfg(test)]
mod tests;

pub use check::{
    ACCEPT_MATCHES_NOTHING, BENEATH_THE_TOP, Base, BaseFrom, Configuration, Counts,
    DeclarationFinding, EXCEPTION_MATCHES_NOTHING, Lines, LocalFile, MATCHES_NOTHING, NOT_A_UNIT,
    NOT_EXHAUSTIVE, OUTSIDE, OVER_LIMIT, OVERRIDDEN, Paid, Place, Related, RuleChange, RuleChanges,
    SAME_NAME, SHOWN, Shown, Split, UNIMPORTABLE, UNITS_NEST, UNUSED, Undecided, Unresolved,
};
pub(crate) use parts::base_of;
pub use read::RecordError;
pub use run::{Accept, Finding, Hop, IgnoredPath, RECORD_VERSION, Record, RuleRecord, Span};
pub use schema::{RECORD_SCHEMA, record_schema};
pub(crate) use schema::{base_schema, hop_schema, shown as shown_schema, unresolved_schema};
pub use values::{Altered, Edge, HopWord, Mode, State, Verdict};
pub(crate) use write::{base as base_value, shown as shown_value};
