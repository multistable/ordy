// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a file's strings, its calls that name modules and its declarations load besides what its import statements load: each dotted name that a string literal holds, that a folded string may be, that a call imports or that a declaration lists, and every file under a package that the start of an open folded string names or whose modules a call lists (2.69 to 2.76 and 2.83 to 2.85 of `docs/spec/graph.md`); each module that a program the file runs loads, and each file that a child pytest's paths name (2.87, 2.88); and each call or program that loads a module whose name the file does not work out (2.86).
//!
//! Each name is read from the file's own facts and module name, and looked
//! up as an import of it is, so that a file's edges are found without
//! reading any other file's facts. `asked.rs` reads the names that a file
//! asks for and the calls whose names it does not work out; `pytest.rs`
//! the files that a child pytest's paths name; and `edges.rs` looks each
//! name up and gives a builder its edges and those calls.

mod asked;
mod edges;
mod own;
mod pytest;

pub(super) use edges::give;
pub use edges::{DECLARED, DISCOVERY, PROGRAM, STRING};

#[cfg(test)]
mod tests;
