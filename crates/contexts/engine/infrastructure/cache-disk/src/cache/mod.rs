// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cache on disk of each tree's facts.
//!
//! `folder.rs` finds the cache's folder, names what stands in it and opens
//! a repository's folder in it, `pack.rs` writes and reads a pack,
//! `graph.rs` a tree's graph beside it, `recording` a recording of a run
//! laid out to be kept beside it, `handle.rs` holds the caches'
//! types, `opened.rs` opens a folder of the cache once, holds it to be the
//! user's own by its handle, and opens a file in it with care and reads it
//! bounded, `written.rs` writes a file whole in a folder opened by
//! renaming it into place there, `newest.rs` names the pack that a tree
//! that no run wrote starts from, and `prune.rs` removes what no run has
//! kept for a month, and only what the cache writes.

mod folder;
mod graph;
mod handle;
mod kept;
mod newest;
mod opened;
mod pack;
mod prune;
mod recording;
mod written;

#[cfg(test)]
mod tests;

pub use folder::{System, Variables, folder};
pub use handle::{DiskCache, DiskCaches};
