// SPDX-License-Identifier: MIT OR Apache-2.0
//! The paths of a tree that may declare an extension module, and whether they declare one where the file of a missing part would stand (2.90 of `docs/spec/graph.md`).

use std::collections::BTreeSet;

/// The ending of a stub's name.
const STUB: &str = ".pyi";

/// What the name of a Cython source holds after its module's name: the
/// whole of its ending, or the start of the ending of a template of one.
const CYTHON: &str = ".pyx";

/// The paths of a tree that may declare an extension module (2.90 of
/// `docs/spec/graph.md`): each whose name ends with `.pyi`, a stub's, or
/// holds `.pyx`, a Cython source's or a template's of one, in the order of
/// the paths. None of them is a file of the codebase, which holds the
/// files whose names end with `.py` alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Declaring<'paths> {
    /// The paths, each from the tree's top, its names apart by `/`.
    paths: BTreeSet<&'paths str>,
}

impl<'paths> Declaring<'paths> {
    /// Returns those of `paths` that may declare an extension module, each
    /// a path of the tree from its top, its names apart by `/`.
    pub fn of(paths: impl IntoIterator<Item = &'paths str>) -> Self {
        let declares = |path: &&str| {
            let name = path.rsplit('/').next().unwrap_or(path);
            name.ends_with(STUB) || name.contains(CYTHON)
        };
        Self {
            paths: paths.into_iter().filter(declares).collect(),
        }
    }

    /// Returns whether no path of these may declare an extension module.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.paths.is_empty()
    }

    /// Returns whether the tree declares an extension module at `at`, the
    /// path of a missing part in a folder in which it is looked up: by a
    /// stub, `<at>.pyi` or `<at>/__init__.pyi`, or by a file whose name is
    /// the part's followed by `.pyx`, whole or up to a dot, `<at>.pyx` or
    /// `<at>.pyx.` and anything after it, a Cython source or a template of
    /// one.
    pub(crate) fn declares(&self, at: &str) -> bool {
        let named = [
            format!("{at}{STUB}"),
            format!("{at}/__init__{STUB}"),
            format!("{at}{CYTHON}"),
        ];
        if named.iter().any(|path| self.paths.contains(path.as_str())) {
            return true;
        }
        let template = format!("{at}{CYTHON}.");
        self.paths
            .range(template.as_str()..)
            .map_while(|path| path.strip_prefix(template.as_str()))
            .any(|rest| !rest.contains('/'))
    }
}
