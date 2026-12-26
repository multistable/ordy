// SPDX-License-Identifier: MIT OR Apache-2.0
//! A recording of a run (section 6 of `docs/spec/impact.md`).
//!
//! [`recorded`] holds the recording and its parts, [`read`] how its lines
//! are read, and [`schema`] the committed schema of a line.

mod read;
mod recorded;
mod schema;

#[cfg(test)]
mod tests;

pub use read::RecordingError;
pub use recorded::{Actor, RECORDING_VERSION, Ran, Recording, Use, Used};
pub use schema::{RECORDING_SCHEMA, recording_schema};
