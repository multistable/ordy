// SPDX-License-Identifier: MIT OR Apache-2.0
//! What Python meets: a frozen graph, opened again from the bytes of its snapshot and read, never changed (`docs/spec/python.md`).
//!
//! The face adapts `run`'s [`Opened`] to a class of Python and decides
//! nothing: the module that the host composes reads the file, and the
//! package says what Python's caller meets.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use run::{Opened, Unopened};

/// A frozen graph, as Python holds it: `ordy._native.Graph`.
///
/// The class is frozen and holds no attribute that Python may set: no
/// method changes the graph, so a graph opened is read as it was written,
/// as long as Python holds it.
#[pyclass(frozen, module = "ordy._native", name = "Graph")]
pub struct Graph {
    /// The graph that the bytes hold.
    opened: Opened,
}

#[pymethods]
impl Graph {
    /// Returns the paths of the graph's files, in the order of their
    /// paths, compared byte by byte.
    fn files(&self) -> Vec<String> {
        self.opened.files()
    }
}

/// Returns the word that says why bytes open no graph, as the package
/// names it in a refusal's details: `foreign`, `other_layout` or `damaged`.
const fn why(unopened: Unopened) -> &'static str {
    match unopened {
        Unopened::Foreign => "foreign",
        Unopened::OtherLayout => "other_layout",
        Unopened::Damaged => "damaged",
    }
}

/// Returns the graph that `bytes` hold, the bytes of a snapshot.
///
/// # Errors
///
/// A `ValueError` whose first argument is the word of [`why`] and whose
/// second says it, where the bytes open no graph.
pub fn graph(bytes: Vec<u8>) -> PyResult<Graph> {
    Opened::read(bytes)
        .map(|opened| Graph { opened })
        .map_err(|unopened| {
            let said = match unopened {
                Unopened::Foreign => "The file is no snapshot of a graph.",
                Unopened::OtherLayout => {
                    "The file is a snapshot of another layout, written by another version of the program."
                }
                Unopened::Damaged => {
                    "The file is a snapshot cut short or damaged: it does not hold its seal, or holds what its layout does not admit."
                }
            };
            PyValueError::new_err((why(unopened), said))
        })
}
