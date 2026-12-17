// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where each of grimp's modules stands among the repository's own files: its own files and, of a package, its folders; and the universe that compat's walk of the root packages gives, written over those paths (3.5 of `docs/spec/compat.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{Graph, Role};

use crate::modules::Scope;

/// The paths of one module.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Place {
    /// The paths of its own files: one, or two of a namespace package's
    /// portions, none of a namespace package.
    own: BTreeSet<String>,
    /// The folders of a package: one, or each portion of a namespace
    /// package; none of a module that is no package.
    folders: BTreeSet<String>,
}

/// The modules of a migration by the repository's paths.
#[derive(Debug, Default)]
pub(super) struct Places {
    /// Each module, by its name.
    by_name: BTreeMap<String, Place>,
    /// The folder of each module folder, the root packages' among them.
    folders: BTreeSet<String>,
    /// The universe, as a selector's text.
    universe: String,
}

/// Returns `path` as a path of a selector, from the top: in double quotes
/// where it holds a character that would end a word (8.19 of
/// `docs/spec/selector.md`).
pub(super) fn text(path: &str) -> String {
    if path.contains([' ', '\t', '\n', '\r', '(', ')', ',', '=', '"']) {
        format!("\"//{path}\"")
    } else {
        format!("//{path}")
    }
}

/// Returns the folder that holds `path`, the top's being empty.
pub(super) fn folder(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// Returns `path` without its last `count` parts.
fn up(path: &str, count: usize) -> Option<&str> {
    let mut at = path;
    for _ in 0..count {
        at = at.rsplit_once('/')?.0;
    }
    Some(at)
}

/// Returns the folder of the package `package`, that the file at `path`
/// of its module `module` stands in or below; none where the file is the
/// package's own and no `__init__.py`.
fn folder_of<'p>(path: &'p str, module: &str, package: &str) -> Option<&'p str> {
    let below = module
        .split('.')
        .count()
        .checked_sub(package.split('.').count())?;
    if let Some(own) = path.strip_suffix("/__init__.py") {
        return up(own, below);
    }
    if below == 0 {
        return None;
    }
    let stem = path
        .strip_suffix(".py")
        .or_else(|| path.strip_suffix(".pyi"))
        .unwrap_or(path);
    up(stem, below)
}

impl Places {
    /// Returns the places of `modules`, each a module's name and the path
    /// of one of its files, of the root packages `roots`, among the files
    /// of `graph`.
    fn of<R: Role>(
        graph: &Graph<'_, R>,
        modules: impl IntoIterator<Item = (String, String)>,
        roots: &[String],
    ) -> Self {
        let mut by_name: BTreeMap<String, Place> = BTreeMap::new();
        let mut own: BTreeSet<String> = BTreeSet::new();
        for (name, path) in modules {
            let mut above = name.as_str();
            loop {
                if let Some(folder) = folder_of(&path, &name, above) {
                    by_name
                        .entry(above.to_owned())
                        .or_default()
                        .folders
                        .insert(folder.to_owned());
                }
                match above.rsplit_once('.') {
                    Some((up, _)) => above = up,
                    None => break,
                }
            }
            own.insert(path.clone());
            by_name.entry(name).or_default().own.insert(path);
        }
        let folders: BTreeSet<String> = by_name
            .values()
            .flat_map(|place| place.folders.iter().cloned())
            .collect();
        let mut places = Self {
            by_name,
            folders,
            universe: String::new(),
        };
        places.universe = places.universe_of(graph, roots, &own);
        places
    }

    /// Returns the places of grimp's modules of `roots` on the path of
    /// `folders`, found among the files of `graph`, each named by the path
    /// of the file that grimp reads for it.
    ///
    /// # Errors
    ///
    /// Where a root package is not found, as the compatible reading stops.
    pub(super) fn of_tree<R: Role>(
        graph: &Graph<'_, R>,
        table: &crate::table::Table<R>,
        roots: &[String],
    ) -> Self {
        let modules = table
            .names
            .iter()
            .filter_map(|(file, name)| Some((name.clone(), graph.path(*file)?.to_owned())));
        Self::of(graph, modules, roots)
    }

    /// Returns the places of the modules of `graph`, whose files are
    /// grimp's modules already.
    pub(super) fn of_modules<R: Role>(graph: &Graph<'_, R>, roots: &[String]) -> Self {
        let modules = graph.files().filter_map(|file| {
            Some((graph.module(file)?.to_owned(), graph.path(file)?.to_owned()))
        });
        Self::of(graph, modules, roots)
    }

    /// Returns the universe: each root package's folder, less each folder
    /// below one that compat's walk does not enter and each file there that
    /// it names no module, each taken where it stands highest.
    fn universe_of<R: Role>(
        &self,
        graph: &Graph<'_, R>,
        roots: &[String],
        own: &BTreeSet<String>,
    ) -> String {
        let tops: BTreeSet<&str> = roots
            .iter()
            .filter_map(|root| self.by_name.get(root))
            .flat_map(|place| place.folders.iter().map(String::as_str))
            .collect();
        let mut left: BTreeSet<String> = BTreeSet::new();
        for path in graph.files().filter_map(|file| graph.path(file)) {
            if own.contains(path) {
                continue;
            }
            let Some(top) = tops.iter().find(|top| {
                path.strip_prefix(**top)
                    .is_some_and(|rest| rest.starts_with('/'))
            }) else {
                continue;
            };
            let mut at = (*top).to_owned();
            let rest = path.get(top.len() + 1..).unwrap_or_default();
            let parts: Vec<&str> = rest.split('/').collect();
            let mut outside = path.to_owned();
            for part in parts.iter().take(parts.len().saturating_sub(1)) {
                at = format!("{at}/{part}");
                if !self.folders.contains(&at) {
                    outside.clone_from(&at);
                    break;
                }
            }
            left.insert(outside);
        }
        let union = |paths: Vec<String>| match paths.as_slice() {
            [one] => one.clone(),
            _ => format!("({})", paths.join(" union ")),
        };
        let quoted = |path: &str| format!("\"//{path}\"");
        let tops = union(tops.iter().map(|top| quoted(top)).collect());
        let mut outermost: Vec<&String> = Vec::new();
        for path in &left {
            if !outermost.iter().any(|kept| {
                path.strip_prefix(kept.as_str())
                    .is_some_and(|rest| rest.starts_with('/'))
            }) {
                outermost.push(path);
            }
        }
        if outermost.is_empty() {
            return tops;
        }
        let left = union(outermost.iter().map(|path| quoted(path)).collect());
        format!("{tops} except {left}")
    }

    /// Returns the universe's text.
    pub(super) fn universe(&self) -> &str {
        &self.universe
    }

    /// Returns the paths that the module `name` stands for in `scope`, from
    /// the top: of a package in `Scope::Package`, its folders, and its own
    /// file where it stands outside them; else its own files. None where
    /// the codebase holds no file of it.
    pub(super) fn paths(&self, name: &str, scope: Scope) -> Vec<String> {
        let Some(place) = self.by_name.get(name) else {
            return Vec::new();
        };
        match scope {
            Scope::Package if !place.folders.is_empty() => {
                let mut paths: Vec<String> = place.folders.iter().cloned().collect();
                for own in &place.own {
                    let inside = place.folders.iter().any(|folder| {
                        own.strip_prefix(folder.as_str())
                            .is_some_and(|rest| rest.starts_with('/'))
                    });
                    if !inside {
                        paths.push(own.clone());
                    }
                }
                paths
            }
            Scope::Package | Scope::Module => place.own.iter().cloned().collect(),
        }
    }

    /// Returns whether `folder` is the folder of a module.
    pub(super) fn is_module_folder(&self, folder: &str) -> bool {
        self.folders.contains(folder)
    }

    /// Returns the folders of the module `name`.
    pub(super) fn folders(&self, name: &str) -> Vec<String> {
        self.by_name
            .get(name)
            .map_or_else(Vec::new, |place| place.folders.iter().cloned().collect())
    }
}
