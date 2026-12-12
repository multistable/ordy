// SPDX-License-Identifier: MIT OR Apache-2.0
//! What pytest loads for a file besides what the file's own statements load: each conftest whose folder holds the file, and, for a test module or a conftest, the package of each folder on the way of the import by which pytest loads it (2.63 to 2.67 of `docs/spec/graph.md`); and the basedirs that pytest puts on Python's path, through which a file's statements are read (2.77 to 2.81).
//!
//! The edges are read from the paths alone, each file's from its own path
//! and from which folders above it hold a conftest or an `__init__.py`,
//! so that a file's edges are found without reading any other file's.
//!
//! `folders.rs` reads which folders hold a conftest or an `__init__.py`,
//! what each file loads by them and which folders are basedirs;
//! `edges.rs` gives a builder those edges; and `basedirs.rs` says which
//! basedirs a file's statements are read through.

mod basedirs;
mod edges;
mod folders;

pub use basedirs::BASEDIR;
pub(super) use basedirs::Basedirs;
pub use edges::CONFTEST;
pub(crate) use edges::give;
pub(super) use folders::Folders;

#[cfg(test)]
mod tests;
