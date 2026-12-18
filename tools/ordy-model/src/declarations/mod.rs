// SPDX-License-Identifier: MIT OR Apache-2.0
//! The configuration of `docs/spec/documents.md`: a document, every fault that its text alone shows, the rules that it declares, and what its units make on a head.
//!
//! `document.rs` holds a [`Table`], its [`Entry`]s and their [`Value`]s;
//! `keys.rs` every key of every table, as one list; `faults.rs` each
//! [`Fault`] of section 5, every one found, and the one [`refusing`] it;
//! `read.rs` the [`Declarations`] of a document with none, and the rules
//! that a check [`judged`], the [`defaults`] among them; `units.rs` what a
//! `[[units]]` declares, [`Units`], and its faults beyond its keys' shapes;
//! `places.rs` the folders and modules that a match names;
//! `templates.rs` the templates, their faults, and what each gives the
//! `[[units]]` that apply it; `tighter.rs` what a `[[units]]` may state
//! beside its template; `given.rs` the rules that a template gives
//! each unit; and `resolve.rs` what the units make on a head's files,
//! [`resolve`]: the units, the structural rules, the rules that their
//! templates give, and the findings of sections 13 and 14 of
//! `docs/spec/rules.md`; and `draft.rs` the document that a [`draft`] of a
//! codebase that declares nothing is, as `docs/spec/init.md` states it,
//! and the [`verdicts`] of the rules that a document's units make.

mod aside;
mod closure;
mod document;
mod draft;
mod faults;
mod given;
mod keys;
mod local;
mod places;
mod read;
mod resolve;
mod templates;
mod tighter;
mod units;

#[cfg(test)]
mod tests;

pub use aside::{Aside, SetAside, Taken};
pub use document::{Entry, Table, Value};
pub use draft::{Modules, draft, verdicts};
pub use faults::{Fault, Wrong, refusing};
pub use given::{Given, Sets};
pub use local::{Local, folder_of, read_local};
pub use read::{Declaration, Declarations, Mode, defaults, judged, read};
pub use resolve::{Found, Granted, Grants, Placed, Resolved, Says, Unit, resolve};
pub use templates::Template;
pub use units::{Each, Inherited, Level, Units};
