// SPDX-License-Identifier: MIT OR Apache-2.0
//! What Python meets: a frozen graph, opened again from the bytes of its snapshot and read, never changed, the questions asked of it, and grimp's graph of its modules (`docs/spec/python.md`); and a decision's record, which the selection reads (`docs/spec/selection.md`).
//!
//! The face adapts `run`'s [`Opened`](run::Opened) and `formats`'
//! [`Decision`](formats::Decision) to classes of Python and decides nothing:
//! the module that the host composes reads the snapshot's file, the package
//! reads the decision's, and the package says what Python's caller meets.

mod decision;
mod graph;
mod modules;
mod questions;

pub use decision::{Decision, decision};
pub use graph::{Graph, graph};
pub use modules::ModuleGraph;
