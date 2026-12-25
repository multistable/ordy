// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a module of a root package that grimp's finder names nowhere is all the same: the files that an import of it loads, by the graph's own lookup of names, and the folders for want of whose `__init__.py` the finder does not read them (3.5 of `docs/spec/compat.md`). The warnings of a check and the rules of a migration both ask it here.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Graph, Role};

use super::finder::Table;
use crate::modules::Scope;

/// What one folder of a root package holds of a module that grimp does not
/// name, and that an import loads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Held {
    /// The package's folder, or the module's own file, from the top.
    pub(crate) path: String,
    /// The highest folder that holds no `__init__.py` inside a package, on
    /// the way to the files that an import loads.
    pub(crate) highest: String,
    /// Each other such folder, all below it, in the order of their paths.
    pub(crate) below: Vec<String>,
}

/// What the names of a codebase load, by the lookup of its graph, of the
/// files that grimp's finder leaves out of a root package for want of an
/// `__init__.py`.
#[derive(Debug, Default)]
pub(crate) struct Lookup {
    /// Each such file that an import of each dotted name loads, by its path,
    /// with the folders that hold none.
    loaded: BTreeMap<String, Vec<(String, Vec<String>)>>,
}

impl Lookup {
    /// Returns what each name of `graph` loads of the files that `table`,
    /// grimp's modules of it, leaves out; a package's `__init__.py` with the
    /// module beside its folder that grimp reads in its place.
    pub(crate) fn of<R: Role>(graph: &Graph<'_, R>, table: &Table<R>) -> Self {
        let left = |file| {
            let path = graph.path(file)?;
            let package = path.strip_suffix("/__init__.py");
            let beside = package.and_then(|package| graph.file(&format!("{package}.py")));
            let bare = table.bare.get(&beside.unwrap_or(file))?;
            Some((path.to_owned(), bare.clone()))
        };
        let loaded = graph.given().map(|(name, given)| {
            let files = graph.files_of(given).into_iter();
            (name.to_owned(), files.filter_map(left).collect())
        });
        Self {
            loaded: loaded.collect(),
        }
    }

    /// Returns what the codebase holds of the module `name`, which grimp
    /// names nowhere, in each of `tops`, a root package with a folder of
    /// its, once where two are one inside the other: the files that an
    /// import of it loads, or of a module below it too where `scope` reads
    /// packages. None where no import loads one, as where the tree holds
    /// nothing of the name, where a module takes the name of a folder on the
    /// way, and where such a folder's name is no identifier.
    pub(crate) fn unseen(&self, tops: &[(String, String)], name: &str, scope: Scope) -> Vec<Held> {
        let loaded = self.loaded.range(name.to_owned()..);
        let loaded = loaded.take_while(|(given, _)| given.starts_with(name));
        let loaded = loaded.filter(|(given, _)| scope == Scope::Package || *given == name);
        let files: BTreeMap<_, _> = loaded
            .flat_map(|(_, files)| files.iter().cloned())
            .collect();
        let mut met = BTreeSet::new();
        let held = tops.iter().filter_map(|(root, top)| {
            let below = name.strip_prefix(root.as_str())?.strip_prefix('.')?;
            let folder = format!("{top}/{}", below.replace('.', "/"));
            let module = format!("{folder}.py");
            let inside = format!("{folder}/");
            let held = files.iter();
            let held = held.filter(|(path, _)| **path == module || path.starts_with(&inside));
            let bare: BTreeSet<&String> = held.flat_map(|(_, bare)| bare).collect();
            let mut bare = bare.into_iter().cloned();
            let highest = bare.next().filter(|_| met.insert(folder.clone()))?;
            Some(Held {
                highest,
                below: bare.collect(),
                path: match scope {
                    _ if files.contains_key(&module) => module,
                    Scope::Package => folder,
                    Scope::Module => format!("{folder}/__init__.py"),
                },
            })
        });
        held.collect()
    }
}
