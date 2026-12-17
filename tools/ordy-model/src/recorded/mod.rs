// SPDX-License-Identifier: MIT OR Apache-2.0
//! The answers of Python itself, recorded as cases: what Python loads for one import statement of one file of a small tree, on one order of the tree's roots, read from the committed text of `tools/ordy-model/tests/python/`.
//!
//! A tree is small and made on purpose: `grid` makes one for each class of
//! a name held, in each of three places, as nothing, a folder with no
//! `__init__.py`, a module, a regular package or a package that extends
//! its path, asked from a fourth root and asked from the places
//! themselves, and `hand` holds the trees that the grid does not. The
//! recorder, `examples/record.rs`, writes each tree's files as `tree`
//! spells them, puts each question to the interpreter through `tests/python/ask.py`,
//! and writes the answers as `text` writes them; nothing of the text is
//! typed. The text holds what Python said and nothing that the
//! specification reads: `expected` derives, from one answer and the tree,
//! what 2.17 to 2.27 of `docs/spec/graph.md` say that a reading under the
//! roots given in that order gives, by rules of its own that reach nothing
//! of `crate::written` but its types, `bounds` names each recorded
//! answer on which the specification and Python differ by a statement,
//! with exactly what a reading gives more and less there, and `judge`
//! holds a reading to a recorded file: the model's in this crate's
//! tests, and a fast path's in its own.
//!
//! Where no root is given, a run's path may hold a tree's roots in
//! several orders. `fold` says, from a tree's recorded answers and what
//! is taken as known of the order, what a reading of one file's statement
//! must then give: the model's reading and a fast path's are each held
//! equal to it, statement by statement, in their own tests.
//!
//! A file whose path the roots give two names has an answer under each.
//! `judge` holds a reading to the answer under the name by which that
//! reading reads the file, and `fold` reads the answers under the file's
//! one module name, that of the deeper root by which an order that says
//! it gives the file; the answer under the other name is recorded and
//! held to its form by the census.

mod bounds;
mod expected;
mod fold;
mod given;
mod grid;
mod hand;
mod judge;
mod reader;
mod statement;
mod text;
mod tree;

#[cfg(test)]
mod tests;

pub use bounds::{BOUNDS, Bound, Differs, Given, States, bound};
pub use expected::{Gives, expected};
#[cfg(test)]
pub(crate) use fold::orders_of;
pub use fold::{Failing, Folded, Policy, folded};
pub use grid::{anywhere, first, own_first, own_under, under};
pub use hand::hand;
pub use judge::{Judged, judge};
pub use reader::read;
pub use text::{Answer, Fails, Fault, Question, Recorded, Recording, written};
pub use tree::{Assigned, Text, Tree, families};
