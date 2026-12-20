// SPDX-License-Identifier: MIT OR Apache-2.0
//! The module `ordy._native`: what Python may call, and the module that holds it.

use std::path::PathBuf;

use pyo3::prelude::*;
use python::{Decision, Graph, ModuleGraph};

/// Returns the version of the workspace that the module was built from.
#[pyfunction]
const fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Returns the graph that the file at `path` holds, the snapshot that
/// `ordy profile --snapshot` wrote, read whole into memory and opened by
/// the face. Nothing is written, and the file may go once it returns.
///
/// # Errors
///
/// An `OSError` where the file cannot be read, and the face's `ValueError`
/// where its bytes open no graph.
#[pyfunction]
fn graph(path: PathBuf) -> PyResult<Graph> {
    python::graph(std::fs::read(path)?)
}

/// Returns the decision that `line` holds, a decision's record that
/// `ordy impact --out` wrote, read by the face. The package reads the file;
/// the module is private to it, so this function is no promise of the
/// package's.
///
/// # Errors
///
/// The face's `ValueError` where the line holds no decision that this build
/// reads.
#[pyfunction]
fn decision(line: &str) -> PyResult<Decision> {
    python::decision(line)
}

/// Fills the module `ordy._native` with what Python may call. It holds
/// no state that Python's lock would guard, so it declares that it does not
/// need it, and a free-threaded interpreter loads it without taking the lock
/// again.
#[pymodule(name = "_native", gil_used = false)]
fn native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(version, module)?)?;
    module.add_function(wrap_pyfunction!(graph, module)?)?;
    module.add_function(wrap_pyfunction!(decision, module)?)?;
    module.add_class::<Graph>()?;
    module.add_class::<ModuleGraph>()?;
    module.add_class::<Decision>()
}
