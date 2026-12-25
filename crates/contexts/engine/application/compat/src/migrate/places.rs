// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where each of grimp's modules stands among the repository's own files: its own files and, of a package, its folders; the folders of the root packages, which every rule judges, and the paths below them that compat's walk leaves out (3.5 of `docs/spec/compat.md`); each folder's children on the head, as a unit's are read (13.9 of `docs/spec/rules.md`); the units that a match makes there; and what the tree holds of a name outside the root packages, or of a module inside them that import-linter does not see (`standing.rs`).

mod standing;

use std::collections::{BTreeMap, BTreeSet};

use graph::{Graph, Kind, Point, Role, Selector};

use crate::migrate::sets::Written;
use crate::modules::Scope;
use crate::table::{Reader, Through, through_basedirs, unseen};

pub(super) use standing::Standing;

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
    /// The folders of the root packages, which every rule's universe holds.
    tops: Vec<String>,
    /// The paths that compat's walk leaves out below them, each the highest
    /// folder that it does not enter, or a file that it names no module.
    outside: Vec<String>,
    /// The path of each file of the head.
    files: BTreeSet<String>,
    /// The path of each file that compat's walk names.
    walked: BTreeSet<String>,
    /// The path of each test file that compat's walk names.
    tests: BTreeSet<String>,
    /// Each module and external package that a statement names through a
    /// basedir, by its name, with the first such statement.
    through: BTreeMap<String, Through>,
    /// The files by the names that the graph gives them.
    named: standing::Named,
}

/// Returns whether `path` stands below the folder `folder`.
fn under(path: &str, folder: &str) -> bool {
    path.strip_prefix(folder)
        .is_some_and(|rest| rest.starts_with('/'))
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
        let tests = graph
            .files()
            .filter(|file| graph.kind(*file) == Some(Kind::Test))
            .filter_map(|file| graph.path(file))
            .filter(|path| own.contains(*path))
            .map(str::to_owned)
            .collect();
        let mut places = Self {
            by_name,
            folders,
            tops: Vec::new(),
            outside: Vec::new(),
            files: graph
                .files()
                .filter_map(|file| graph.path(file).map(str::to_owned))
                .collect(),
            walked: own,
            tests,
            through: BTreeMap::new(),
            named: standing::Named::of(graph),
        };
        places.walk(roots);
        places
    }

    /// Returns the places of grimp's modules that `reader` holds, found
    /// among the files of `graph`, each named by the path of the file that
    /// grimp reads for it, with what the statements followed up to `point`
    /// name through a basedir.
    ///
    /// # Errors
    ///
    /// Where a root package is not found, as the compatible reading stops.
    pub(super) fn of_tree<R: Role>(
        graph: &Graph<'_, R>,
        reader: &Reader<'_, R>,
        point: Point,
    ) -> Self {
        let modules = reader
            .table
            .names
            .iter()
            .filter_map(|(file, name)| Some((name.clone(), graph.path(*file)?.to_owned())));
        let mut places = Self::of(graph, modules, reader.roots);
        places.through = through_basedirs(graph, reader, point);
        places
    }

    /// Returns the modules and the external packages that a statement names
    /// through a basedir, by their names, each with the first such statement.
    pub(super) const fn through_basedirs(&self) -> &BTreeMap<String, Through> {
        &self.through
    }

    /// Returns the places of the modules of `graph`, whose files are
    /// grimp's modules already.
    pub(super) fn of_modules<R: Role>(graph: &Graph<'_, R>, roots: &[String]) -> Self {
        let modules = graph.files().filter_map(|file| {
            Some((graph.module(file)?.to_owned(), graph.path(file)?.to_owned()))
        });
        Self::of(graph, modules, roots)
    }

    /// Finds the folders of the root packages `roots`, and what compat's
    /// walk leaves out below them: each folder that it does not enter and
    /// each file that it names no module, each taken where it stands
    /// highest.
    fn walk(&mut self, roots: &[String]) {
        let tops: BTreeSet<String> = roots
            .iter()
            .filter_map(|root| self.by_name.get(root))
            .flat_map(|place| place.folders.iter().cloned())
            .collect();
        let mut left: BTreeSet<String> = BTreeSet::new();
        for path in self.files.difference(&self.walked) {
            let Some(top) = tops.iter().find(|top| under(path, top)) else {
                continue;
            };
            let mut at = top.clone();
            let rest = path.get(top.len() + 1..).unwrap_or_default();
            let parts: Vec<&str> = rest.split('/').collect();
            let mut outside = path.clone();
            for part in parts.iter().take(parts.len().saturating_sub(1)) {
                at = format!("{at}/{part}");
                if !self.folders.contains(&at) {
                    outside.clone_from(&at);
                    break;
                }
            }
            left.insert(outside);
        }
        for path in left {
            if !self.outside.iter().any(|kept| under(&path, kept)) {
                self.outside.push(path);
            }
        }
        self.tops = tops.into_iter().collect();
    }

    /// Returns the universe that every rule names where none of its paths
    /// needs naming: the folders of the root packages.
    pub(super) fn universe(&self) -> String {
        less(&self.tops, &[], &[])
    }

    /// Returns the universe of a rule that judges the files of `top`, or of
    /// the root packages where it is none, and those of `joined`, and leaves
    /// out the paths `left`.
    pub(super) fn universe_of(
        &self,
        top: Option<&str>,
        (left, joined): (&[String], &[Standing]),
    ) -> String {
        match top {
            Some(top) => less(&[top.to_owned()], left, joined),
            None => less(&self.tops, left, joined),
        }
    }

    /// Returns the files that compat's walk names and those of `joined`, as
    /// a selector's text.
    pub(super) fn walk_text(&self, joined: &[Standing]) -> String {
        less(&self.tops, &self.outside, joined)
    }

    /// Returns `name`, a name outside the root packages, written: by the
    /// path of what the tree holds of it, and by `ext:` too, or alone, where
    /// an import of it may go outside the tree.
    pub(super) fn beyond(&self, name: &str) -> Written {
        let standing = self.named.standing(name);
        let mut texts: Vec<String> = standing.iter().map(Standing::text).collect();
        if !self.named.closed(name) {
            texts.push(format!("ext:{name}"));
        }
        Written {
            texts,
            paths: Vec::new(),
            external: true,
            standing,
        }
    }

    /// Returns the module `name` inside one of `roots`, which compat's walk
    /// does not name, written in `scope` by the path of what the tree holds
    /// of it: none where it holds nothing of it, or, in `Scope::Module`, no
    /// file of the package's own.
    pub(super) fn unseen(&self, roots: &[String], name: &str, scope: Scope) -> Option<Written> {
        let folders = roots.iter().map(|root| (root, self.folders(root)));
        let folders: Vec<(&String, Vec<String>)> = folders.collect();
        let tops = folders.iter().flat_map(|(root, folders)| {
            let folders = folders.iter();
            folders.map(|folder| (root.as_str(), folder.as_str()))
        });
        let named = |path: String| match scope {
            Scope::Module if !self.files.contains(&path) => {
                let own = format!("{path}/__init__.py");
                self.files.contains(&own).then_some(own)
            }
            Scope::Package | Scope::Module => Some(path),
        };
        let held = unseen(&self.files, tops, name).into_iter();
        let paths: Vec<String> = held.filter_map(|held| named(held.path)).collect();
        (!paths.is_empty()).then(|| Written {
            texts: paths
                .iter()
                .map(|path| Selector::written_path(path))
                .collect(),
            standing: paths.iter().cloned().map(Standing::unseen).collect(),
            paths,
            external: false,
        })
    }

    /// Returns the path of the first of `standing` that shares a file with
    /// the folder of a root package.
    pub(super) fn meeting<'s>(&self, standing: &'s [Standing]) -> Option<&'s str> {
        standing.iter().find_map(|one| one.meeting(&self.tops))
    }

    /// Returns the path that compat's walk leaves out which is `path` or
    /// holds it, none where the walk names it or no root package holds it.
    pub(super) fn outside(&self, path: &str) -> Option<&str> {
        self.outside
            .iter()
            .map(String::as_str)
            .find(|outside| path == *outside || under(path, outside))
    }

    /// Returns whether a test file that compat's walk names stands in the
    /// folder `folder`.
    pub(super) fn tested(&self, folder: &str) -> bool {
        let prefix = format!("{folder}/");
        let mut below = self.tests.range(prefix.clone()..);
        below.next().is_some_and(|path| path.starts_with(&prefix))
    }

    /// Returns the path of the unit of the module `name`: its folder, or
    /// its file without `.py`; none where it has neither, or where it is a
    /// namespace package of several folders.
    pub(super) fn unit(&self, name: &str) -> Option<String> {
        match self.folders(name).as_slice() {
            [folder] => Some(folder.clone()),
            [] => self
                .paths(name, Scope::Module)
                .into_iter()
                .find_map(|path| path.strip_suffix(".py").map(str::to_owned)),
            _ => None,
        }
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

    /// Returns the units that a match of `parts`, each a `*` or a name,
    /// below the folder `top` makes on the head and that hold a file of
    /// compat's walk, each by its path: each folder there, and each module,
    /// a `.py` file but a package's `__init__` (13.2 of
    /// `docs/spec/rules.md`).
    pub(super) fn matched(&self, top: &str, parts: &[String]) -> BTreeSet<String> {
        let prefix = format!("{top}/");
        let below = self.walked.range(prefix.clone()..);
        let below = below.map_while(|path| path.strip_prefix(&prefix));
        let mut units = BTreeSet::new();
        for rest in below {
            let held: Vec<&str> = rest.split('/').collect();
            let unit = match held.len().cmp(&parts.len()) {
                std::cmp::Ordering::Greater => held.get(..parts.len()).map(|held| held.join("/")),
                std::cmp::Ordering::Equal => rest
                    .strip_suffix(".py")
                    .filter(|_| held.last() != Some(&"__init__.py"))
                    .map(str::to_owned),
                std::cmp::Ordering::Less => None,
            };
            let unit = unit.filter(|unit| {
                let names = unit.split('/').zip(parts);
                names
                    .into_iter()
                    .all(|(held, part)| part == "*" || part == held)
            });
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

/// Returns the files of the folders `tops` less the paths `left`, and those
/// of `joined`, as a selector's text: one of them that stands in `tops`
/// alone is named where something is left out of these, which may hold it.
fn less(tops: &[String], left: &[String], joined: &[Standing]) -> String {
    let union = |paths: &[String]| {
        let quoted: Vec<String> = paths.iter().map(|path| format!("\"//{path}\"")).collect();
        match quoted.as_slice() {
            [one] => one.clone(),
            _ => format!("({})", quoted.join(" union ")),
        }
    };
    let joined = joined.iter();
    let joined: Vec<&Standing> = joined
        .filter(|one| !(left.is_empty() && one.is_unseen()))
        .collect();
    let own = match (left.is_empty(), joined.is_empty()) {
        (true, _) => union(tops),
        (false, true) => format!("{} except {}", union(tops), union(left)),
        (false, false) => format!("({} except {})", union(tops), union(left)),
    };
    let joined = joined.iter().map(|one| super::sets::union(&[one.text()]));
    let joined: Vec<String> = std::iter::once(own).chain(joined).collect();
    joined.join(" union ")
}
