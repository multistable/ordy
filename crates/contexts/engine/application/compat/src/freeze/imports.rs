// SPDX-License-Identifier: MIT OR Apache-2.0
//! The head's imports as import-linter's graph holds them, module to module: each import statement from a file to a file, by their modules, and each into an external package, by its name; those that load for types alone left out where the file follows the imports up to `loaded`. An ignored import is written only where it matches one of them that the file's root packages hold, since import-linter refuses the whole file for one that matches none.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Graph, IMPORT_STATEMENT, Point, Role};

use super::names::{Names, names_alone};
use super::sets::Modules;

/// The head's imports, module to module.
#[derive(Debug, Default)]
pub(super) struct Imports {
    /// The modules and external packages that each module imports.
    of: BTreeMap<String, BTreeSet<String>>,
    /// The modules that import each module or external package.
    by: BTreeMap<String, BTreeSet<String>>,
}

impl Imports {
    /// Returns the imports of `graph`, the head's, whose modules are those
    /// of `names` that `read` takes, that import-linter follows where the
    /// file follows them up to `point`. An import of a file below a package of
    /// `whole` that is no such module is one of that package's own module, as
    /// import-linter reads it where a file includes external packages.
    pub(super) fn of<R: Role>(
        (graph, names): (&Graph<'_, R>, &Names),
        point: Point,
        (read, whole): (impl Fn(&str) -> bool, &BTreeSet<String>),
    ) -> Self {
        let statement = graph.mechanism(IMPORT_STATEMENT);
        let mut imports = Self::default();
        let module = |file| {
            names
                .module(graph.path(file)?)
                .filter(|module| read(module))
        };
        let unread = |file| {
            let top = names.module(graph.path(file)?)?.split('.').next()?;
            whole.get(top).map(String::as_str)
        };
        for file in graph.files() {
            let Some(from) = module(file) else {
                continue;
            };
            let into = graph
                .edges_from(file)
                .filter(|edge| Some(edge.mechanism) == statement && point.includes(edge.loads))
                .filter_map(|edge| module(edge.to).or_else(|| unread(edge.to)));
            let outward = graph
                .externals_from(file)
                .filter(|entering| entering.is_by_a_statement() && point.includes(entering.loads))
                .filter_map(|entering| graph.external_name(entering.package));
            for to in into.chain(outward).filter(|to| *to != from) {
                imports
                    .of
                    .entry(from.to_owned())
                    .or_default()
                    .insert(to.to_owned());
                imports
                    .by
                    .entry(to.to_owned())
                    .or_default()
                    .insert(from.to_owned());
            }
        }
        imports
    }

    /// Returns the modules and external packages that `module` imports.
    pub(super) fn imported(&self, module: &str) -> impl Iterator<Item = &str> {
        self.of
            .get(module)
            .into_iter()
            .flatten()
            .map(String::as_str)
    }

    /// Returns the modules that import `module`, a module or an external
    /// package.
    pub(super) fn importing(&self, module: &str) -> impl Iterator<Item = &str> {
        self.by
            .get(module)
            .into_iter()
            .flatten()
            .map(String::as_str)
    }

    /// Returns each import, by its importer and what it imports.
    pub(super) fn each(&self) -> impl Iterator<Item = (&str, &str)> {
        self.of
            .iter()
            .flat_map(|(from, to)| to.iter().map(move |to| (from.as_str(), to.as_str())))
    }

    /// Returns whether an import matches the ignored import `source ->
    /// target`, each a module or a pattern of them, as import-linter
    /// matches one: each `*` one part, each `**` one part or more, and no
    /// module below what it names.
    pub(super) fn matched(&self, (source, target): (&str, &str)) -> bool {
        let imports = |to: &BTreeSet<String>| to.iter().any(|to| names_alone(target, to));
        if source.contains('*') {
            self.of
                .iter()
                .any(|(from, to)| names_alone(source, from) && imports(to))
        } else {
            self.of.get(source).is_some_and(imports)
        }
    }

    /// Returns the first import of every route from a module that `from`
    /// names to one that `to` names, or to an external package of it: each
    /// import out of a module of `from` into one that is of `to`, or that
    /// reaches one, by its importer and its imported.
    pub(super) fn cut(&self, from: &Modules, to: &Modules) -> BTreeSet<(String, String)> {
        let mut reaching: BTreeSet<&str> = self
            .by
            .keys()
            .filter(|module| to.holds(module) || to.external.contains(*module))
            .map(String::as_str)
            .collect();
        let mut next: Vec<&str> = reaching.iter().copied().collect();
        while let Some(module) = next.pop() {
            for importer in self.by.get(module).into_iter().flatten() {
                if reaching.insert(importer) {
                    next.push(importer);
                }
            }
        }
        self.of
            .iter()
            .filter(|(importer, _)| from.holds(importer))
            .flat_map(|(importer, imported)| {
                imported
                    .iter()
                    .filter(|imported| reaching.contains(imported.as_str()))
                    .map(|imported| (importer.clone(), imported.clone()))
            })
            .collect()
    }
}
