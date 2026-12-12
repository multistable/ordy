// SPDX-License-Identifier: MIT OR Apache-2.0
//! An overlay: what a caller assumes of a frozen graph, imports cut, imports and files added, files removed, a file's edges, edges into external packages, missing imports and module name given whole, what a dotted name gives, and the snapshot of the graph that it assumes.
//!
//! `assumed.rs` holds what is assumed, and `overlaid.rs` the snapshot of
//! the graph assumed, written from the graph's own sections and not through
//! a builder: `files.rs` places the files added among the graph's and takes
//! those removed away; `rows.rs` writes again the edge rows of each file
//! that the overlay touches, and `tables.rs` the labels and the target sets
//! that the graph then holds; `names.rs` the table of names and each file's
//! module name; `outside.rs` the edges into external packages and the
//! packages' names; `dropped.rs` the units' files and the missing imports,
//! less those of files removed and with those given; `written.rs` writes each section, copied
//! from the graph's where the overlay leaves it as it is; `error.rs` says
//! why an overlay writes none.
//!
//! What it keeps to, each with what holds it:
//!
//! - What it writes is, byte for byte, what a freeze writes of the content
//!   of the graph that it assumes, so that a graph overlaid answers every
//!   question as a graph built afresh does. Held by `tests/it/overlays/laws.rs`
//!   on drawn graphs and overlays, and by the cases of `tests.rs`.
//! - An overlay that assumes nothing writes the graph's own bytes. Held by
//!   `tests/it/overlays/laws.rs`.
//! - Its time is linear in the graph's bytes, and copies every section
//!   that it leaves as it is: what it touches costs the edges of the files
//!   that it cuts from, adds from or gives the edges of. Held by nothing
//!   yet.

mod assumed;
mod dropped;
mod error;
mod files;
mod names;
mod outside;
mod overlaid;
mod rows;
mod tables;
mod written;

#[cfg(test)]
mod tests;

pub use assumed::{Gives, Overlay};
pub use error::OverlayError;
