// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a module of a root package that grimp's finder names nowhere is all the same: the files that an import of it loads, by the graph's own lookup of names, and the folders for want of whose `__init__.py` the finder does not read them (3.5 of `docs/spec/compat.md`). The warnings of a check and the rules of a migration both ask it here.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Graph, Role};

use crate::modules::Scope;

/// What one folder of a root package holds of a module that grimp does not
/// name, and that an import loads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Unseen {
    /// The package's folder, or the module's own file, from the top.
    pub(crate) path: String,
    /// The highest folder that holds no `__init__.py` inside a package, on
    /// the way to the files that an import loads.
    pub(crate) highest: String,
    /// Each other such folder, all below it, in the order of their paths.
    pub(crate) below: Vec<String>,
}

/// What the names of a codebase load, by the lookup of its graph.
#[derive(Debug, Default)]
pub(crate) struct Lookup {
    /// The paths of the files that an import of each dotted name loads.
    loaded: BTreeMap<String, Vec<String>>,
    /// Each folder that holds an `__init__.py`.
    packages: BTreeSet<String>,
}

impl Lookup {
    /// Returns what each name of `graph` loads.
    pub(crate) fn of<R: Role>(graph: &Graph<'_, R>) -> Self {
        let path = |file| graph.path(file).map(str::to_owned);
        let loaded = graph.given().map(|(name, given)| {
            let files = graph.files_of(given).into_iter();
            (name.to_owned(), files.filter_map(path).collect())
        });
        let paths = graph.files().filter_map(|file| graph.path(file));
        let packages = paths.filter_map(|path| path.strip_suffix("/__init__.py"));
        Self {
            loaded: loaded.collect(),
            packages: packages.map(str::to_owned).collect(),
        }
    }

    /// Returns each folder below `top` on the way to the file at `path` that
    /// grimp's finder does not enter for want of an `__init__.py`: each
    /// inside a package that holds none.
    fn bare(&self, top: &str, path: &str) -> Vec<String> {
        let mut package = false;
        let mut bare = Vec::new();
        let ends = path.match_indices('/').map(|(end, _)| end);
        let folders = ends.filter(|end| *end >= top.len());
        for folder in folders.filter_map(|end| path.get(..end)) {
            let own = self.packages.contains(folder);
            if package && !own {
                bare.push(folder.to_owned());
            }
            package |= own;
        }
        bare
    }

    /// Returns what the codebase holds of the module `name`, which grimp
    /// names nowhere, in each of `tops`, a root package with a folder of
    /// its: the files that an import of it loads, or of a module below it too
    /// where `scope` reads packages. None where no import loads one, as where
    /// the tree holds nothing of the name, where a module takes the name of a
    /// folder on the way, and where such a folder's name is no identifier.
    pub(crate) fn unseen(
        &self,
        tops: &[(String, String)],
        name: &str,
        scope: Scope,
    ) -> Vec<Unseen> {
        let loaded = self.loaded.range(name.to_owned()..);
        let loaded = loaded.take_while(|(given, _)| given.starts_with(name));
        let loaded = loaded.filter(|(given, _)| scope == Scope::Package || *given == name);
        let files: BTreeSet<&String> = loaded.flat_map(|(_, files)| files).collect();
        let held = tops.iter().filter_map(|(root, top)| {
            let below = name.strip_prefix(root.as_str())?.strip_prefix('.')?;
            let folder = format!("{top}/{}", below.replace('.', "/"));
            let module = format!("{folder}.py");
            let inside = format!("{folder}/");
            let held = files.iter();
            let held = held.filter(|path| ***path == module || path.starts_with(&inside));
            let bare: BTreeSet<String> = held.flat_map(|path| self.bare(top, path)).collect();
            let mut bare = bare.into_iter();
            Some(Unseen {
                highest: bare.next()?,
                below: bare.collect(),
                path: match scope {
                    _ if files.contains(&module) => module,
                    Scope::Package => folder,
                    Scope::Module => format!("{folder}/__init__.py"),
                },
            })
        });
        held.collect()
    }
}
