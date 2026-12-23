// SPDX-License-Identifier: MIT OR Apache-2.0
//! A graph as it is given: its files and the kind of each, edges and units in the order given, what makes no graph, the graph followed up to a point, what its files name, its edges into external packages, and its source files or some of its files alone (1.1, 1.5, 2.3, 2.4, 2.11, 2.12, 2.15, 4.1 and 4.2 of `docs/spec/graph.md`, 1.10 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet};

use super::edges::{Certainty, EVERY, Edge, Edges, External, Followed, IMPORT_STATEMENT, Point};
use super::missing::{Declared, Missing};

/// A file, by its path from the codebase's top, its parts joined by `/`.
pub type File = String;

/// A set of files: each at most once, in the order of their paths.
pub type Files = BTreeSet<File>;

/// The kind of a file, read from its path alone (1.5, 1.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// A source file: every file that is no test file.
    Source,
    /// A test file: one of the codebase's tests, or a file kept with them.
    Test,
}

/// A unit: some of the graph's files, under a name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Unit {
    /// The unit's name.
    pub name: String,
    /// The unit's files, in the order given.
    pub files: Vec<File>,
}

impl Unit {
    /// Returns the unit `name` that holds `files`.
    #[must_use]
    pub fn new(name: &str, files: &[&str]) -> Self {
        Self {
            name: name.to_owned(),
            files: files.iter().map(|&file| file.to_owned()).collect(),
        }
    }
}

/// What makes no graph (4.2, 4.5): the first fault found, in the order given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Malformed {
    /// An edge goes from or to a path that is no file of the graph.
    Edge(File),
    /// A unit, by its name, holds a path that is no file of the graph.
    Unit(String, File),
    /// A file is in two units, the second named.
    Shared(File, String),
    /// Two units have this one name.
    Named(String),
    /// A path given as a test file is no file of the graph.
    Test(File),
    /// An edge into an external package goes from a path that is no file of
    /// the graph.
    External(File),
    /// A missing import, or a module name, is of a path that is no file of
    /// the graph.
    Missing(File),
}

/// A graph: its files, edges, units and test files, and its edges into
/// external packages, each list kept in the order given, so that an implementation that reads the order can be told
/// from one that does not; and, for a unit graph, that each file is joined
/// to every file of its own unit, whatever is followed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Graph {
    files: Vec<File>,
    edges: Vec<Edge>,
    units: Vec<Unit>,
    tests: Vec<File>,
    externals: Vec<External>,
    missing: Vec<Missing>,
    named: Files,
    joined: bool,
}

impl Graph {
    /// Returns the graph of `files`, `edges` and `units`, each file a source
    /// file.
    ///
    /// # Errors
    ///
    /// Returns what makes no graph: an edge whose end is no file, a unit
    /// that holds a path that is no file, a file in two units, or two units
    /// of one name.
    pub fn new(files: Vec<File>, edges: Vec<Edge>, units: Vec<Unit>) -> Result<Self, Malformed> {
        let known: Files = files.iter().cloned().collect();
        for edge in &edges {
            for end in [&edge.from, &edge.to] {
                if !known.contains(end) {
                    return Err(Malformed::Edge(end.clone()));
                }
            }
        }
        let mut names = Files::new();
        for unit in &units {
            if !names.insert(unit.name.clone()) {
                return Err(Malformed::Named(unit.name.clone()));
            }
        }
        let mut held: BTreeMap<&str, &str> = BTreeMap::new();
        for unit in &units {
            for file in &unit.files {
                if !known.contains(file) {
                    return Err(Malformed::Unit(unit.name.clone(), file.clone()));
                }
                if held
                    .insert(file, &unit.name)
                    .is_some_and(|other| other != unit.name)
                {
                    return Err(Malformed::Shared(file.clone(), unit.name.clone()));
                }
            }
        }
        Ok(Self::unchecked(files, edges, units))
    }

    /// Returns the same graph, its files at `tests` of the kind test and
    /// every other file a source file (1.5).
    ///
    /// # Errors
    ///
    /// Returns [`Malformed::Test`] where a path of `tests` is no file of the
    /// graph.
    pub fn with_tests(self, tests: Vec<File>) -> Result<Self, Malformed> {
        let known = self.file_set();
        if let Some(stray) = tests.iter().find(|test| !known.contains(*test)) {
            return Err(Malformed::Test(stray.clone()));
        }
        Ok(self.tested(tests))
    }

    /// Returns the same graph with `externals` as its edges into external
    /// packages, and no other (2.26).
    ///
    /// # Errors
    ///
    /// Returns [`Malformed::External`] where one goes from a path that is no
    /// file of the graph.
    pub fn with_externals(self, externals: Vec<External>) -> Result<Self, Malformed> {
        let known = self.file_set();
        if let Some(stray) = externals.iter().find(|edge| !known.contains(&edge.file)) {
            return Err(Malformed::External(stray.file.clone()));
        }
        Ok(self.leading_out(externals))
    }

    /// Returns the same graph with `externals`, known to go from its files,
    /// as its edges into external packages, and no other.
    pub(crate) fn leading_out(self, externals: Vec<External>) -> Self {
        Self { externals, ..self }
    }

    /// Returns the same graph with `missing` as its missing imports, and
    /// the files of `named` as those that have a module name (1.10 of
    /// `docs/spec/graph.md`), and no other.
    ///
    /// # Errors
    ///
    /// Returns [`Malformed::Missing`] where one is of a path that is no
    /// file of the graph.
    pub fn with_missing(self, missing: Vec<Missing>, named: Files) -> Result<Self, Malformed> {
        let known = self.file_set();
        let files = missing.iter().map(|import| &import.file).chain(&named);
        if let Some(stray) = files.into_iter().find(|file| !known.contains(*file)) {
            return Err(Malformed::Missing(stray.clone()));
        }
        Ok(self.writing(missing, named))
    }

    /// Returns the same graph with `missing` and `named`, known to be of
    /// its files, as [`Graph::with_missing`] gives them.
    pub(crate) fn writing(self, missing: Vec<Missing>, named: Files) -> Self {
        Self {
            missing,
            named,
            ..self
        }
    }

    /// Returns the graph of parts already known to make one, each file a
    /// source file.
    pub(crate) const fn unchecked(files: Vec<File>, edges: Vec<Edge>, units: Vec<Unit>) -> Self {
        Self {
            files,
            edges,
            units,
            tests: Vec::new(),
            externals: Vec::new(),
            missing: Vec::new(),
            named: Files::new(),
            joined: false,
        }
    }

    /// Returns the same graph, its files at `tests`, known to be files of
    /// it, of the kind test.
    pub(crate) fn tested(self, tests: Vec<File>) -> Self {
        Self { tests, ..self }
    }

    /// Returns the same graph with `edges`, known to join its files, in
    /// place of its own: the same files, units and kinds.
    pub(crate) fn with_edges(&self, edges: Vec<Edge>) -> Self {
        Self {
            edges,
            ..self.clone()
        }
    }

    /// Returns the graph of parts already known to make one, its files at
    /// `tests` of the kind test, each file joined to every file of its own
    /// unit at every point and with every set of mechanisms: a unit graph
    /// (4.3, 4.6).
    pub(crate) const fn joined(
        files: Vec<File>,
        edges: Vec<Edge>,
        units: Vec<Unit>,
        tests: Vec<File>,
    ) -> Self {
        Self {
            files,
            edges,
            units,
            tests,
            externals: Vec::new(),
            missing: Vec::new(),
            named: Files::new(),
            joined: true,
        }
    }

    /// Returns the files, in the order given.
    #[must_use]
    pub fn files(&self) -> &[File] {
        &self.files
    }

    /// Returns the edges, in the order given.
    #[must_use]
    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }

    /// Returns the units, in the order given.
    #[must_use]
    pub fn units(&self) -> &[Unit] {
        &self.units
    }

    /// Returns the edges into external packages, in the order given.
    #[must_use]
    pub fn externals(&self) -> &[External] {
        &self.externals
    }

    /// Returns the files of the kind test, in the order given.
    #[must_use]
    pub fn tests(&self) -> &[File] {
        &self.tests
    }

    /// Returns the missing imports, in the order given.
    #[must_use]
    pub fn missing(&self) -> &[Missing] {
        &self.missing
    }

    /// Returns the files that have a module name (1.10 of
    /// `docs/spec/graph.md`).
    #[must_use]
    pub const fn named_files(&self) -> &Files {
        &self.named
    }

    /// Returns the missing imports by which a file writes a missing name
    /// (1.16 of `docs/spec/selector.md`): those not caught, whose missing
    /// part is not looked up in a module, on whose way no file reaches one
    /// that installs names and that the tree does not declare an extension
    /// module, of a file that has a module name.
    pub fn writing_names(&self) -> impl Iterator<Item = &Missing> {
        self.missing.iter().filter(|import| {
            !import.caught
                && !import.in_a_module
                && !import.installed
                && import.declared == Declared::Nothing
                && self.named.contains(&import.file)
        })
    }

    /// Returns the set of the graph's files.
    #[must_use]
    pub fn file_set(&self) -> Files {
        self.files.iter().cloned().collect()
    }

    /// Returns the kind of `file`: a test file where the graph gives it as
    /// one, and otherwise a source file (1.5).
    #[must_use]
    pub fn kind(&self, file: &str) -> Kind {
        if self.tests.iter().any(|test| test == file) {
            Kind::Test
        } else {
            Kind::Source
        }
    }

    /// Returns the set of the graph's files of `kind`.
    #[must_use]
    pub fn files_of(&self, kind: Kind) -> Files {
        self.files
            .iter()
            .filter(|file| self.kind(file) == kind)
            .cloned()
            .collect()
    }

    /// Returns the graph of its source files alone: those files, the edges
    /// between them, the edges into external packages from them, and each
    /// unit with its source files, a unit graph still one (1.10 of
    /// `docs/spec/rules.md`).
    #[must_use]
    pub fn sources(&self) -> Self {
        self.within(&self.files_of(Kind::Source))
    }

    /// Returns the same graph without the edges that join two files of
    /// `files`, each pair a file and the file that it goes to, and without
    /// the edges into external packages of `packages`, each pair a file and
    /// a package's name: every edge between the two ends of a pair, whatever
    /// its mechanism, hop word and certainty (1.35 of `docs/spec/rules.md`);
    /// and without the missing imports of `missing`, each pair a file and
    /// the missing name that it writes (1.37 there).
    #[must_use]
    pub fn without(
        &self,
        files: &BTreeSet<(File, File)>,
        packages: &BTreeSet<(File, String)>,
        missing: &BTreeSet<(File, String)>,
    ) -> Self {
        Self {
            edges: self
                .edges
                .iter()
                .filter(|edge| !files.contains(&(edge.from.clone(), edge.to.clone())))
                .cloned()
                .collect(),
            externals: self
                .externals
                .iter()
                .filter(|edge| !packages.contains(&(edge.file.clone(), edge.package.clone())))
                .cloned()
                .collect(),
            missing: self
                .missing
                .iter()
                .filter(|import| !missing.contains(&(import.file.clone(), import.name.clone())))
                .cloned()
                .collect(),
            ..self.clone()
        }
    }

    /// Returns the graph of its files that are in `files` alone: those
    /// files, each of its kind, the edges between them, the edges into
    /// external packages from them, and each unit with its files among
    /// them, a unit graph still one (1.10 of `docs/spec/rules.md`).
    #[must_use]
    pub fn within(&self, files: &Files) -> Self {
        let held = |file: &File| files.contains(file);
        let kept = |list: &[File]| list.iter().filter(|file| held(file)).cloned().collect();
        Self {
            files: kept(&self.files),
            edges: self
                .edges
                .iter()
                .filter(|edge| held(&edge.from) && held(&edge.to))
                .cloned()
                .collect(),
            units: self
                .units
                .iter()
                .map(|unit| Unit {
                    name: unit.name.clone(),
                    files: kept(&unit.files),
                })
                .collect(),
            tests: kept(&self.tests),
            externals: self
                .externals
                .iter()
                .filter(|edge| held(&edge.file))
                .cloned()
                .collect(),
            missing: self
                .missing
                .iter()
                .filter(|import| held(&import.file))
                .cloned()
                .collect(),
            named: self
                .named
                .iter()
                .filter(|file| held(file))
                .cloned()
                .collect(),
            joined: self.joined,
        }
    }

    /// Returns the files of the unit `name`, and none where no unit has the
    /// name.
    #[must_use]
    pub fn unit_files(&self, name: &str) -> Files {
        self.units
            .iter()
            .filter(|unit| unit.name == name)
            .flat_map(|unit| unit.files.iter().cloned())
            .collect()
    }

    /// Returns the graph read at `certainty`, every edge followed: the
    /// certain graph's edges, or the possible graph's (2.4). An edge given as
    /// certain and as possible is in both (2.3).
    #[must_use]
    pub fn view(&self, certainty: Certainty) -> Edges {
        self.followed(certainty, &EVERY)
    }

    /// Returns the graph read at `certainty`, following the edges that
    /// `followed` follows: the certain or the possible graph of those edges
    /// (2.11), and on
    /// a unit graph each file joined to every file of its own unit (4.6).
    #[must_use]
    pub fn followed(&self, certainty: Certainty, followed: &Followed) -> Edges {
        let mut edges: Edges = self
            .edges
            .iter()
            .filter(|edge| certainty == Certainty::Possible || edge.certainty == Certainty::Certain)
            .filter(|edge| {
                #[cfg(test)]
                {
                    use super::edges::{Loads, Point};
                    use crate::rules::fault::{Fault, carries};
                    if carries(Fault::FollowsLaterAtImport)
                        && (followed.up_to, edge.loads) == (Point::AtImport, Loads::Later)
                    {
                        return true;
                    }
                }
                followed.follows(edge)
            })
            .map(|edge| (edge.from.clone(), edge.to.clone()))
            .collect();
        if self.joined {
            for unit in &self.units {
                for from in &unit.files {
                    edges.extend(unit.files.iter().map(|to| (from.clone(), to.clone())));
                }
            }
        }
        edges
    }

    /// Returns what the graph's files name up to `point`, read at
    /// `certainty`: its edges by an import statement of that certainty whose
    /// hop word the point includes (2.12, 2.15, 2.16). On a unit graph an
    /// import from a file of one unit to a file of a unit, the same unit
    /// included, is stood for by an edge from every file of the first to
    /// every file of the second, each named; a join that stands for no
    /// import names nothing (4.7).
    #[must_use]
    pub fn named(&self, certainty: Certainty, point: Point) -> Edges {
        self.edges
            .iter()
            .filter(|edge| certainty == Certainty::Possible || edge.certainty == Certainty::Certain)
            .filter(|edge| point.includes(edge.loads))
            .filter(|edge| {
                #[cfg(test)]
                {
                    use crate::rules::fault::{Fault, carries};
                    if carries(Fault::NamesAParentPackage) && edge.mechanism == "parent package" {
                        return true;
                    }
                }
                edge.mechanism == IMPORT_STATEMENT
            })
            .map(|edge| (edge.from.clone(), edge.to.clone()))
            .collect()
    }
}
