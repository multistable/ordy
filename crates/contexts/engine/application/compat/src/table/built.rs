// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graph as grimp 3.20 holds it: a file for each module of grimp's table, a namespace package's among them, and the graph's import statements read onto those modules, as grimp reads each name that a statement names, that of an import that pytest's path gives among them, each import certain, as grimp knows no other (3.5 to 3.7 of `docs/spec/compat.md`); and the imports of a module by itself that grimp reads, which the graph gives no edge (7.17 there).

use std::num::NonZeroU32;

use graph::{Builder, Certainty, External, Graph, IMPORT_STATEMENT, Kind, Loads, Role, Snapshot};

use super::Table;
use super::basedirs::Basedirs;
use super::resolve::{Reader, Target};

/// Returns the path that the module `name` is given in the graph of
/// `table`: a package's `__init__.py` where a module stands below it, and
/// its own file otherwise.
fn path<R: Role>(table: &Table<R>, name: &str) -> String {
    let folder = name.replace('.', "/");
    if table.parent(name) {
        format!("{folder}/__init__.py")
    } else {
        format!("{folder}.py")
    }
}

/// What the statements of one file give: its module, its path and the
/// table that gives the path of what it imports.
struct From<'table, R: Role> {
    /// grimp's modules.
    table: &'table Table<R>,
    /// The file's module.
    name: &'table str,
    /// The path of its module.
    path: String,
}

impl<R: Role> From<'_, R> {
    /// Gives `builder` the import of `target`, from the module, loading
    /// so, at `line`; none to the module itself. The import is certain
    /// where the graph's edge is possible: grimp takes a name that a
    /// statement names as imported, whatever the package above it binds.
    fn put(
        &self,
        builder: &mut Builder,
        target: Target,
        (loads, line): (Loads, Option<NonZeroU32>),
    ) {
        match target {
            Target::Module(name) if name != self.name => {
                let to = path(self.table, &name);
                let certain = Certainty::Certain;
                builder.edge(&self.path, &to, certain, loads, IMPORT_STATEMENT, line);
            }
            Target::External(package) => builder.external(&self.path, &package, loads, line),
            Target::Module(_) | Target::Nothing => {}
        }
    }
}

/// Gives `each` every import statement of a file that grimp reads, from
/// `graph`: into a file, into an external package or written as a missing
/// import, read onto grimp's modules by the name that it reached, an edge
/// into a file as a name taken from its module, and one that a basedir gave
/// as a name taken from the module that the statement wrote; with the
/// file's module, where the statement loads, and its line.
fn read_onto<R: Role>(
    graph: &Graph<'_, R>,
    reader: &Reader<'_, R>,
    mut each: impl FnMut(&From<'_, R>, Target, (Loads, Option<NonZeroU32>)),
) {
    let table = reader.table;
    let statement = graph.mechanism(IMPORT_STATEMENT);
    let basedirs = Basedirs::of(graph, reader);
    for (file, name) in &table.names {
        let from = From {
            table,
            name,
            path: path(table, name),
        };
        for edge in graph.edges_from(*file) {
            let target = if Some(edge.mechanism) == statement {
                graph.module(edge.to).map(|to| reader.taken_from(to))
            } else {
                basedirs.target(edge)
            };
            if let Some(target) = target {
                each(&from, target, (edge.loads, graph.line(edge)));
            }
        }
        let entering = graph.externals_from(*file);
        for entering in entering.filter(External::is_by_a_statement) {
            let Some(package) = graph.external_name(entering.package) else {
                continue;
            };
            let line = graph.external_line(entering);
            each(&from, reader.resolved(package), (entering.loads, line));
        }
        for missing in graph.missing_from(*file) {
            let line = graph.missing_line(missing);
            each(&from, reader.resolved(missing.name), (missing.loads, line));
        }
    }
}

/// Returns the imports of a module by itself that grimp reads in `graph`,
/// which [`built`] gives no edge: each statement of a module's file that
/// `reader` reads onto that module, as a name that the file does not hold
/// and that grimp squashes to its root package, by its module, where it
/// loads and its line.
pub(crate) fn selves<R: Role>(
    graph: &Graph<'_, R>,
    reader: &Reader<'_, R>,
) -> Vec<(String, Loads, Option<NonZeroU32>)> {
    let mut selves = Vec::new();
    read_onto(graph, reader, |from, target, (loads, line)| {
        if matches!(&target, Target::Module(name) if name == from.name) {
            selves.push((from.name.to_owned(), loads, line));
        }
    });
    selves
}

/// Returns the graph of grimp's modules that `reader` reads names on, read
/// from `graph`: each import statement of a file that grimp reads, as
/// [`read_onto`] reads it, each edge certain; with external packages where
/// the reader reads them.
///
/// # Errors
///
/// Why the graph does not build, which a table read from a graph never
/// gives.
pub(crate) fn built<R: Role>(
    graph: &Graph<'_, R>,
    reader: &Reader<'_, R>,
) -> Result<Snapshot, String> {
    let table = reader.table;
    let mut builder = Builder::default();
    for (name, files) in &table.modules {
        let at = path(table, name);
        let kind = files
            .first()
            .and_then(|file| graph.kind(*file))
            .unwrap_or(Kind::Source);
        builder.file(&at, kind);
        builder.module(&at, name);
    }
    for root in reader.roots {
        let mut above = root.as_str();
        while let Some((up, _)) = above.rsplit_once('.') {
            if !table.holds(up) {
                builder.package(up);
            }
            above = up;
        }
    }
    read_onto(graph, reader, |from, target, at| {
        from.put(&mut builder, target, at);
    });
    builder
        .freeze()
        .map_err(|refused| format!("grimp's modules make no graph: {refused:?}"))
}
