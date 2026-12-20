// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file's statements read into facts: `statements.rs` goes through them,
//! with the bodies and the guards that each stands in, into what `found.rs`
//! holds; `within.rs` names a body and a guard, and where a pragma stands,
//! and `spelled.rs` says where a spelling of `TYPE_CHECKING` holds;
//! `imports.rs`, `definitions.rs` and `names.rs` read what a statement
//! imports, defines and lists; `uses.rs` finds where
//! a name is used while its module loads, with the names that a
//! comprehension keeps for itself in `own.rs`; `every.rs` looks at every
//! expression of a statement, for the dotted strings and the calls that
//! name modules of `strings.rs`, the chains of `chains.rs` and the calls of
//! `pytest.rs`, which reads the fixtures and the requests of a `def` too;
//! `caught.rs` says which `try` clauses catch an import's failure; and
//! `shape.rs` names the few shapes of an expression that the others tell
//! apart.

mod caught;
mod chains;
mod definitions;
mod every;
mod found;
mod imports;
mod names;
mod own;
mod pytest;
mod shape;
mod spelled;
mod statements;
mod strings;
mod uses;
mod within;

pub(crate) use found::Read;
pub(crate) use imports::written_as;
pub(crate) use statements::read;
pub(crate) use strings::dotted;
