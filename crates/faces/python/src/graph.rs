// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graph that Python holds, the questions asked of it, and the bytes it is opened from.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use run::compat::{Externals, TypeChecking, Unbuilt};
use run::{Opened, Question, Unopened};

use crate::modules::ModuleGraph;
use crate::questions::{self, Set, Why};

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

    /// Returns the paths of the files that bear the module name `module`,
    /// in the order of their paths: none where no file does.
    fn files_of(&self, module: &str) -> Vec<String> {
        self.opened.files_of(module)
    }

    /// Returns the paths of the files that have no module name, in the
    /// order of their paths.
    fn unnamed(&self) -> Vec<String> {
        self.opened.unnamed()
    }

    /// Returns the set that `selector` names, each member with how surely.
    ///
    /// # Errors
    ///
    /// The `ValueError` of a question refused, as `refused` makes it.
    fn select(&self, selector: &str) -> PyResult<Set> {
        self.opened
            .select(selector)
            .map(questions::set)
            .map_err(questions::refused)
    }

    /// Returns what `ordy why` answers from the set `start` to the set
    /// `end`, with each other part of the question that is not `None`: the
    /// point, the set to avoid, the set kept and the set dropped.
    ///
    /// # Errors
    ///
    /// Those of `select`.
    #[pyo3(signature = (start, end, *, when, avoiding, only, exclude))]
    fn why(
        &self,
        start: String,
        end: String,
        when: Option<String>,
        avoiding: Option<String>,
        only: Option<String>,
        exclude: Option<String>,
    ) -> PyResult<Why> {
        let question = Question {
            asked: start,
            to: Some(end),
            when,
            avoiding,
            only,
            exclude,
        };
        self.opened
            .why(&question)
            .map(questions::why)
            .map_err(questions::refused)
    }

    /// Returns what `ordy reach` answers of the set `start`, with each
    /// other part of the question that is not `None`.
    ///
    /// # Errors
    ///
    /// Those of `select`.
    #[pyo3(signature = (start, *, when, avoiding, only, exclude))]
    fn reach(
        &self,
        start: String,
        when: Option<String>,
        avoiding: Option<String>,
        only: Option<String>,
        exclude: Option<String>,
    ) -> PyResult<Set> {
        let question = Question {
            asked: start,
            to: None,
            when,
            avoiding,
            only,
            exclude,
        };
        self.opened
            .reach(&question)
            .map(questions::set)
            .map_err(questions::refused)
    }

    /// Returns what `ordy dependents` answers of the set `end`, with each
    /// other part of the question that is not `None`.
    ///
    /// # Errors
    ///
    /// Those of `select`.
    #[pyo3(signature = (end, *, when, avoiding, only, exclude))]
    fn dependents(
        &self,
        end: String,
        when: Option<String>,
        avoiding: Option<String>,
        only: Option<String>,
        exclude: Option<String>,
    ) -> PyResult<Set> {
        let question = Question {
            asked: end,
            to: None,
            when,
            avoiding,
            only,
            exclude,
        };
        self.opened
            .dependents(&question)
            .map(questions::set)
            .map_err(questions::refused)
    }

    /// Returns grimp's graph of the modules of the root packages
    /// `packages`, found on the path of the folders `folders`, in their
    /// order, as grimp's `build_graph` reads them: `options` holds whether
    /// it includes external packages, as squashed modules, and whether it
    /// excludes the imports made for type checking alone.
    ///
    /// # Errors
    ///
    /// A `ValueError` that says why grimp builds no graph, for the package
    /// to raise as grimp does: its first argument is the word,
    /// `not_a_package`, `unknown_package`, `inside_package` or
    /// `unbuilt_module_graph`, and its second the root package's name, or
    /// the program's words where the modules make no graph.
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
            .map_err(unbuilt)
    }
}

/// Returns the `ValueError` that says why grimp builds no graph: the word
/// and what it is about.
fn unbuilt(why: Unbuilt) -> PyErr {
    match why {
        Unbuilt::Module(root) => PyValueError::new_err(("not_a_package", root)),
        Unbuilt::Missing(root) => PyValueError::new_err(("unknown_package", root)),
        Unbuilt::Inside(root) => PyValueError::new_err(("inside_package", root)),
        Unbuilt::Unfrozen(words) => PyValueError::new_err(("unbuilt_module_graph", words)),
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
