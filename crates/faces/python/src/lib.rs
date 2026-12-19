// SPDX-License-Identifier: MIT OR Apache-2.0
//! What Python meets: a frozen graph, opened again from the bytes of its snapshot and read, never changed (`docs/spec/python.md`).
//!
//! The face adapts `run`'s [`Opened`](run::Opened) to a class of Python and
//! decides nothing: the module that the host composes reads the file, and
//! the package says what Python's caller meets.

mod graph;

pub use graph::{Graph, graph};
