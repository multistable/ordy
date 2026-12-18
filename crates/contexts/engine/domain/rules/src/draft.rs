// SPDX-License-Identifier: MIT OR Apache-2.0
//! The draft of a codebase that declares nothing: its units, and what each reads and publishes as the code stands (sections 2 and 3 of `docs/spec/init.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{Certainty, Followed, Graph, IMPORT_STATEMENT, Kind, Point, Role};

/// A unit that a draft declares, closed, with what it is granted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drafted {
    /// Its name: the last part of its path, or the whole of it where
    /// another unit's path ends in the same part.
    pub name: String,
    /// The path of its folder or its module, from the top, a module's with
    /// no ending.
    pub path: String,
    /// What its files name outside it, each once, in their order.
    pub reads: BTreeSet<Needed>,
    /// What of it the files outside it name, each once, in their order: the
    /// path, from the top, of the child that holds it, a folder or a file;
    /// and of a module, its own file.
    pub publishes: BTreeSet<String>,
}

/// What a unit of a draft needs of the codebase outside it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Needed {
    /// Another unit, whole, by its name.
    Unit(String),
    /// A file that no unit holds, by its path from the top.
    File(String),
}

/// Returns the paths that may be units of those that hold the file at
/// `path`, the outermost first: each folder above it, and, where it is a
/// module, the module, with no ending; a package's `__init__.py` is its
/// folder's (13.2 of `docs/spec/rules.md`).
pub fn holders(path: &str) -> impl Iterator<Item = &str> {
    let folders = path.match_indices('/').filter_map(|(at, _)| path.get(..at));
    let module = path
        .strip_suffix(".py")
        .or_else(|| path.strip_suffix(".pyi"))
        .filter(|module| module.rsplit('/').next() != Some("__init__"));
    folders.chain(module)
}

/// Returns the units of a draft of `graph`, by their paths: the first level
/// of its package tree that holds two or more, and none where a level that
/// holds nothing comes first (2.1 to 2.4).
///
/// This is the one place that decides at which level a draft is made.
fn level<'g, R: Role>(graph: &Graph<'g, R>) -> BTreeSet<&'g str> {
    let tree: Vec<Vec<&str>> = graph
        .files()
        .filter(|file| graph.kind(*file) == Some(Kind::Source))
        .filter_map(|file| {
            let parts = graph.module(file)?.split('.').count();
            let mut places: Vec<&str> = holders(graph.path(file)?).collect();
            Some(places.split_off(places.len().saturating_sub(parts)))
        })
        .collect();
    let mut depth = 0;
    loop {
        let level: BTreeSet<&str> = tree
            .iter()
            .filter_map(|places| places.get(depth).copied())
            .collect();
        if level.len() != 1 {
            return level;
        }
        depth += 1;
    }
}

/// Returns the last part of `path`.
fn last(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Returns the unit at each of `paths`, in their order, named and granted
/// nothing (2.7).
fn named(paths: &BTreeSet<&str>) -> Vec<Drafted> {
    let mut ending: BTreeMap<&str, usize> = BTreeMap::new();
    for path in paths {
        *ending.entry(last(path)).or_default() += 1;
    }
    let name = |path: &'_ str| {
        let alone = ending.get(last(path)) == Some(&1);
        if alone { last(path) } else { path }.to_owned()
    };
    paths
        .iter()
        .map(|path| Drafted {
            name: name(path),
            path: (*path).to_owned(),
            reads: BTreeSet::new(),
            publishes: BTreeSet::new(),
        })
        .collect()
}

/// Returns the path of the child of the unit at `unit` that holds the file
/// at `path`, which the unit holds: the folder or the file one level below
/// the unit, or, of a module, its own file (3.3).
fn child(unit: &str, path: &str) -> String {
    let below = path
        .strip_prefix(unit)
        .and_then(|rest| rest.strip_prefix('/'));
    let Some(below) = below else {
        return path.to_owned();
    };
    let child = below.split('/').next().unwrap_or(below);
    format!("{unit}/{child}")
}

/// Returns the draft of the codebase that `graph` is of, its units in the
/// order of their paths: each with what the import statements of its source
/// files name outside it, certain or possible, and what of it those of the
/// other source files name, up to `mentioned`; none where no level of the
/// package tree holds two units (`docs/spec/init.md`).
#[must_use]
pub fn draft<R: Role>(graph: &Graph<'_, R>) -> Vec<Drafted> {
    let paths = level(graph);
    let mut units = named(&paths);
    let places: BTreeMap<&str, usize> = paths.iter().copied().zip(0..).collect();
    let holding: Vec<Vec<usize>> = graph
        .files()
        .map(|file| {
            let holders = graph.path(file).into_iter().flat_map(holders);
            holders
                .filter_map(|path| places.get(path).copied())
                .collect()
        })
        .collect();
    let held = |index: u32| {
        let at = usize::try_from(index).unwrap_or(usize::MAX);
        holding.get(at).map_or(&[][..], Vec::as_slice)
    };
    let names: Vec<String> = units.iter().map(|unit| unit.name.clone()).collect();
    let statements = Followed::naming(Point::Mentioned, &[IMPORT_STATEMENT]);
    let view = graph.view(Certainty::Possible, &statements).sources();
    for file in graph.files() {
        let from = held(file.index());
        for edge in view.edges_from(file) {
            let to = held(edge.to.index());
            let Some(path) = graph.path(edge.to) else {
                continue;
            };
            for unit in from.iter().filter(|unit| !to.contains(unit)) {
                let smallest = to.last().and_then(|unit| names.get(*unit));
                let needed = smallest.map_or_else(
                    || Needed::File(path.to_owned()),
                    |name| Needed::Unit(name.clone()),
                );
                if let Some(unit) = units.get_mut(*unit) {
                    unit.reads.insert(needed);
                }
            }
            for unit in to.iter().filter(|unit| !from.contains(unit)) {
                if let Some(unit) = units.get_mut(*unit) {
                    unit.publishes.insert(child(&unit.path, path));
                }
            }
        }
    }
    units
}

#[cfg(test)]
mod tests;
