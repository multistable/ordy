// SPDX-License-Identifier: MIT OR Apache-2.0
//! A project's file, as the engine asks for it to be read: what a project's `pyproject.toml` states of its roots (1.23 to 1.31 of `docs/spec/graph.md`).
//!
//! `port.rs` holds the trait, `reading.rs` what it answers, `beside.rs`
//! what it is given of the project's folder, `tool.rs` the table that the
//! file holds for one tool, `document.rs` why a file holds no document
//! where a configuration is asked of it, and `memory.rs` its in-memory
//! form. A reading refuses nothing: an invalid file is said in the reading.

mod beside;
mod document;
mod memory;
mod port;
mod reading;
mod tool;

#[cfg(test)]
mod tests;

pub use beside::Beside;
pub use document::NoDocument;
pub use memory::MemoryProjects;
pub use port::{Lists, Projects, key_written};
pub use reading::{Reading, StatedRoot};
pub use tool::{Tool, Value};
