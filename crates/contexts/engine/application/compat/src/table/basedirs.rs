// SPDX-License-Identifier: MIT OR Apache-2.0
//! The name that a statement wrote for a file that a basedir gave it, a folder that pytest puts on Python's path: grimp knows no such folder, and reads the name as it is written (3.5 of `docs/spec/compat.md`).

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use graph::{BASEDIR, Certainty, Edge, Graph, MechanismId, Point, Role, TOP, basedirs};

use super::resolve::{Reader, Target};

/// Returns each folder above the file at `path`, the nearest first and the
/// top, whose path is empty, last.
fn above(path: &str) -> impl Iterator<Item = &str> {
    let mut below = path;
    std::iter::from_fn(move || {
        if below.is_empty() {
            return None;
        }
        below = below.rsplit_once('/').map_or("", |(folder, _)| folder);
        Some(below)
    })
}

/// The basedirs of a graph's files that are no roots, which alone give an
/// edge of their mechanism (2.77 and 2.79 of `docs/spec/graph.md`).
pub(super) struct Basedirs<'graph, 'bytes, R: Role> {
    /// The graph.
    graph: &'graph Graph<'bytes, R>,
    /// What grimp reads a name on.
    reader: &'graph Reader<'graph, R>,
    /// The mechanism of an edge that a basedir gives; none where no edge
    /// of the graph is one.
    mechanism: Option<MechanismId<R>>,
    /// The folders, found when the first such edge is read: few graphs of
    /// grimp's modules hold one.
    folders: OnceCell<BTreeSet<&'bytes str>>,
}

impl<'graph, 'bytes, R: Role> Basedirs<'graph, 'bytes, R> {
    /// Returns the basedirs of the files of `graph`, the names that they
    /// give read on `reader`.
    pub(super) fn of(graph: &'graph Graph<'bytes, R>, reader: &'graph Reader<'graph, R>) -> Self {
        Self {
            graph,
            reader,
            mechanism: graph.mechanism(BASEDIR),
            folders: OnceCell::new(),
        }
    }

    /// Returns the folders, found where they were not yet.
    fn folders(&self) -> &BTreeSet<&'bytes str> {
        self.folders.get_or_init(|| {
            let paths = self.graph.files().filter_map(|file| self.graph.path(file));
            let mut folders = basedirs(&paths.collect());
            for root in self.reader.folders {
                folders.remove(if root == TOP { "" } else { root.as_str() });
            }
            folders
        })
    }

    /// Returns what grimp makes of the name by which a statement wrote the
    /// file that `edge` goes to, where a basedir gave it ([`Self::written`]).
    /// None for a name that grimp's table holds: the roots give it, so their
    /// own edge brings it, and no package on its way, which grimp imports
    /// for no statement.
    pub(super) fn target(&self, edge: Edge<R>) -> Option<Target> {
        let name = self.written(edge)?;
        (!self.reader.table.holds(&name)).then(|| self.reader.taken_from(&name))
    }

    /// Returns the name by which a statement wrote the file that `edge` goes
    /// to, where a basedir gave it: the file's path below the nearest basedir
    /// above the statement's file that gives it a name, since an edge keeps no
    /// statement (2.32 of `docs/spec/graph.md`). None for an edge of another
    /// mechanism, and for a possible one into a file that another basedir may
    /// have given, by another name (2.80 there): one above that file alone,
    /// or a second above both.
    fn written(&self, edge: Edge<R>) -> Option<String> {
        if Some(edge.mechanism) != self.mechanism {
            return None;
        }
        let (from, to) = (self.graph.path(edge.from)?, self.graph.path(edge.to)?);
        let folders = self.folders();
        let mut giving = above(to).filter(|folder| folders.contains(folder));
        let alone = giving.next().filter(|_| giving.next().is_none());
        above(from)
            .filter(|folder| folders.contains(folder))
            .filter(|folder| edge.certainty == Certainty::Certain || alone == Some(*folder))
            .find_map(|folder| self.below(folder, to))
    }

    /// Returns the name by which `folder`, on Python's path, gives the file
    /// at `path`; none where it does not hold the file, and where it holds
    /// only a folder with no `__init__.py` of the name's first part, which
    /// decides no name (2.79 there).
    fn below(&self, folder: &str, path: &str) -> Option<String> {
        let below = if folder.is_empty() {
            path
        } else {
            path.strip_prefix(folder)?.strip_prefix('/')?
        };
        let module = below
            .strip_suffix("/__init__.py")
            .or_else(|| below.strip_suffix(".py"))?;
        if let Some((first, _)) = module.split_once('/') {
            let package = format!("{}{first}/__init__.py", path.strip_suffix(below)?);
            self.graph.file(&package)?;
        }
        Some(module.replace('/', "."))
    }
}

/// A statement that names something through a basedir.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Through {
    /// The path of its file.
    pub(crate) from: String,
    /// The line that its edge keeps.
    pub(crate) line: Option<NonZeroU32>,
    /// The path of the file that the basedir gives it.
    pub(crate) to: String,
}

/// Returns each module and each external package that a statement of a
/// module, followed up to `point`, names through a basedir, by the name that
/// grimp reads, with the first such statement.
pub(crate) fn through_basedirs<R: Role>(
    graph: &Graph<'_, R>,
    reader: &Reader<'_, R>,
    point: Point,
) -> BTreeMap<String, Through> {
    let basedirs = Basedirs::of(graph, reader);
    let files = reader.table.names.keys();
    let edges = files.flat_map(|file| graph.edges_from(*file));
    let mut named = BTreeMap::new();
    for edge in edges.filter(|edge| point.includes(edge.loads)) {
        let Some(Target::External(name) | Target::Module(name)) = basedirs.target(edge) else {
            continue;
        };
        if let (Some(from), Some(to)) = (graph.path(edge.from), graph.path(edge.to)) {
            named.entry(name).or_insert_with(|| Through {
                from: from.to_owned(),
                line: graph.line(edge),
                to: to.to_owned(),
            });
        }
    }
    named
}
