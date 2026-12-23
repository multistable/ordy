// SPDX-License-Identifier: MIT OR Apache-2.0
//! A repository's trees: the tree of files at a revision, read from git's objects with no checkout, the working tree, and what changed between two of them.
//!
//! An adapter of the engine's `infrastructure`, and the one crate that
//! depends on the git library. A [`Repository`] is opened by its folder,
//! and gives its working tree, the files as they stand on disk but for the
//! line ends that git writes at checkout (1.81 of `docs/spec/graph.md`), as
//! a [`GitTree`], and the tree at each revision that it holds, read from its
//! objects with no checkout, as a [`FixedTree`]; [`Repositories`] gives
//! the working tree at a folder that a caller names, and the repository
//! there, as the engine asks for them. What changed from one of its trees
//! to another, a revision's or the working tree, pairs the files that left
//! a path with those that reached one as git's rename detection pairs
//! them. Nothing of the library's own types leaves the crate,
//! and no program is started: the repository's own files are read, and no
//! file of a user's, neither an exclude file nor a configuration, so that
//! one repository gives one working tree whoever asks.

mod changed;
mod revision;
mod tree;

pub use revision::FixedTree;
pub use tree::{GitTree, Repositories, Repository};
