// SPDX-License-Identifier: MIT OR Apache-2.0
//! The configuration of `docs/spec/documents.md`: a document, every fault that its text alone shows, the rules that it declares, and what its units make on a head.
//!
//! `document.rs` holds a [`Table`], its [`Entry`]s and their [`Value`]s;
//! `keys.rs` every key of every table, as one list; `faults.rs` each
//! [`Fault`] of section 5, every one found, and the one [`refusing`] it;
//! `read.rs` the [`Declarations`] of a document with none, and the rules
//! that a check [`judged`], the [`defaults`] among them; `units.rs` what a
//! `[[units]]` declares, [`Units`], and its faults beyond its keys' shapes;
//! `places.rs` the folders and modules that a match names; and
//! `resolve.rs` what the units make on a head's files, [`resolve`]: the
//! units, the structural rules and the findings of section 13 of
//! `docs/spec/rules.md`.

mod closure;
mod document;
mod faults;
mod keys;
mod places;
mod read;
mod resolve;
mod units;

#[cfg(test)]
mod tests;

pub use document::{Entry, Table, Value};
pub use faults::{Fault, Wrong, refusing};
pub use read::{Declaration, Declarations, Mode, defaults, judged, read};
pub use resolve::{Found, Granted, Grants, Resolved, Says, Unit, resolve};
pub use units::{Each, Level, Units};
