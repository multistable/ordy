// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graph's files by their module names, as import-linter names modules: each file by its dotted name, each package by its folder, a namespace package's among them, and each external package by its name; and the module expressions read against them, each name split once for the run (3.5 and 3.6 of `docs/spec/compat.md`).

pub(crate) mod names;

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use graph::{ExternalId, FileId, Graph, Point, Role};

use crate::fields::Expression;
use names::Names;

/// How much of a module a name stands for, as import-linter's
/// `as_packages` says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Scope {
    /// The module and, where it is a package, every module below it.
    Package,
    /// The module's own file alone.
    Module,
}

/// The graph's modules by name.
pub(crate) struct Modules<'g, 'bytes, R: Role> {
    /// The graph.
    graph: &'g Graph<'bytes, R>,
    /// Each file, by its module name.
    files: BTreeMap<String, FileId<R>>,
    /// Each file's module name, by the file.
    names: BTreeMap<FileId<R>, String>,
    /// Each package's folder, by its name: of a package whose files say it,
    /// a namespace package's among them.
    folders: BTreeMap<String, String>,
    /// Each external package that an import which the session follows
    /// reaches, by its name.
    externals: BTreeMap<String, ExternalId<R>>,
    /// The modules that the codebase holds, as [`Modules::holds`] reads
    /// them, in the order of their names, each split once: gathered once,
    /// since a walk of packages asks for the children of each, and every
    /// contract's expressions are matched on them.
    held: Names,
    /// Each file's place among the modules held, by the file.
    places: BTreeMap<FileId<R>, usize>,
    /// The external packages' names, each split once.
    outside: Names,
}

/// What a module expression names, read once, so that each import that it
/// is asked of is looked up and not matched again.
pub(crate) enum Matched<'m> {
    /// The module of the expression's own text, which has no wildcard.
    Itself(&'m str),
    /// The modules that the expression's parts match.
    Among {
        /// The places of the modules held that it names.
        held: BTreeSet<usize>,
        /// The external packages that it names, by their names.
        outside: BTreeSet<&'m str>,
    },
}

impl<'g, 'bytes, R: Role> Modules<'g, 'bytes, R> {
    /// Returns the modules of `graph`, whose root packages are `roots`, in a
    /// session that follows imports up to `point`: grimp holds an external
    /// package for an import that the session follows, and for no other.
    #[must_use]
    pub(crate) fn of(graph: &'g Graph<'bytes, R>, roots: &[String], point: Point) -> Self {
        let mut files = BTreeMap::new();
        let mut names = BTreeMap::new();
        let mut folders = BTreeMap::new();
        for file in graph.files() {
            let (Some(path), Some(module)) = (graph.path(file), graph.module(file)) else {
                continue;
            };
            files.insert(module.to_owned(), file);
            names.insert(file, module.to_owned());
            let parts: Vec<&str> = module.split('.').collect();
            let mut folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
            let own = path.ends_with("/__init__.py") || path == "__init__.py";
            let mut take = if own {
                parts.len()
            } else {
                parts.len().saturating_sub(1)
            };
            while take > 0 {
                let package = parts.get(..take).unwrap_or_default().join(".");
                folders.entry(package).or_insert_with(|| folder.to_owned());
                folder = folder.rsplit_once('/').map_or("", |(above, _)| above);
                take -= 1;
            }
        }
        let followed: BTreeSet<ExternalId<R>> = graph
            .files()
            .flat_map(|file| graph.externals_from(file))
            .filter(|edge| point.includes(edge.loads))
            .map(|edge| edge.package)
            .collect();
        let externals: BTreeMap<String, ExternalId<R>> = followed
            .into_iter()
            .filter_map(|package| Some((graph.external_name(package)?.to_owned(), package)))
            .collect();
        let held = Names::of(
            files
                .keys()
                .chain(folders.keys().filter(|name| roots.contains(name)))
                .cloned(),
        );
        let places = names
            .iter()
            .filter_map(|(file, name)| Some((*file, held.place(name)?)))
            .collect();
        let outside = Names::of(externals.keys().cloned());
        Self {
            graph,
            files,
            names,
            folders,
            externals,
            held,
            places,
            outside,
        }
    }

    /// Returns the graph.
    #[must_use]
    pub(crate) const fn graph(&self) -> &'g Graph<'bytes, R> {
        self.graph
    }

    /// Returns whether the codebase holds the module `name` as grimp
    /// does: a module of a file, or a root package whose folder has none,
    /// as a graph recorded from one of import-linter's tests may lack it.
    #[must_use]
    pub(crate) fn holds(&self, name: &str) -> bool {
        self.held.place(name).is_some()
    }

    /// Returns whether the codebase holds `name` as a package, whose folder
    /// may come to hold more modules.
    #[must_use]
    pub(crate) fn package(&self, name: &str) -> bool {
        self.folders.contains_key(name)
    }

    /// Returns whether grimp's graph holds `name`: a module that the
    /// codebase holds, or an external package that an import which the
    /// session follows reaches.
    #[must_use]
    pub(crate) fn present(&self, name: &str) -> bool {
        self.holds(name) || self.external(name).is_some()
    }

    /// Returns the external package `name`, where an import that the session
    /// follows reaches it.
    #[must_use]
    pub(crate) fn external(&self, name: &str) -> Option<ExternalId<R>> {
        self.externals.get(name).copied()
    }

    /// Returns the module name of `file`.
    #[must_use]
    pub(crate) fn name(&self, file: FileId<R>) -> Option<&str> {
        self.names.get(&file).map(String::as_str)
    }

    /// Returns the file of the module `name`.
    #[must_use]
    pub(crate) fn file(&self, name: &str) -> Option<FileId<R>> {
        self.files.get(name).copied()
    }

    /// Returns the names that `expression` names: itself where it has no
    /// wildcard, whether or not grimp's graph holds it, as import-linter
    /// reads it; else each module of the codebase whose name matches it,
    /// and then each external package, both in the order of their names.
    #[must_use]
    pub(crate) fn expand(&self, expression: &Expression) -> Vec<String> {
        if !expression.is_wild() {
            return vec![expression.0.clone()];
        }
        let pattern: Vec<&str> = expression.parts().collect();
        [&self.held, &self.outside]
            .into_iter()
            .flat_map(|names| {
                let places = names.matching(&pattern).into_iter();
                places.filter_map(|place| names.get(place))
            })
            .map(str::to_owned)
            .collect()
    }

    /// Returns what `expression` names, among the modules that the
    /// codebase holds and the external packages: its own text where it has
    /// no wildcard, whether or not either holds it; else each module and
    /// each external package whose name matches it.
    #[must_use]
    pub(crate) fn matched<'m>(&'m self, expression: &'m Expression) -> Matched<'m> {
        if !expression.is_wild() {
            return Matched::Itself(&expression.0);
        }
        let pattern: Vec<&str> = expression.parts().collect();
        Matched::Among {
            held: self.held.matching(&pattern),
            outside: self
                .outside
                .matching(&pattern)
                .into_iter()
                .filter_map(|place| self.outside.get(place))
                .collect(),
        }
    }

    /// Returns the children of the package `name` that the codebase holds,
    /// in the order of their names.
    #[must_use]
    pub(crate) fn children(&self, name: &str) -> Vec<String> {
        let prefix = format!("{name}.");
        self.held
            .from(&prefix)
            .iter()
            .map_while(|held| held.strip_prefix(&prefix))
            .filter(|rest| !rest.contains('.'))
            .map(|rest| format!("{prefix}{rest}"))
            .collect()
    }

    /// Returns the selector text of the module `name`: in `Scope::Package`, its
    /// folder, where it is one; else its file. None where the codebase
    /// holds neither.
    #[must_use]
    pub(crate) fn text(&self, name: &str, scope: Scope) -> Option<String> {
        let folder = self.folders.get(name).filter(|_| scope == Scope::Package);
        if let Some(folder) = folder {
            return Some(format!("\"//{folder}\""));
        }
        let path = self.graph.path(self.file(name)?)?;
        Some(format!("\"//{path}\""))
    }

    /// Returns the selector text of `name`, as [`Modules::text`] gives a
    /// module's, or of the external package so named, which an import may
    /// reach and which imports nothing.
    #[must_use]
    pub(crate) fn imported(&self, name: &str, scope: Scope) -> Option<String> {
        let package = || self.external(name).map(|_| format!("ext:{name}"));
        self.text(name, scope).or_else(package)
    }

    /// Returns whether `file` is of the module `name`: the module's own
    /// file, or, in `Scope::Package`, any file of its folder.
    #[must_use]
    pub(crate) fn of_module(&self, file: FileId<R>, name: &str, scope: Scope) -> bool {
        if self.file(name) == Some(file) {
            return true;
        }
        let Some(own) = self.name(file) else {
            return false;
        };
        scope == Scope::Package
            && own
                .strip_prefix(name)
                .is_some_and(|rest| rest.starts_with('.'))
    }
}

impl Matched<'_> {
    /// Returns whether the module of `file` among `modules` is one that
    /// this names.
    #[must_use]
    pub(crate) fn names_file<R: Role>(
        &self,
        modules: &Modules<'_, '_, R>,
        file: FileId<R>,
    ) -> bool {
        match self {
            Matched::Itself(name) => modules.name(file) == Some(*name),
            Matched::Among { held, .. } => modules
                .places
                .get(&file)
                .is_some_and(|place| held.contains(place)),
        }
    }

    /// Returns whether the external package `package` is one that this
    /// names.
    #[must_use]
    pub(crate) fn names_package(&self, package: &str) -> bool {
        match self {
            Matched::Itself(name) => *name == package,
            Matched::Among { outside, .. } => outside.contains(package),
        }
    }
}
