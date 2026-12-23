// SPDX-License-Identifier: MIT OR Apache-2.0
//! Linking: a codebase as written, read into the content of a graph (1.7 to 1.11, 2.18 to 2.38 and 2.51 to 2.59 of `docs/spec/graph.md`).
//!
//! `codebase.rs` holds what is linked, a [`Codebase`]: its files, each
//! with its kind and its facts, and what is found of its roots;
//! `order.rs` what is known of the order in which a run's path holds the
//! roots, and what a lookup assumes of it; `lookup.rs` what each folder
//! holds and what a part is in the places where it is looked up;
//! `walk.rs` what a dotted name gives, part by part, on each way that an
//! allowed order takes it; `names.rs` a file's name under a root, its
//! module name and its package; `table.rs` every name that gives some
//! file something; `hop.rs` the hop word of where a statement stands,
//! and `lazy.rs` the modules that a file lists as lazy; `statement.rs`
//! one import as it is written, and the name that it is looked up by;
//! `makes.rs` the names that a file makes at its top level, and
//! `sure.rs` whether a package's file loads a module on every order of
//! a way; `fold.rs` what an import gives over the orders that count;
//! `read.rs` the whole codebase read into a [`Builder`](crate::Builder),
//! each edge with its statement's line, `read/files.rs` what it reads of
//! each file once, and `read/pieces.rs` its files read in pieces on a
//! [`Spread`](crate::Spread) that the caller gives; `read/relink.rs` some of
//! its files linked alone, from the facts of the files that their lookups
//! read; `strings/` what a file's strings
//! and declarations load besides what its statements load (2.69 to 2.76);
//! and `pytest/` what pytest loads for a file besides what its statements
//! load, and the basedirs that it puts on Python's path, through which a
//! file's statements are read (2.63 to 2.67, 2.77 to 2.81).
//! Nothing here reads a file or a
//! clock: the one setting of a run, its lazy mode, is given with the
//! codebase, and which paths the repository's own ignore rules ignore, and
//! which of the tree's paths may declare an extension module, are given
//! beside it, so that the same codebase and the same answers give
//! the same content.

mod changed;
mod codebase;
mod fold;
mod hop;
mod lazy;
mod lookup;
mod makes;
mod names;
mod order;
mod pytest;
mod read;
mod statement;
mod strings;
mod sure;
mod table;
mod walk;

#[cfg(test)]
mod tests;

pub use changed::{
    Asks, Moves, NameLayer, PathChange, Within, basedirs, head_overlay, may_move, moves,
    names_moved,
};
pub use codebase::{Codebase, LazyMode, TOP, Twice, Written, read_alike};
pub use names::nameable;
pub use pytest::{BASEDIR, CONFTEST};
pub use read::{
    Declaring, Entering, IMPORT_STATEMENT, LINKER, LINKER_READS, MECHANISMS, Missed,
    PARENT_PACKAGE, Relinked, Relinking, Row, Rows, extends_its_path, link, link_ignoring,
    link_spread,
};
pub use strings::{DECLARED, DISCOVERY, PROGRAM, STRING};
