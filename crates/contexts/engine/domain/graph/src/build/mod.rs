// SPDX-License-Identifier: MIT OR Apache-2.0
//! The builder: what takes a graph's content in any order, and freezes it.
//! `builder.rs` holds the content as it is given; `intern.rs` keeps each
//! text that is given once; `freeze.rs` puts the content in its order,
//! refuses what makes no graph and has the snapshot written, with
//! `names.rs` for what the dotted names give and `outside.rs` for the
//! external packages and the missing imports; `declared.rs` keeps what
//! declarations write that gives no edge, `ignored.rs` the missing
//! imports whose file would stand at an ignored path, and `unresolved.rs`
//! the calls that load a module whose name their file does not work out;
//! `piece.rs` what takes linking's content of each file, a builder or a
//! piece of a codebase linked apart, and the piece given to its builder; `drawn.rs` reads back the edges given, for what links some files
//! alone, and `asks.rs` keeps the names that each file's lookups asked; `error.rs` says what makes no graph.

mod asks;
mod builder;
mod declared;
mod drawn;
mod error;
mod freeze;
mod ignored;
mod intern;
mod names;
mod outside;
mod piece;
mod rows;
mod sets;
mod unresolved;

#[cfg(test)]
mod tests;

pub use asks::AskedBy;
pub use builder::{Borne, Builder, Statements, Way};
pub use declared::{Declarations, DeclaredLoad};
pub use error::BuildError;
pub use ignored::Ignored;
pub(crate) use outside::kept_once;
pub(crate) use piece::{Piece, Takes};
pub use unresolved::UnresolvedCall;
