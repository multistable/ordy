// SPDX-License-Identifier: MIT OR Apache-2.0
//! The configuration of `docs/spec/documents.md`: a document, every fault that its text alone shows, and the rules that it declares.
//!
//! `document.rs` holds a [`Table`], its [`Entry`]s and their [`Value`]s;
//! `keys.rs` every key of every table, as one list; `faults.rs` each
//! [`Fault`] of section 5, every one found, and the one [`refusing`] it;
//! and `read.rs` the
//! [`Declarations`] of a document with none, and the rules that a check
//! [`judged`], the [`defaults`] among them.

mod document;
mod faults;
mod keys;
mod read;

#[cfg(test)]
mod tests;

pub use document::{Entry, Table, Value};
pub use faults::{Fault, Wrong, refusing};
pub use read::{Declaration, Declarations, Mode, defaults, judged, read};
