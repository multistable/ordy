// SPDX-License-Identifier: MIT OR Apache-2.0
//! The Python member, `python/`: the five stages that judge it, and what
//! they share.
//!
//! Each stage runs one tool through `uv run --locked` in the member's
//! folder, so that the member's lock file is the tool's pin and `uv` alone
//! is installed. The environment that uv builds is kept under the target
//! directory, so that a run writes nothing into the tree.
//!
//! Each tool is given the member's `pyproject.toml` as its one
//! configuration. A file beside it that would configure the tool is never
//! read, and is a finding all the same ([`others`]), since a run by hand
//! there would judge by other rules.
//!
//! A stage runs when the change touches a file under the member's folder,
//! and when the changed set is unknown. The tests run against the wheel of
//! the package, which holds the extension module ([`wheel`]), so their stage
//! also runs when the change touches what that module is built from. In a
//! repository that holds no `python/`, a stage that runs starts no tool,
//! finds nothing and says so in its note ([`without_member`]).

pub mod boundaries;
mod configuration;
pub mod floor;
pub mod format;
pub mod held;
pub mod lint;
mod member;
pub mod printed;
pub mod pytest;
pub mod selection;
pub mod timed;
pub mod types;
mod uv;
pub mod wheel;

#[cfg(test)]
mod tests;

pub use configuration::{OTHERS, others};
pub use member::{ABSENT, MEMBER, PROJECT, Said, decision, without_member};
pub use uv::{BYTECODE, environment, from_root, judged, starter, unswayed, uv_run, uv_run_on};
