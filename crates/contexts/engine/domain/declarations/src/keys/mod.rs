// SPDX-License-Identifier: MIT OR Apache-2.0
//! The closed set of keys of each table of a configuration, each key's path, and the key of a table nearest to one that it does not hold (section 3 of `docs/spec/documents.md`).
//!
//! `keyed.rs` holds the tables; `rows.rs` the row of each key, its name,
//! whether its table must hold it, what it holds and its meaning; and
//! `inner.rs` those of the tables within another's, and of an exception and
//! an accept. Which keys a table takes, and which it must hold, the reading
//! and its refusals take from the rows. What a key holds and its meaning
//! the file's published schema alone is made from: the reading states each
//! shape itself, and files drawn at random in the tests of `run` hold the
//! two to each other.

mod inner;
mod keyed;
mod rows;

pub use keyed::Keyed;
pub(crate) use keyed::ROOT_ALONE;
pub use rows::{Holds, KeyRow};
