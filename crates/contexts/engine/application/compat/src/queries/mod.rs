// SPDX-License-Identifier: MIT OR Apache-2.0
//! grimp 3.20's read-only queries of a codebase's modules, asked of the graph that the compatible reading judges contracts on: the module table of the packages named, and the imports between its modules, each followed as certain (section 7 of `docs/spec/compat.md`). `layers.rs` finds the dependencies that break a layered architecture.

mod layers;

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use graph::{
    Certainty, FileId, Followed, Graph, Head, IMPORT_STATEMENT, Node, Point, Role, Snapshot, View,
};

use crate::chains::{apart, exists, first};
use crate::modules::Scope;
use crate::nominate::Imports;
use crate::table::{Reader, Table, built};

pub use layers::{Dependency, Layer, Route};

/// Whether grimp's graph holds a squashed module for each external
/// package that an import reaches, as `include_external_packages` asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Externals {
    /// It holds one for each.
    Squashed,
    /// It holds none, and leaves the imports of them out.
    Left,
}

/// Whether grimp's graph holds the imports made for type checking alone,
/// as `exclude_type_checking_imports` asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeChecking {
    /// It holds them, as it holds every import.
    Kept,
    /// It leaves them out, and holds the imports that load.
    Excluded,
}

/// Why a query of a module graph has no answer, in grimp's terms.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unqueried {
    /// The graph holds no module of the name.
    Absent(String),
    /// The module is squashed, and the graph holds nothing below it.
    Squashed(String),
    /// The modules on the two ends, or the packages named, share a module.
    Shared,
    /// A container that the graph does not hold.
    NoContainer(String),
    /// The modules that more than one layer names, in the order of their names.
    TwoLayers(Vec<String>),
}

/// grimp 3.20's graph of a codebase's modules, read and never changed: each
/// module, a squashed one for each external package that an import reaches
/// where the graph was built with them, and the imports between them up to
/// a point, each possible import followed as certain.
pub struct ModuleGraph {
    /// The graph whose files are the modules, as the compatible reading
    /// builds it, or as it was given.
    snapshot: Snapshot,
    /// The imports that the queries follow: the import statements, up to
    /// the point.
    followed: Followed,
    /// Each module's node, by its name.
    nodes: BTreeMap<String, Node<Head>>,
    /// Each node's module name.
    names: BTreeMap<Node<Head>, String>,
    /// What each module imports.
    imports: BTreeMap<String, BTreeSet<String>>,
    /// What imports each module.
    importers: BTreeMap<String, BTreeSet<String>>,
    /// Each import's line, the least that its edges keep; none where they
    /// keep none.
    lines: BTreeMap<(String, String), Option<NonZeroU32>>,
}

/// The modules and imports of a module graph, as they are read.
#[derive(Default)]
struct Read {
    /// Each module's node, by its name.
    nodes: BTreeMap<String, Node<Head>>,
    /// Each node's module name.
    names: BTreeMap<Node<Head>, String>,
    /// What each module imports.
    imports: BTreeMap<String, BTreeSet<String>>,
    /// What imports each module.
    importers: BTreeMap<String, BTreeSet<String>>,
    /// Each import's line.
    lines: BTreeMap<(String, String), Option<NonZeroU32>>,
}

impl Read {
    /// Holds `name` as the module of `node`.
    fn name(&mut self, node: Node<Head>, name: &str) {
        self.nodes.entry(name.to_owned()).or_insert(node);
        self.names.entry(node).or_insert_with(|| name.to_owned());
    }

    /// Holds the import of `to` by `from`, kept at `line`.
    fn import(&mut self, from: &str, to: &str, line: Option<NonZeroU32>) {
        self.imports
            .entry(from.to_owned())
            .or_default()
            .insert(to.to_owned());
        self.importers
            .entry(to.to_owned())
            .or_default()
            .insert(from.to_owned());
        let key = (from.to_owned(), to.to_owned());
        let kept = self.lines.get(&key).copied().flatten();
        self.lines.insert(key, least(kept, line));
    }
}

/// Returns the least of two kept lines, either where the other is none.
fn least(one: Option<NonZeroU32>, other: Option<NonZeroU32>) -> Option<NonZeroU32> {
    match (one, other) {
        (Some(one), Some(other)) => Some(one.min(other)),
        (one, None) => one,
        (None, other) => other,
    }
}

impl ModuleGraph {
    /// Returns grimp's graph of the root packages `packages`, found on the
    /// path of the folders `folders`, in the order that stands for
    /// Python's path, in the files of `graph`, built as grimp's two
    /// options ask: the imports followed up to `mentioned`, or, where the
    /// imports for type checking are excluded, up to `loaded`.
    ///
    /// # Errors
    ///
    /// Why grimp finds no graph, in its words or import-linter's: a root
    /// package that is a module, one not found on the path, or one inside
    /// a regular package.
    pub fn of<R: Role>(
        graph: &Graph<'_, R>,
        folders: &[String],
        packages: &[String],
        (externals, typing): (Externals, TypeChecking),
    ) -> Result<Self, String> {
        let table = Table::of(graph, folders, packages)?;
        let reader = Reader {
            table: &table,
            roots: packages,
            external: externals == Externals::Squashed,
        };
        let point = match typing {
            TypeChecking::Kept => Point::Mentioned,
            TypeChecking::Excluded => Point::Loaded,
        };
        Ok(Self::read(built(graph, &reader)?, point))
    }

    /// Returns the graph that `snapshot` holds, whose files are grimp's
    /// modules already, as the compatible reading builds them, with the
    /// imports followed up to `point`.
    #[must_use]
    pub fn read(snapshot: Snapshot, point: Point) -> Self {
        let followed = Followed::naming(point, &[IMPORT_STATEMENT]);
        let mut read = Read::default();
        {
            let graph = Graph::<Head>::of(&snapshot);
            let view = graph.view(Certainty::Possible, &followed);
            for file in graph.files() {
                if let Some(name) = graph.module(file) {
                    read.name(Node::File(file), name);
                }
            }
            for file in graph.files() {
                let Some(from) = graph.module(file) else {
                    continue;
                };
                for edge in view.edges_from(file) {
                    if let Some(to) = graph.module(edge.to).filter(|to| *to != from) {
                        read.import(from, to, graph.line(edge));
                    }
                }
                for out in view.externals_from(file) {
                    if let Some(to) = graph.external_name(out.package) {
                        read.name(Node::External(out.package), to);
                        read.import(from, to, graph.external_line(out));
                    }
                }
            }
        }
        Self {
            snapshot,
            followed,
            nodes: read.nodes,
            names: read.names,
            imports: read.imports,
            importers: read.importers,
            lines: read.lines,
        }
    }

    /// Returns the modules, squashed ones among them, in the order of
    /// their names.
    #[must_use]
    pub fn modules(&self) -> Vec<&str> {
        self.nodes.keys().map(String::as_str).collect()
    }

    /// Returns whether the module `name` is squashed; none where the graph
    /// does not hold it.
    #[must_use]
    pub fn squashed(&self, name: &str) -> Option<bool> {
        self.nodes
            .get(name)
            .map(|node| matches!(node, Node::External(_)))
    }

    /// Returns `Ok` where the graph holds the module `name`.
    fn held(&self, name: &str) -> Result<(), Unqueried> {
        if self.nodes.contains_key(name) {
            Ok(())
        } else {
            Err(Unqueried::Absent(name.to_owned()))
        }
    }

    /// Returns the modules below `name`, in the order of their names.
    fn below<'s>(&'s self, name: &str) -> impl Iterator<Item = &'s str> + use<'s> {
        // `/` is the character after `.`, so the range holds the names that
        // `name.` opens, and no other.
        let range = (format!("{name}."), format!("{name}/"));
        self.nodes
            .range(range.0..range.1)
            .map(|(held, _)| held.as_str())
    }

    /// Returns every module below the module `name`, which is no squashed
    /// one.
    fn under(&self, name: &str) -> Result<Vec<&str>, Unqueried> {
        self.held(name)?;
        if self.squashed(name) == Some(true) {
            return Err(Unqueried::Squashed(name.to_owned()));
        }
        Ok(self.below(name).collect())
    }

    /// Returns the modules one part below the module `name`, in the order
    /// of their names.
    ///
    /// # Errors
    ///
    /// [`Unqueried::Absent`] where the graph does not hold the module, and
    /// [`Unqueried::Squashed`] where it is squashed.
    pub fn children(&self, name: &str) -> Result<Vec<&str>, Unqueried> {
        let depth = name.split('.').count() + 1;
        let mut below = self.under(name)?;
        below.retain(|held| held.split('.').count() == depth);
        Ok(below)
    }

    /// Returns every module below the module `name`, in the order of their
    /// names.
    ///
    /// # Errors
    ///
    /// As [`ModuleGraph::children`].
    pub fn descendants(&self, name: &str) -> Result<Vec<&str>, Unqueried> {
        self.under(name)
    }

    /// Returns how many pairs of modules an import joins.
    #[must_use]
    pub fn count_imports(&self) -> usize {
        self.imports.values().map(BTreeSet::len).sum()
    }

    /// Returns the module `name`, and every module below it where `scope`
    /// is [`Scope::Package`].
    fn with_descendants<'s>(
        &'s self,
        name: &str,
        scope: Scope,
    ) -> Result<BTreeSet<&'s str>, Unqueried> {
        let (own, _) = self
            .nodes
            .get_key_value(name)
            .ok_or_else(|| Unqueried::Absent(name.to_owned()))?;
        let mut modules = BTreeSet::from([own.as_str()]);
        if scope == Scope::Package {
            modules.extend(self.below(name));
        }
        Ok(modules)
    }

    /// Returns the two ends, the importing module `from` and the imported
    /// one `to`, each with the modules below it where `scope` is
    /// [`Scope::Package`].
    ///
    /// # Errors
    ///
    /// [`Unqueried::Absent`] where the graph does not hold one, and
    /// [`Unqueried::Shared`] where the two share a module.
    fn ends<'s>(
        &'s self,
        (from, to): (&str, &str),
        scope: Scope,
    ) -> Result<(BTreeSet<&'s str>, BTreeSet<&'s str>), Unqueried> {
        let starts = self.with_descendants(from, scope)?;
        let finishes = self.with_descendants(to, scope)?;
        if starts.intersection(&finishes).next().is_some() {
            return Err(Unqueried::Shared);
        }
        Ok((starts, finishes))
    }

    /// Returns whether a module of the importing end imports one of the
    /// imported end directly.
    ///
    /// # Errors
    ///
    /// As [`ModuleGraph::shortest_chain`].
    pub fn direct_import_exists(
        &self,
        (from, to): (&str, &str),
        scope: Scope,
    ) -> Result<bool, Unqueried> {
        let (starts, finishes) = self.ends((from, to), scope)?;
        Ok(starts.iter().any(|module| {
            self.imports
                .get(*module)
                .is_some_and(|imports| imports.iter().any(|one| finishes.contains(one.as_str())))
        }))
    }

    /// Returns the modules that a module imports, or that import it, from
    /// `map`: of the module alone, or of the module and every module below
    /// it, but those, where `scope` is [`Scope::Package`].
    fn direct<'s>(
        &'s self,
        map: &'s BTreeMap<String, BTreeSet<String>>,
        name: &str,
        scope: Scope,
    ) -> Result<Vec<&'s str>, Unqueried> {
        let own = self.with_descendants(name, scope)?;
        let found: BTreeSet<&str> = own
            .iter()
            .filter_map(|module| map.get(*module))
            .flatten()
            .map(String::as_str)
            .filter(|module| !own.contains(module))
            .collect();
        Ok(found.into_iter().collect())
    }

    /// Returns the modules that the module `name` imports directly, or the
    /// package `name` with every module below it, those excluded, where
    /// `scope` is [`Scope::Package`]; in the order of their names.
    ///
    /// # Errors
    ///
    /// [`Unqueried::Absent`] where the graph does not hold the module.
    pub fn imported_by(&self, name: &str, scope: Scope) -> Result<Vec<&str>, Unqueried> {
        self.direct(&self.imports, name, scope)
    }

    /// Returns the modules that import the module `name` directly, or the
    /// package, as [`ModuleGraph::imported_by`] reads it.
    ///
    /// # Errors
    ///
    /// [`Unqueried::Absent`] where the graph does not hold the module.
    pub fn importing(&self, name: &str, scope: Scope) -> Result<Vec<&str>, Unqueried> {
        self.direct(&self.importers, name, scope)
    }

    /// Returns the modules that a walk on `map` reaches from the module
    /// `name`, or from the package, as [`ModuleGraph::imported_by`] reads
    /// it, but those it starts from.
    fn reached<'s>(
        &'s self,
        map: &'s BTreeMap<String, BTreeSet<String>>,
        name: &str,
        scope: Scope,
    ) -> Result<Vec<&'s str>, Unqueried> {
        let start = self.with_descendants(name, scope)?;
        let mut seen: BTreeSet<&str> = start.clone();
        let mut next: Vec<&str> = start.iter().copied().collect();
        while let Some(module) = next.pop() {
            for one in map.get(module).into_iter().flatten() {
                if seen.insert(one.as_str()) {
                    next.push(one.as_str());
                }
            }
        }
        Ok(seen.difference(&start).copied().collect())
    }

    /// Returns every module that the module `name` imports, directly or
    /// not, or that the package does, as [`ModuleGraph::imported_by`]
    /// reads it; in the order of their names.
    ///
    /// # Errors
    ///
    /// [`Unqueried::Absent`] where the graph does not hold the module.
    pub fn upstream(&self, name: &str, scope: Scope) -> Result<Vec<&str>, Unqueried> {
        self.reached(&self.imports, name, scope)
    }

    /// Returns every module that imports the module `name`, directly or
    /// not, or the package, as [`ModuleGraph::imported_by`] reads it; in
    /// the order of their names.
    ///
    /// # Errors
    ///
    /// [`Unqueried::Absent`] where the graph does not hold the module.
    pub fn downstream(&self, name: &str, scope: Scope) -> Result<Vec<&str>, Unqueried> {
        self.reached(&self.importers, name, scope)
    }

    /// Returns the line that the import of `to` by `from` is
    /// kept at: the least of its statements' lines; `Some(None)` where the
    /// graph keeps none, and none where there is no such import.
    #[must_use]
    pub fn line(&self, from: &str, to: &str) -> Option<Option<NonZeroU32>> {
        self.lines.get(&(from.to_owned(), to.to_owned())).copied()
    }

    /// Returns the files and the nodes of `modules`, on the module graph's
    /// own graph: a squashed module imports nothing, so it starts no route.
    fn nodes_of(&self, modules: &BTreeSet<&str>) -> (BTreeSet<FileId<Head>>, BTreeSet<Node<Head>>) {
        let nodes: BTreeSet<Node<Head>> = modules
            .iter()
            .filter_map(|module| self.nodes.get(*module).copied())
            .collect();
        let files = nodes
            .iter()
            .filter_map(|node| match node {
                Node::File(file) => Some(*file),
                Node::External(_) => None,
            })
            .collect();
        (files, nodes)
    }

    /// Returns `route`, its nodes by their modules.
    fn named(&self, route: &[Node<Head>]) -> Vec<&str> {
        route
            .iter()
            .filter_map(|node| self.names.get(node).map(String::as_str))
            .collect()
    }

    /// Returns what `search` finds on the view of the imports that the
    /// queries follow, from the files of `from` to the nodes of `to`, with
    /// no step in a file of `avoided`.
    fn searched<T>(
        &self,
        (from, to): (&BTreeSet<&str>, &BTreeSet<&str>),
        avoided: &BTreeSet<&str>,
        search: impl FnOnce(
            &View<'_, Head>,
            (&BTreeSet<FileId<Head>>, &BTreeSet<Node<Head>>),
            &BTreeSet<FileId<Head>>,
        ) -> T,
    ) -> T {
        let graph = Graph::<Head>::of(&self.snapshot);
        let view = graph.view(Certainty::Possible, &self.followed);
        let (starts, _) = self.nodes_of(from);
        let (_, ends) = self.nodes_of(to);
        let (avoided, _) = self.nodes_of(avoided);
        search(&view, (&starts, &ends), &avoided)
    }

    /// Returns the chain from the importing end to the imported one: the
    /// shortest route, and of the shortest the first by the paths of its
    /// modules' files (3.5 and 3.6 of `docs/spec/graph.md`), one of those
    /// that grimp may give; none where no route is.
    ///
    /// # Errors
    ///
    /// [`Unqueried::Absent`] where the graph does not hold a module, and
    /// [`Unqueried::Shared`] where the two ends share one.
    pub fn shortest_chain(
        &self,
        (from, to): (&str, &str),
        scope: Scope,
    ) -> Result<Option<Vec<&str>>, Unqueried> {
        let ends = self.ends((from, to), scope)?;
        let route = self.searched((&ends.0, &ends.1), &BTreeSet::new(), first);
        Ok(route.map(|route| self.named(&route)))
    }

    /// Returns whether any chain goes from the importing end to the
    /// imported one.
    ///
    /// # Errors
    ///
    /// As [`ModuleGraph::shortest_chain`].
    pub fn chain_exists(&self, (from, to): (&str, &str), scope: Scope) -> Result<bool, Unqueried> {
        let ends = self.ends((from, to), scope)?;
        Ok(self.searched((&ends.0, &ends.1), &BTreeSet::new(), exists))
    }

    /// Returns the chains from the importing end to the imported one that
    /// share no import, as grimp finds them: the chain, then the chain on
    /// the graph without its imports, until none is left (5.1 of
    /// `docs/spec/compat.md`).
    ///
    /// # Errors
    ///
    /// As [`ModuleGraph::shortest_chain`].
    pub fn shortest_chains(
        &self,
        (from, to): (&str, &str),
        scope: Scope,
    ) -> Result<Vec<Vec<&str>>, Unqueried> {
        let ends = self.ends((from, to), scope)?;
        let routes = self.searched((&ends.0, &ends.1), &BTreeSet::new(), apart);
        Ok(routes.iter().map(|route| self.named(route)).collect())
    }

    /// Returns the imports that grimp nominates to break the cycles among
    /// the children of `package`, or, where `additional` names packages,
    /// among `package` and those, each with every module below it: one
    /// pair of importer and imported module for each, in their order.
    ///
    /// # Errors
    ///
    /// [`Unqueried::Absent`] where the graph does not hold a package named,
    /// and [`Unqueried::Shared`] where one named is below another.
    pub fn cycle_breakers(
        &self,
        package: &str,
        additional: &[String],
    ) -> Result<Vec<(String, String)>, Unqueried> {
        self.held(package)?;
        for one in additional {
            self.held(one)?;
        }
        let nodes: Vec<String> = if additional.is_empty() {
            self.children(package)
                .unwrap_or_default()
                .into_iter()
                .map(str::to_owned)
                .collect()
        } else {
            let named: BTreeSet<&str> = std::iter::once(package)
                .chain(additional.iter().map(String::as_str))
                .collect();
            if named
                .iter()
                .any(|node| self.below(node).any(|below| named.contains(below)))
            {
                return Err(Unqueried::Shared);
            }
            named.into_iter().map(str::to_owned).collect()
        };
        let pairs = self
            .imports
            .iter()
            .flat_map(|(from, to)| to.iter().map(|one| (from.clone(), one.clone())));
        Ok(Imports::listed(pairs.collect()).breakers(&nodes))
    }
}
