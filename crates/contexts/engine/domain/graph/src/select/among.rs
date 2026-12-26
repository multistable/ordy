// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that a path or a glob names, and the units that a glob names, found among a run of ids: files are numbered in the order of their paths and units in that of their names, so the names that begin with a text stand together, and binary search finds them (1.2 and 1.8 to 1.13 of `docs/spec/selector.md`).
//!
//! A path looks at its own file and at the files under it, and a glob at
//! the files or the units whose names begin with what it writes before its
//! first `*`: the size of that run, and three binary searches at most, each
//! the logarithm of the graph's files or units, and never every one of them.

#[cfg(test)]
use std::cell::Cell;
use std::ops::Range;

use super::path;
use crate::graph::Graph;
use crate::id::{FileId, Id, Role, UnitId};

#[cfg(test)]
thread_local! {
    /// How many paths of files and names of units the thread has looked at.
    pub(super) static LOOKED: Cell<usize> = const { Cell::new(0) };
}

/// Names in their own order, each at the place of its id: the paths of a
/// graph's files, or the names of its units.
struct Names<N> {
    /// How many there are.
    count: u32,
    /// The name at a place; none past the last.
    at: N,
}

impl<'bytes, N: Fn(u32) -> Option<&'bytes str>> Names<N> {
    /// Returns the name at `at`, and counts the look in a test.
    fn looked(&self, at: u32) -> Option<&'bytes str> {
        #[cfg(test)]
        LOOKED.with(|looked| looked.set(looked.get() + 1));
        (self.at)(at)
    }

    /// Returns the places of the names that begin with `text`.
    fn beginning(&self, text: &str) -> Range<u32> {
        let from = self.first(|name| name < text);
        let after = self.first(|name| name < text || name.starts_with(text));
        from..after
    }

    /// Returns the place of the name `path`, a path with no `*`, where it is
    /// one, and the places of the names under it: every name's, under the
    /// empty path of the top.
    fn at_and_under(&self, path: &str) -> (Option<u32>, Range<u32>) {
        let own = self.first(|name| name < path);
        let own = (self.looked(own) == Some(path)).then_some(own);
        let under = if path.is_empty() {
            0..self.count
        } else {
            self.beginning(&format!("{path}/"))
        };
        (own, under)
    }

    /// Returns the first place whose name `before` does not hold of, where
    /// `before` holds of a first run of the names alone.
    fn first(&self, before: impl Fn(&str) -> bool) -> u32 {
        let (mut low, mut high) = (0, self.count);
        while low < high {
            let middle = low + (high - low) / 2;
            if self.looked(middle).is_some_and(&before) {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        low
    }
}

/// Returns the paths of the files of `graph`.
fn paths<'bytes, R: Role>(
    graph: &Graph<'bytes, R>,
) -> Names<impl Fn(u32) -> Option<&'bytes str> + use<'bytes, R>> {
    let graph = *graph;
    Names {
        count: u32::try_from(graph.files().len()).unwrap_or(u32::MAX),
        at: move |at| graph.path(FileId::at(at)),
    }
}

/// Returns the files of `graph` that `path`, a path or a glob from the top,
/// names, in the order of their paths: a path's own file and the files under
/// it, each found by binary search; or, of the files whose paths begin with
/// what a glob writes before its first `*`, those that it stands for. Where
/// it names none on a base given moves, the files that they carry to the
/// head's paths that it names (7.1 of `docs/spec/rules.md`).
pub(super) fn named<R: Role>(graph: &Graph<'_, R>, path: &str) -> Vec<FileId<R>> {
    let found = own(graph, path);
    match graph.carried {
        Some(carried) if found.is_empty() => carried.named(|to| path::names(path, to)),
        Some(_) | None => found,
    }
}

/// Returns the files of `graph` that `path` names among its own, as
/// [`named`] finds them.
fn own<R: Role>(graph: &Graph<'_, R>, path: &str) -> Vec<FileId<R>> {
    let paths = paths(graph);
    if !path.contains('*') {
        let (own, under) = paths.at_and_under(path);
        return own.into_iter().chain(under).map(FileId::at).collect();
    }
    paths
        .beginning(start(path))
        .filter(|at| {
            paths
                .looked(*at)
                .is_some_and(|file| path::names(path, file))
        })
        .map(FileId::at)
        .collect()
}

/// Returns whether `path`, a path with no `*`, names a file of `graph`: its
/// own, or one under it, found by binary search and none listed.
pub(super) fn names_a_file<R: Role>(graph: &Graph<'_, R>, path: &str) -> bool {
    let (own, under) = paths(graph).at_and_under(path);
    own.is_some() || !under.is_empty()
}

/// Returns the units of `graph` whose names `glob` stands for, in the order
/// of their names: of the units whose names begin with what it writes before
/// its first `*`, those that it stands for whole (1.13).
pub(super) fn units<R: Role>(graph: &Graph<'_, R>, glob: &str) -> Vec<UnitId<R>> {
    let names = Names {
        count: u32::try_from(graph.units().len()).unwrap_or(u32::MAX),
        at: |at| graph.unit_name(UnitId::at(at)),
    };
    names
        .beginning(start(glob))
        .filter(|at| {
            names
                .looked(*at)
                .is_some_and(|unit| path::is_named(glob, unit))
        })
        .map(UnitId::at)
        .collect()
}

/// Returns what every name that `glob` stands for begins with: what it
/// writes before its first `*`, less the `/` before it where all that
/// follows is parts `**`, which may stand for no part, so that the folder's
/// own file, or the unit of that name, is among those that begin so.
fn start(glob: &str) -> &str {
    let (before, after) = glob.split_at(glob.find('*').unwrap_or(glob.len()));
    match before.strip_suffix('/') {
        Some(folder) if after.split('/').all(|part| part == "**") => folder,
        Some(_) | None => before,
    }
}
