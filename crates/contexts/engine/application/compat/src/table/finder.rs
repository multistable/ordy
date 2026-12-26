// SPDX-License-Identifier: MIT OR Apache-2.0
//! grimp 3.20's module table, read from the graph's files: the folders that each root package is found in on a path of the graph's roots, as `importlib.util.find_spec` finds them, and the modules that grimp's finder names in them (3.5 of `docs/spec/compat.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use graph::{FileId, Graph, Role, TOP};

use crate::report::Unseen;

/// What a dotted name is found to be on the path, as Python's path finder
/// finds it.
enum Spec {
    /// A regular package: its one folder.
    Regular(String),
    /// A module's own file.
    Module,
    /// A namespace package: its portions, in the path's order.
    Namespace(Vec<String>),
}

/// Why grimp builds no module graph of the root packages named, each by
/// the root package's name where one is the cause: as text, in
/// import-linter's words, or the program's where import-linter has none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unbuilt {
    /// A root package that is a module of one file.
    Module(String),
    /// A root package that the path does not hold.
    Missing(String),
    /// A root package that stands inside a regular package.
    Inside(String),
    /// The modules make no graph, a fault of the program: its words.
    Unfrozen(String),
}

impl fmt::Display for Unbuilt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Module(root) => write!(
                formatter,
                "'{root}' is a module, not a package. root_packages should only contain packages (directories with __init__.py), not individual .py files."
            ),
            Self::Missing(root) => write!(
                formatter,
                "Could not find package '{root}' in your Python path."
            ),
            Self::Inside(root) => write!(
                formatter,
                "'{root}' is not a top level package: the package above it is a regular one."
            ),
            Self::Unfrozen(words) => formatter.write_str(words),
        }
    }
}

/// grimp's modules: each by its name, with the files that give it, none
/// for a namespace package; the name of each file that grimp reads; and
/// each that it leaves out for want of an `__init__.py`.
pub(crate) struct Table<R: Role> {
    /// Each module, by its name, with the files that give it.
    pub(crate) modules: BTreeMap<String, Vec<FileId<R>>>,
    /// Each file that grimp reads, with its module's name.
    pub(crate) names: BTreeMap<FileId<R>, String>,
    /// Each file that the walk of a root package leaves out, whether or not
    /// another's reads it, with the folders for want of whose `__init__.py`
    /// it does, highest first: those that hold none, inside a package, on
    /// the way from the innermost such root package.
    pub(crate) bare: BTreeMap<FileId<R>, Vec<String>>,
    /// Each root package with a folder that it is found in, in the order
    /// that they are walked.
    pub(crate) tops: Vec<(String, String)>,
}

/// The graph's files by their paths, as a folder's walk meets them.
pub(super) struct Paths<'bytes, R: Role> {
    /// Each file, by its path.
    files: BTreeMap<&'bytes str, FileId<R>>,
}

/// Returns `name` in the folder `folder`, the top standing for itself.
fn joined(folder: &str, name: &str) -> String {
    if folder == TOP {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

/// Returns whether grimp reads `file`, a file's name, as a module's: no
/// hidden file, one that ends in `.py`, and no other dot.
fn python(file: &str) -> bool {
    let extension = file.rsplit_once('.').map(|(_, extension)| extension);
    !file.starts_with('.') && extension == Some("py") && file.matches('.').count() == 1
}

impl<'bytes, R: Role> Paths<'bytes, R> {
    /// Returns the files of `graph`, each by its path.
    pub(super) fn of(graph: &Graph<'bytes, R>) -> Self {
        Self {
            files: graph
                .files()
                .filter_map(|file| Some((graph.path(file)?, file)))
                .collect(),
        }
    }

    /// Returns whether a file stands at `path`.
    fn holds(&self, path: &str) -> bool {
        self.files.contains_key(path)
    }

    /// Returns the files under the folder `folder`, by their path from it,
    /// in the order of their paths.
    fn under<'paths>(
        &'paths self,
        folder: &str,
    ) -> impl Iterator<Item = (&'bytes str, FileId<R>)> + 'paths {
        let prefix = if folder == TOP {
            String::new()
        } else {
            format!("{folder}/")
        };
        self.files
            .range::<str, _>((
                std::ops::Bound::Included(prefix.as_str()),
                std::ops::Bound::Unbounded,
            ))
            .map_while(move |(path, file)| Some((path.strip_prefix(prefix.as_str())?, *file)))
    }

    /// Returns the file beside the folder `package` that is named as the
    /// folder is, with `.py`, which grimp reads for the package's module in
    /// place of its `__init__.py`; none where no such file stands.
    fn beside(&self, package: &str) -> Option<FileId<R>> {
        if package == TOP {
            return None;
        }
        self.files.get(format!("{package}.py").as_str()).copied()
    }

    /// Returns what `name` is on the path `folders`, as `find_spec` finds
    /// it, with whether the package above it has a file, as a regular
    /// package has; none where it is not found, or where a part above it
    /// is a module.
    fn spec(&self, folders: &[String], name: &str) -> Option<(Spec, bool)> {
        let parts: Vec<&str> = name.split('.').collect();
        let mut search = folders.to_vec();
        let mut above = false;
        for (at, part) in parts.iter().enumerate() {
            if part.is_empty() {
                return None;
            }
            let mut found = None;
            let mut portions = Vec::new();
            for folder in &search {
                let place = joined(folder, part);
                if self.holds(&joined(&place, "__init__.py")) {
                    found = Some(Spec::Regular(place));
                    break;
                }
                if self.holds(&format!("{place}.py")) {
                    found = Some(Spec::Module);
                    break;
                }
                if self.under(&place).next().is_some() {
                    portions.push(place);
                }
            }
            let spec =
                found.or_else(|| (!portions.is_empty()).then_some(Spec::Namespace(portions)))?;
            if at + 1 == parts.len() {
                return Some((spec, above));
            }
            above = !matches!(spec, Spec::Namespace(_));
            search = match spec {
                Spec::Regular(folder) => vec![folder],
                Spec::Namespace(portions) => portions,
                Spec::Module => return None,
            };
        }
        None
    }

    /// Returns whether the path `folders` holds something of the name
    /// `package`, that a root package may be or not.
    pub(super) fn names(&self, folders: &[String], package: &str) -> bool {
        self.spec(folders, package).is_some()
    }

    /// Returns whether grimp takes each of `packages`, found on the path
    /// `folders`, for a root package.
    pub(super) fn finds(&self, folders: &[String], packages: &[String]) -> bool {
        let mut specs = packages.iter().map(|name| self.spec(folders, name));
        specs.all(|spec| {
            matches!(
                spec,
                Some((Spec::Regular(_), false) | (Spec::Namespace(_), _))
            )
        })
    }

    /// Returns each folder of the codebase that holds a folder named as the
    /// first part of `package` is, but for one that is a package itself,
    /// which Python's path does not name.
    pub(super) fn holding(&self, package: &str) -> BTreeSet<String> {
        let first = package.split('.').next().unwrap_or_default();
        let (first, mut holding) = (format!("/{first}/"), BTreeSet::new());
        for path in self.files.keys() {
            let path = format!("/{path}");
            for (at, _) in path.match_indices('/') {
                if path.get(at..).is_some_and(|rest| rest.starts_with(&first)) {
                    holding.insert(path.get(1..at).unwrap_or(TOP).to_owned());
                }
            }
        }
        holding.retain(|folder| !self.holds(&joined(folder, "__init__.py")));
        holding
    }

    /// Gives `table` the modules that grimp's finder names in `folder`, a
    /// folder of the root package `name`: each file of a folder that a
    /// walk from it meets, and each folder above such a file that is
    /// outside every package with an `__init__.py`, a namespace package. A
    /// folder whose name is no identifier is not walked, nor is one with
    /// no `__init__.py` inside such a package, whose files `table` keeps
    /// apart with the folders that hold none, unless a module takes the
    /// name of one, which no import then enters. A package's `__init__.py`
    /// is not read where a file of the package's name with `.py` stands
    /// beside its folder: grimp reads that file for the package's module,
    /// which the walk meets below the root package and which is the root
    /// package's own file at its top.
    fn walk(&self, name: &str, folder: &str, table: &mut Table<R>) {
        table.tops.push((name.to_owned(), folder.to_owned()));
        for (path, file) in self.under(folder) {
            let mut parts: Vec<&str> = path.split('/').collect();
            let Some(own) = parts.pop() else {
                continue;
            };
            let mut place = folder.to_owned();
            let mut portion = false;
            let mut namespaces = Vec::new();
            let mut walked = true;
            let mut bare = Vec::new();
            for at in 0..=parts.len() {
                if let Some(part) = at.checked_sub(1).and_then(|before| parts.get(before)) {
                    if !facts::identifier(part) {
                        walked = false;
                        break;
                    }
                    place = joined(&place, part);
                }
                let init = self.holds(&joined(&place, "__init__.py"));
                if portion && !init {
                    if self.beside(&place).is_some() {
                        walked = false;
                        break;
                    }
                    bare.push(place.clone());
                }
                portion |= init;
                if !portion {
                    namespaces.push(at);
                }
            }
            let Some(stem) = own.strip_suffix(".py").filter(|_| walked && python(own)) else {
                continue;
            };
            let named = |taken: usize| {
                std::iter::once(name)
                    .chain(parts.iter().take(taken).copied())
                    .collect::<Vec<_>>()
                    .join(".")
            };
            let mut module = named(parts.len());
            let mut file = file;
            if stem == "__init__" {
                if let Some(read) = self.beside(&place) {
                    if !parts.is_empty() {
                        continue;
                    }
                    file = read;
                }
            } else {
                module = format!("{module}.{stem}");
            }
            if !bare.is_empty() {
                let held = table.bare.entry(file).or_default();
                if held.is_empty() || bare.len() < held.len() {
                    *held = bare;
                }
                continue;
            }
            table.modules.entry(module.clone()).or_default().push(file);
            table.names.entry(file).or_insert(module);
            for taken in namespaces {
                table.modules.entry(named(taken)).or_default();
            }
        }
    }
}

/// Returns the modules that grimp's finder names in `packages`, root
/// packages each with a folder of `graph` that it stands in, a file that
/// stands in two by the first.
pub(crate) fn walked<'package, R: Role>(
    graph: &Graph<'_, R>,
    packages: impl Iterator<Item = (&'package str, &'package str)>,
) -> Table<R> {
    let paths = Paths::of(graph);
    let mut table = Table::empty();
    for (name, folder) in packages {
        paths.walk(name, folder, &mut table);
    }
    table
}

impl<R: Role> Table<R> {
    /// Returns the table of no root package.
    const fn empty() -> Self {
        Self {
            modules: BTreeMap::new(),
            names: BTreeMap::new(),
            bare: BTreeMap::new(),
            tops: Vec::new(),
        }
    }

    /// Returns grimp's modules of the root packages `roots` on the path of
    /// the folders `folders`, in their order, from the files of `graph`.
    ///
    /// # Errors
    ///
    /// Where import-linter 2.15 or grimp 3.20 stops: a root package that
    /// is a module, one not found on the path, or one inside a regular
    /// package.
    pub(crate) fn of(
        graph: &Graph<'_, R>,
        folders: &[String],
        roots: &[String],
    ) -> Result<Self, Unbuilt> {
        let paths = Paths::of(graph);
        let specs: Vec<Option<(Spec, bool)>> =
            roots.iter().map(|root| paths.spec(folders, root)).collect();
        for (root, spec) in roots.iter().zip(&specs) {
            if let Some((Spec::Module, _)) = spec {
                return Err(Unbuilt::Module(root.clone()));
            }
        }
        let mut table = Self::empty();
        for (root, spec) in roots.iter().zip(specs) {
            let portions = match spec {
                None | Some((Spec::Module, _)) => return Err(Unbuilt::Missing(root.clone())),
                Some((Spec::Regular(_), true)) => return Err(Unbuilt::Inside(root.clone())),
                Some((Spec::Regular(folder), false)) => vec![folder],
                Some((Spec::Namespace(portions), _)) => portions,
            };
            for folder in portions {
                paths.walk(root, &folder, &mut table);
            }
        }
        Ok(table)
    }

    /// Returns whether a root package stands at `folder`, which has no
    /// `__init__.py`, or right in it: with one here, import-linter could
    /// refuse that root package, as one inside a regular package.
    pub(crate) fn barred(&self, folder: &str) -> bool {
        self.tops.iter().any(|(_, top)| {
            let above = top.rsplit_once('/').map(|(above, _)| above);
            top == folder || above == Some(folder)
        })
    }

    /// Returns how many files no root package's walk reads for want of an
    /// `__init__.py`, and each folder that holds none, one in each of which
    /// has grimp read them all: none of a file below a folder that is
    /// [`barred`](Self::barred).
    pub(crate) fn unseen(&self) -> Unseen {
        let left = |file, bare: &[String]| {
            !self.names.contains_key(file) && !bare.iter().any(|folder| self.barred(folder))
        };
        let told = self.bare.iter().filter(|(file, bare)| left(file, bare));
        let told: Vec<_> = told.map(|(_, bare)| bare).collect();
        let folders: BTreeSet<&String> = told.iter().copied().flatten().collect();
        Unseen {
            files: told.len(),
            folders: folders.into_iter().cloned().collect(),
        }
    }

    /// Returns whether grimp holds the module `name`.
    pub(crate) fn holds(&self, name: &str) -> bool {
        self.modules.contains_key(name)
    }

    /// Returns whether a module of grimp's stands below `name`.
    pub(crate) fn parent(&self, name: &str) -> bool {
        let prefix = format!("{name}.");
        self.modules
            .range::<str, _>((
                std::ops::Bound::Included(prefix.as_str()),
                std::ops::Bound::Unbounded,
            ))
            .next()
            .is_some_and(|(held, _)| held.starts_with(&prefix))
    }
}
