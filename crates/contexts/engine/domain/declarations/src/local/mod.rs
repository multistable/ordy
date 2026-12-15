// SPDX-License-Identifier: MIT OR Apache-2.0
//! The local files of a codebase: each an `ordy.toml` in a folder beneath the top, which adds grants and rules to the unit whose folder holds it, and speaks of no pair with no end in that unit (section 8 of `docs/spec/documents.md`, section 15 of `docs/spec/rules.md`).
//!
//! `read.rs` reads a local file's document into a [`Local`]; `made.rs`
//! gives each local file to the unit whose folder it stands in, its grants
//! after the unit's own and its rules `<unit>/<id>`, and finds a local file
//! in a folder that is no unit and a text of it that names nothing in its
//! unit; `within.rs` holds each rule that speaks for one unit, a local
//! file's or a template's instance, to that unit on a head's graph.

mod made;
mod read;
mod within;

pub use made::Beside;
pub(crate) use made::{added, unplaced};
pub use read::{Local, folder_of, read_local};
pub use within::{Held, Within, within};
