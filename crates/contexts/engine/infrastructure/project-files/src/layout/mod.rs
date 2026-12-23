// SPDX-License-Identifier: MIT OR Apache-2.0
//! What each build backend's keys state of a project's roots (1.23 to 1.31 of `docs/spec/graph.md`).
//!
//! Every key that a backend reads, and every folder that it names, is
//! judged before any folder is stated: an invalid file is never
//! read as one that states a folder, or as one of a form not read.
//! `backend.rs` reads which backend a file names and hands the file to that
//! backend's reading: `setuptools.rs`, `hatchling.rs`, `flit.rs`,
//! `poetry.rs` and `maturin.rs` hold one each, and `folders.rs` the reading of a backend
//! whose one key names one folder. `keys.rs` reads the value at a key, and
//! `folders.rs` the folder that a text names from the project's.
//!
//! A reading says what a file states, each root with the path judged for
//! it, and never whether the codebase holds a file there: the graph
//! judges each stated root alone (1.32). Of the tree, a reading asks only what tells it what
//! the file states: setuptools', whether one of its own two files stands
//! beside the project's, and flit-core's, where the module that it names
//! stands.

mod backend;
mod flit;
mod folders;
mod hatchling;
mod keys;
mod maturin;
mod poetry;
mod setuptools;

pub(crate) use backend::stated;
