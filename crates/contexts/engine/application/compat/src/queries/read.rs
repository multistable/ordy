// SPDX-License-Identifier: MIT OR Apache-2.0
//! The module graph read: grimp's two options, the graph that the compatible reading builds of the root packages named, its modules and imports read once, and why a query of it has no answer (7.1 to 7.3 of `docs/spec/compat.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use graph::{
    Certainty, Followed, Graph, Head, IMPORT_STATEMENT, Loads, Node, Point, Role, Snapshot,
};

use crate::table::{Reader, Table, Unbuilt, built, selves};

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
    /// An expression of another form than grimp's.
    InvalidExpression(String),
}

/// grimp 3.20's graph of a codebase's modules, read and never changed: each
/// module, a squashed one for each external package that an import reaches
/// where the graph was built with them, and the imports between them up to
/// a point, each possible import followed as certain.
pub struct ModuleGraph {
    /// The graph whose files are the modules, as the compatible reading
    /// builds it, or as it was given.
    pub(super) snapshot: Snapshot,
    /// The imports that the queries follow: the import statements, up to
    /// the point.
    pub(super) followed: Followed,
    /// Each module's node, by its name.
    pub(super) nodes: BTreeMap<String, Node<Head>>,
    /// Each node's module name.
    pub(super) names: BTreeMap<Node<Head>, String>,
    /// What each module imports.
    pub(super) imports: BTreeMap<String, BTreeSet<String>>,
    /// What imports each module.
    pub(super) importers: BTreeMap<String, BTreeSet<String>>,
    /// Each import's line, the least that its edges keep; none where they
    /// keep none.
    pub(super) lines: BTreeMap<(String, String), Option<NonZeroU32>>,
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
    /// Why grimp builds no graph: a root package that is a module, one not
    /// found on the path, or one inside a regular package; or modules that
    /// make no graph, a fault of the program.
    pub fn of<R: Role>(
        graph: &Graph<'_, R>,
        folders: &[String],
        packages: &[String],
        (externals, typing): (Externals, TypeChecking),
    ) -> Result<Self, Unbuilt> {
        let table = Table::of(graph, folders, packages)?;
        let reader = Reader {
            table: &table,
            folders,
            roots: packages,
            external: externals == Externals::Squashed,
        };
        let point = match typing {
            TypeChecking::Kept => Point::Mentioned,
            TypeChecking::Excluded => Point::Loaded,
        };
        let selves = selves(graph, &reader);
        let built = built(graph, &reader).map_err(Unbuilt::Unfrozen)?;
        Ok(Self::reading(built, point, &selves))
    }

    /// Returns the graph that `snapshot` holds, whose files are grimp's
    /// modules already, as the compatible reading builds them, with the
    /// imports followed up to `point`.
    #[must_use]
    pub fn read(snapshot: Snapshot, point: Point) -> Self {
        Self::reading(snapshot, point, &[])
    }

    /// Returns the graph that `snapshot` holds, as [`ModuleGraph::read`]
    /// reads it, with the imports of a module by itself of `selves`, by
    /// its module, where it loads and its line, that load at `point`.
    fn reading(
        snapshot: Snapshot,
        point: Point,
        selves: &[(String, Loads, Option<NonZeroU32>)],
    ) -> Self {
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
                    if let Some(to) = graph.module(edge.to) {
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
        for (module, loads, line) in selves {
            if point.includes(*loads) && read.nodes.contains_key(module) {
                read.import(module, module, *line);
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
}
