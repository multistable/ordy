// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree of files at a revision, as the engine asks for one.
//!
//! `port.rs` holds the two traits, `path.rs` how a place inside a tree is
//! named, `entry.rs` what stands at a place, `place.rs` where a tree
//! stands and a file's stamp, `revision.rs` which state of
//! the files a tree is, `changes.rs` what changed between two trees,
//! `ends.rs` the reading of a file but for its line ends,
//! `error.rs` each request that cannot be answered, `memory.rs` the
//! in-memory form, `walked.rs` how a walk along a history's first parents
//! ended, and `through.rs` the reading of a tree through its links, from
//! its entries alone, which no adapter does: the application reads a
//! codebase from it.

mod changes;
mod ends;
mod entry;
mod error;
mod ignoring;
mod memory;
mod path;
mod place;
mod port;
mod revision;
mod through;
mod walked;

#[cfg(test)]
mod tests;

pub use changes::{Carried, Changes, Moved};
pub use ends::{is_binary, lf_ends};
pub use entry::{Entry, Stands, Token};
pub use error::TreeError;
pub use ignoring::Ignoring;
pub use memory::{MemoryFolders, MemoryRevisions, MemoryTree};
pub use path::TreePath;
pub use place::{Place, SETTLED, Stamp, nanoseconds};
pub use port::{DefaultBase, OFFERED, ORIGIN, Revisions, Tree, WorkingTrees};
pub use revision::Revision;
pub use through::{LeftOut, NotATree, NotThrough, ReadThrough, Standing, read_through};
pub use walked::Walked;
