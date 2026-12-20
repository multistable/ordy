// SPDX-License-Identifier: MIT OR Apache-2.0
//! grimp's graph of a graph's modules, as Python holds it, and why a query of it has no answer.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use run::compat::{self, Dependency, Layer, Scope, Unqueried};

/// A module graph, as Python holds it: `ordy._native.ModuleGraph`, the
/// compatible reading's graph of grimp 3.20's modules, which the package's
/// `ordy.grimp` asks grimp's read-only queries.
///
/// The class is frozen and holds no attribute that Python may set, and no
/// method changes the graph. Each answer is a new list, of names in the
/// order of their names where the query has no order of its own.
#[pyclass(frozen, module = "ordy._native", name = "ModuleGraph")]
pub struct ModuleGraph {
    /// The graph that the engine built.
    graph: compat::ModuleGraph,
}

impl ModuleGraph {
    /// Returns the graph that Python holds for `graph`.
    pub const fn of(graph: compat::ModuleGraph) -> Self {
        Self { graph }
    }
}

/// How much of a module a name stands for, from the boolean that grimp's
/// `as_package` or `as_packages` gives: the module with every module below
/// it where it is true, its own file alone where it is false.
#[derive(Clone, Copy)]
pub(crate) struct Grain(Scope);

impl<'a, 'py> FromPyObject<'a, 'py> for Grain {
    type Error = PyErr;

    fn extract(given: Borrowed<'a, 'py, PyAny>) -> PyResult<Self> {
        Ok(Self(if given.extract::<bool>()? {
            Scope::Package
        } else {
            Scope::Module
        }))
    }
}

/// Returns the `ValueError` that says why a query has no answer, for the
/// package to raise as grimp does for the query asked: its first argument
/// is the word, `absent`, `squashed`, `shared`, `no_container`,
/// `two_layers` or `invalid_expression`, and its second what it is about,
/// a module's name, none, the modules that more than one layer names, or
/// the expression.
fn unanswered(why: Unqueried) -> PyErr {
    match why {
        Unqueried::Absent(name) => PyValueError::new_err(("absent", name)),
        Unqueried::Squashed(name) => PyValueError::new_err(("squashed", name)),
        Unqueried::Shared => PyValueError::new_err(("shared", ())),
        Unqueried::NoContainer(name) => PyValueError::new_err(("no_container", name)),
        Unqueried::TwoLayers(names) => PyValueError::new_err(("two_layers", names)),
        Unqueried::InvalidExpression(expression) => {
            PyValueError::new_err(("invalid_expression", expression))
        }
    }
}

/// Returns `names` as names that Python owns.
fn owned(names: Vec<&str>) -> Vec<String> {
    names.into_iter().map(str::to_owned).collect()
}

/// A route of a dependency, as Python reads it: the modules that start it,
/// those between and the modules that end it.
type Route = (Vec<String>, Vec<String>, Vec<String>);

/// Returns `dependency` as Python reads it: the importer, the imported and
/// the routes.
fn dependency(dependency: Dependency) -> (String, String, Vec<Route>) {
    let routes = dependency
        .routes
        .into_iter()
        .map(|route| (route.heads, route.middle, route.tails))
        .collect();
    (dependency.importer, dependency.imported, routes)
}

#[pymethods]
impl ModuleGraph {
    /// Returns the modules, squashed ones among them, in the order of their
    /// names.
    fn modules(&self) -> Vec<String> {
        owned(self.graph.modules())
    }

    /// Returns the modules whose names match the module expression
    /// `expression`, in the order of their names.
    fn matching(&self, expression: &str) -> PyResult<Vec<String>> {
        self.graph.matching(expression).map_err(unanswered)
    }

    /// Returns whether the module `name` is squashed; `None` where the
    /// graph does not hold it.
    fn squashed(&self, name: &str) -> Option<bool> {
        self.graph.squashed(name)
    }

    /// Returns the modules one part below the module `name`.
    fn children(&self, name: &str) -> PyResult<Vec<String>> {
        self.graph.children(name).map(owned).map_err(unanswered)
    }

    /// Returns every module below the module `name`.
    fn descendants(&self, name: &str) -> PyResult<Vec<String>> {
        self.graph.descendants(name).map(owned).map_err(unanswered)
    }

    /// Returns how many pairs of modules an import joins.
    fn count_imports(&self) -> usize {
        self.graph.count_imports()
    }

    /// Returns whether `from` imports `to`, each with the modules
    /// below it where `as_packages` is true.
    fn direct_import_exists(&self, from: &str, to: &str, as_packages: Grain) -> PyResult<bool> {
        self.graph
            .direct_import_exists((from, to), as_packages.0)
            .map_err(unanswered)
    }

    /// Returns the modules that the module `name` imports, as grimp's
    /// `find_modules_directly_imported_by` does.
    fn imported_by(&self, name: &str, as_package: Grain) -> PyResult<Vec<String>> {
        self.graph
            .imported_by(name, as_package.0)
            .map(owned)
            .map_err(unanswered)
    }

    /// Returns the modules that import the module `name`, as grimp's
    /// `find_modules_that_directly_import` does.
    fn importing(&self, name: &str, as_package: Grain) -> PyResult<Vec<String>> {
        self.graph
            .importing(name, as_package.0)
            .map(owned)
            .map_err(unanswered)
    }

    /// Returns every module that the module `name` reaches by imports.
    fn upstream(&self, name: &str, as_package: Grain) -> PyResult<Vec<String>> {
        self.graph
            .upstream(name, as_package.0)
            .map(owned)
            .map_err(unanswered)
    }

    /// Returns every module that reaches the module `name` by imports.
    fn downstream(&self, name: &str, as_package: Grain) -> PyResult<Vec<String>> {
        self.graph
            .downstream(name, as_package.0)
            .map(owned)
            .map_err(unanswered)
    }

    /// Returns the line that the import of `to` by `from` keeps;
    /// `None` where there is no such import, or it keeps no line.
    fn line(&self, from: &str, to: &str) -> Option<u32> {
        self.graph
            .line(from, to)
            .flatten()
            .map(std::num::NonZeroU32::get)
    }

    /// Returns the shortest chain from `from` to `to`; `None`
    /// where there is none.
    fn shortest_chain(
        &self,
        from: &str,
        to: &str,
        as_packages: Grain,
    ) -> PyResult<Option<Vec<String>>> {
        self.graph
            .shortest_chain((from, to), as_packages.0)
            .map(|chain| chain.map(owned))
            .map_err(unanswered)
    }

    /// Returns whether any chain leads from `from` to `to`.
    fn chain_exists(&self, from: &str, to: &str, as_packages: Grain) -> PyResult<bool> {
        self.graph
            .chain_exists((from, to), as_packages.0)
            .map_err(unanswered)
    }

    /// Returns the shortest chains from `from` to `to`, as
    /// grimp's `find_shortest_chains` finds them.
    fn shortest_chains(
        &self,
        from: &str,
        to: &str,
        as_packages: Grain,
    ) -> PyResult<Vec<Vec<String>>> {
        self.graph
            .shortest_chains((from, to), as_packages.0)
            .map(|chains| chains.into_iter().map(owned).collect())
            .map_err(unanswered)
    }

    /// Returns the dependencies that break the layers `layers`, each its
    /// modules, whether they are independent and whether it is closed, in
    /// each container of `containers`, or whole where it names none.
    fn illegal_for_layers(
        &self,
        layers: &Bound<'_, PyAny>,
        containers: &Bound<'_, PyAny>,
    ) -> PyResult<Vec<(String, String, Vec<Route>)>> {
        let containers: Vec<String> = containers.extract()?;
        let layers: Vec<(Vec<String>, bool, bool)> = layers.extract()?;
        let layers: Vec<Layer> = layers
            .into_iter()
            .map(|(modules, independent, closed)| Layer {
                modules,
                independent,
                closed,
            })
            .collect();
        self.graph
            .illegal_for_layers(&layers, &containers)
            .map(|found| found.into_iter().map(dependency).collect())
            .map_err(unanswered)
    }

    /// Returns the imports that grimp nominates to break the cycles among
    /// the children of `package`, or among it and the packages
    /// `additional`.
    fn cycle_breakers(
        &self,
        package: &str,
        additional: &Bound<'_, PyAny>,
    ) -> PyResult<Vec<(String, String)>> {
        let additional: Vec<String> = additional.extract()?;
        self.graph
            .cycle_breakers(package, &additional)
            .map_err(unanswered)
    }
}
