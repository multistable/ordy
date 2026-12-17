// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where each of grimp's modules stands among the repository's own files: its own files and, of a package, its folders; the universe that compat's walk of the root packages gives, written over those paths (3.5 of `docs/spec/compat.md`); each folder's children on the head, as a unit's are read (13.9 of `docs/spec/rules.md`); and the files where a unit's structural rules, which judge the source files, and compat would read apart.

use std::collections::{BTreeMap, BTreeSet};

use graph::{FileId, Graph, Kind, Role};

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
    /// The path of each file of the head.
    files: BTreeSet<String>,
    /// The path of each file that compat's walk names.
    walked: BTreeSet<String>,
    /// The paths of the files that compat's walk names and that are no
    /// source files, or the reverse, and of each file that reaches one of
    /// those that reaches back into the files that both read.
    differing: BTreeSet<String>,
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
            files: graph
                .files()
                .filter_map(|file| graph.path(file).map(str::to_owned))
                .collect(),
            differing: differing(graph, &own),
            walked: BTreeSet::new(),
        };
        places.universe = places.universe_of(graph, roots, &own);
        places.walked = own;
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

    /// Returns the children of the folder `folder` on the head, each by its
    /// last part: each folder one part below it that holds a file, and each
    /// module, a `.py` or a `.pyi` file but a package's `__init__`.
    pub(super) fn children(&self, folder: &str) -> BTreeSet<String> {
        let prefix = format!("{folder}/");
        let below = self.files.range(prefix.clone()..);
        let below = below.map_while(|path| path.strip_prefix(&prefix));
        let mut children = BTreeSet::new();
        for rest in below {
            let child = match rest.split_once('/') {
                Some((child, _)) => Some(child),
                None => rest
                    .strip_suffix(".py")
                    .or_else(|| rest.strip_suffix(".pyi"))
                    .filter(|stem| *stem != "__init__"),
            };
            children.extend(child.map(str::to_owned));
        }
        children
    }

    /// Returns whether a unit at `folder`, whose structural rules judge the
    /// source files and name no universe, judges what compat judges there
    /// on the head: no file under it is read apart, nor reaches one that is
    /// and that reaches back into the files that both read.
    pub(super) fn exact(&self, folder: &str) -> bool {
        let prefix = format!("{folder}/");
        let mut below = self.differing.range(prefix.clone()..);
        below.next().is_none_or(|path| !path.starts_with(&prefix))
    }

    /// Returns the units that a match of `top` and `generation` parts, each
    /// a `*`, makes on the head and that hold a file of compat's walk, each
    /// by its path: each folder of that depth below `top`, and each module
    /// there, a `.py` file but a package's `__init__` (13.2 of
    /// `docs/spec/rules.md`).
    pub(super) fn generation(&self, top: &str, generation: usize) -> BTreeSet<String> {
        let prefix = format!("{top}/");
        let below = self.walked.range(prefix.clone()..);
        let below = below.map_while(|path| path.strip_prefix(&prefix));
        let mut units = BTreeSet::new();
        for rest in below {
            let parts: Vec<&str> = rest.split('/').collect();
            let unit = match parts.len().cmp(&generation) {
                std::cmp::Ordering::Greater => parts.get(..generation).map(|parts| parts.join("/")),
                std::cmp::Ordering::Equal => rest
                    .strip_suffix(".py")
                    .filter(|_| parts.last() != Some(&"__init__.py"))
                    .map(str::to_owned),
                std::cmp::Ordering::Less => None,
            };
            units.extend(unit.map(|unit| format!("{prefix}{unit}")));
        }
        units
    }

    /// Returns the files of compat's walk at `path` or under it.
    pub(super) fn walked(&self, path: &str) -> BTreeSet<&str> {
        let prefix = format!("{path}/");
        let mut walked: BTreeSet<&str> = self
            .walked
            .range(prefix.clone()..)
            .map_while(|file| file.starts_with(&prefix).then_some(file.as_str()))
            .collect();
        walked.extend(self.walked.get(path).map(String::as_str));
        walked
    }

    /// Returns the folders of the module `name`.
    pub(super) fn folders(&self, name: &str) -> Vec<String> {
        self.by_name
            .get(name)
            .map_or_else(Vec::new, |place| place.folders.iter().cloned().collect())
    }
}

/// Returns the paths of the files of `graph` that compat's walk, which
/// names the files at `own`, and the source files read apart: each that
/// one names and the other does not, and each file that reaches, by any
/// edge, one of those that reaches back into the files that both name.
fn differing<R: Role>(graph: &Graph<'_, R>, own: &BTreeSet<String>) -> BTreeSet<String> {
    let mut both = Vec::new();
    let mut apart = Vec::new();
    for file in graph.files() {
        let walked = graph.path(file).is_some_and(|path| own.contains(path));
        match (walked, graph.kind(file) == Some(Kind::Source)) {
            (true, true) => both.push(file),
            (true, false) | (false, true) => apart.push(file),
            (false, false) => {}
        }
    }
    let back = reaching(graph, both);
    let leaving: Vec<FileId<R>> = apart
        .iter()
        .copied()
        .filter(|file| back.contains(file))
        .collect();
    let reached = reaching(graph, leaving);
    apart
        .into_iter()
        .chain(reached)
        .filter_map(|file| graph.path(file).map(str::to_owned))
        .collect()
}

/// Returns `from` and each file of `graph` that reaches one of them, by
/// any edge.
fn reaching<R: Role>(graph: &Graph<'_, R>, from: Vec<FileId<R>>) -> BTreeSet<FileId<R>> {
    let mut seen: BTreeSet<FileId<R>> = from.iter().copied().collect();
    let mut left = from;
    while let Some(file) = left.pop() {
        for edge in graph.edges_to(file) {
            if seen.insert(edge.from) {
                left.push(edge.from);
            }
        }
    }
    seen
}
