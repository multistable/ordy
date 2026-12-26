// SPDX-License-Identifier: MIT OR Apache-2.0
//! The build of a graph, from a tree of files to its profile: which entries are the codebase's files and which are left out, each file's facts and kind, the frozen graph, and what it holds.
//!
//! `listed.rs` lists a tree read through its links, before any file is read,
//! and holds what a codebase says beside its files' facts;
//! `read.rs` reads what it lists, with a parser, into the codebase as read, every file or those that `reads.rs` says,
//! each file read ahead by `facts.rs` on the engine's readers, `readers.rs`, as many as `threads.rs` holds,
//! `link.rs` the codebase's roots and the codebase linked under them, each
//! file of the kind that the graph reads from its path, into the content of
//! a graph, `profiled.rs` the profile of the frozen graph and what it says
//! of a typical change, `kept/` the
//! graph kept for the next run of the tree's place, and taken where the key
//! of what linking read is the same, and `overlaid.rs` a head's graph
//! written from its base's.

mod facts;
mod kept;
mod link;
mod listed;
mod overlaid;
mod profiled;
mod read;
mod readers;
mod reads;
mod threads;

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) use kept::Context;
#[cfg(test)]
pub(crate) use kept::context;
pub(crate) use kept::{Alike, Here, Layer, Missed, Taken, alike, context_reading, keep, taken};
pub(crate) use link::{IgnoredAt, Linked, linked, roots_found};
pub(crate) use listed::{Listed, Said, listed, standing};
#[cfg(test)]
pub(crate) use overlaid::refusing_overlays;
pub(crate) use overlaid::{Base, overlaid};
pub(crate) use profiled::{profiled, typical};
#[cfg(test)]
pub(crate) use read::Stated;
#[cfg(test)]
pub(crate) use read::read;
pub(crate) use read::{AsRead, NotRead, read_listed};
pub(crate) use readers::{Pool, Readers};
pub(crate) use reads::Reads;
pub use threads::Threads;
