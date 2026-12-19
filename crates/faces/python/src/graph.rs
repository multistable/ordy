// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graph that Python holds, and the bytes it is opened from.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use run::compat::{Externals, TypeChecking};
use run::{Opened, Unopened};

use crate::modules::ModuleGraph;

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

    /// Returns grimp's graph of the modules of the root packages
    /// `packages`, found on the path of the folders `folders`, in their
    /// order, as grimp's `build_graph` reads them: `options` holds whether
    /// it includes external packages, as squashed modules, and whether it
    /// excludes the imports made for type checking alone.
    ///
    /// # Errors
    ///
    /// A `ValueError` whose one argument says, in grimp's words or
    /// import-linter's, why grimp builds no graph: a root package that is
    /// a module, one not found on the path, or one inside a regular package.
    fn modules(
        &self,
        folders: &Bound<'_, PyAny>,
        packages: &Bound<'_, PyAny>,
        options: (bool, bool),
    ) -> PyResult<ModuleGraph> {
        let folders: Vec<String> = folders.extract()?;
        let packages: Vec<String> = packages.extract()?;
        let externals = if options.0 {
            Externals::Squashed
        } else {
            Externals::Left
        };
        let typing = if options.1 {
            TypeChecking::Excluded
        } else {
            TypeChecking::Kept
        };
        self.opened
            .modules(&folders, &packages, (externals, typing))
            .map(ModuleGraph::of)
            .map_err(PyValueError::new_err)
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
/// A `ValueError` whose first argument is the word that names why,
/// `foreign`, `other_layout` or `damaged`, and whose second says it, where
/// the bytes open no graph.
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
