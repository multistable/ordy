// SPDX-License-Identifier: MIT OR Apache-2.0
//! The folders of a codebase that pytest's loading reads, what each file loads by them, and the basedirs that pytest puts on Python's path (2.64, 2.65 and 2.77 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};

use crate::kind;

/// The name of a package's file.
const INIT: &str = "__init__.py";

/// The folders of a codebase that pytest's loading reads, each by its
/// path from the top, the top itself the empty path: those that hold a
/// conftest, and those that hold an `__init__.py`, each with that file's
/// path.
pub(in crate::link) struct Folders<'given> {
    /// Each folder that holds a conftest, with the conftest's path.
    conftests: BTreeMap<&'given str, &'given str>,
    /// Each folder that holds an `__init__.py`, with that file's path.
    packages: BTreeMap<&'given str, &'given str>,
}

/// Returns the folder that holds the file at `path`, and the file's own
/// name: the empty path for a file in the top.
fn split(path: &str) -> (&str, &str) {
    path.rsplit_once('/').unwrap_or(("", path))
}

/// Returns `folder` and each folder above it, the nearest first, the top
/// last.
fn upward(folder: &str) -> impl Iterator<Item = &str> {
    std::iter::successors(Some(folder), |below| {
        (!below.is_empty()).then(|| split(below).0)
    })
}

impl<'given> Folders<'given> {
    /// Returns the folders of the files at `paths` that hold a conftest
    /// or an `__init__.py`.
    pub(in crate::link) fn of(paths: &BTreeSet<&'given str>) -> Self {
        let mut conftests = BTreeMap::new();
        let mut packages = BTreeMap::new();
        for path in paths {
            let (folder, name) = split(path);
            if name == kind::CONFTEST_FILE {
                conftests.insert(folder, *path);
            } else if name == INIT {
                packages.insert(folder, *path);
            }
        }
        Self {
            conftests,
            packages,
        }
    }

    /// Returns each conftest whose scope holds the file at `path` (2.64).
    /// For a test module or a conftest, the conftest of its own folder and
    /// of each folder above it, itself apart: pytest loads each before it
    /// imports the module or loads the conftest. None for any other file,
    /// which pytest does not collect: it reaches a conftest by its own
    /// statements alone.
    pub(super) fn conftests(&self, path: &str) -> Vec<&'given str> {
        let (folder, name) = split(path);
        if name != kind::CONFTEST_FILE && !kind::test_module(path) {
            return Vec::new();
        }
        let mine = upward(folder).filter_map(|folder| self.conftests.get(folder).copied());
        mine.filter(|conftest| *conftest != path).collect()
    }

    /// Returns the folder that pytest's default import mode puts first on
    /// Python's path before it imports the file at `path` by its path
    /// (2.77): the first folder, from the file's own upward, that holds no
    /// `__init__.py` or whose name is no identifier as 1.9 reads one, a
    /// keyword among them, the top always being one.
    pub(super) fn basedir(&self, path: &'given str) -> &'given str {
        let package = |folder: &&str| {
            let named = facts::identifier(split(folder).1);
            !folder.is_empty() && named && self.packages.contains_key(folder)
        };
        let mut folders = upward(split(path).0);
        folders.find(|folder| !package(folder)).unwrap_or_default()
    }

    /// Returns the basedirs of the files at `paths` (2.77): the folder
    /// that pytest puts on Python's path for each file that it imports by
    /// its path, a test module, a conftest, and the `__init__.py` of each
    /// package above a test module, which pytest imports as it sets up
    /// the tests beneath it.
    pub(in crate::link) fn basedirs(&self, paths: &BTreeSet<&'given str>) -> BTreeSet<&'given str> {
        let mut imported = BTreeSet::new();
        for path in paths {
            let name = split(path).1;
            if name == kind::CONFTEST_FILE || kind::test_module(path) {
                imported.insert(*path);
                imported.extend(self.packages(path));
            }
        }
        imported
            .into_iter()
            .map(|path| self.basedir(path))
            .collect()
    }

    /// Returns the `__init__.py` of each folder whose package pytest
    /// imports for the file at `path` (2.65). For a test module, that of
    /// each folder above it that holds one, its own among them, whatever
    /// the folder's name and whatever stands between, the top apart: pytest
    /// imports each as it sets up the tests beneath it. For a conftest,
    /// that of its own folder and of each folder above it, up to the first
    /// folder that holds none or whose name is no identifier, the top's
    /// being none: the packages of the name by which pytest imports it.
    /// None for any other file.
    pub(super) fn packages(&self, path: &str) -> Vec<&'given str> {
        let (folder, name) = split(path);
        let held = |folder| self.packages.get(folder).copied();
        if name == kind::CONFTEST_FILE {
            let named = |folder: &&str| facts::identifier(split(folder).1);
            upward(folder).take_while(named).map_while(held).collect()
        } else if kind::test_module(path) {
            let below_top = |folder: &&str| !folder.is_empty();
            upward(folder).filter(below_top).filter_map(held).collect()
        } else {
            Vec::new()
        }
    }
}
