// SPDX-License-Identifier: MIT OR Apache-2.0
//! The frozen graph: a snapshot's bytes read in place. `view.rs` holds the
//! graph and how it is opened; `files.rs` reads its files, their paths and
//! their kinds; `edges.rs` the edges that go from a file and to it, and
//! the mechanisms' labels; `rows.rs` the edge rows as a walk reads them;
//! `units.rs` its units, and `forest.rs` units given after the freeze, which may nest; `modules.rs` what the dotted names give, and each
//! file's module name; `outside.rs` the external packages and the missing
//! imports, and `left.rs` those of a head whose stub a change left.

mod edges;
mod files;
mod forest;
mod left;
mod modules;
mod outside;
mod rows;
mod units;
mod view;

#[cfg(test)]
mod tests;

pub use edges::Edges;
#[cfg(test)]
pub(crate) use edges::given;
pub use forest::{Forest, Tangled};
pub use left::StubsLeft;
pub use modules::{Given, Resolved, Several};
pub use outside::{Declared, External, Fails, Missing, MissingAt};
pub(crate) use rows::{Back, Onward};
pub use view::Graph;
