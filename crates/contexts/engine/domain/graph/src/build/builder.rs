// SPDX-License-Identifier: MIT OR Apache-2.0
//! The content of a graph as it is given: files, edges, units, module names, what dotted names give, edges into external packages and missing imports, in any order; and what is counted beside it, the statements that name the outside and the names that several files bear.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use super::ignored::Ignored;
use super::intern::Interner;
use super::sets::Sets;
use super::unresolved::UnresolvedCall;
use crate::edge::{Certainty, Loads, Means};
use crate::graph::Fails;
use crate::kind::Kind;
use crate::name::first_part;
use crate::stdlib::standard_library;

/// What was given of the kind of a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stated {
    /// Nothing: the path is named by an edge, a unit or a module name
    /// alone, and is no file.
    Nothing,
    /// One kind: the path is a file of that kind.
    One(Kind),
    /// Both kinds.
    Both,
}

/// Edges as they are given: one path's edges of one manner and line, one
/// into each path of a set; the path, the set and the label by their
/// numbers.
#[derive(Clone, Copy, Debug)]
pub(super) struct Drawn {
    /// The path that the edges go from.
    pub(super) from: u32,
    /// The set of the paths that they go to, by its number among the
    /// builder's sets.
    pub(super) to: u32,
    /// The label of its mechanism.
    pub(super) label: u32,
    /// How sure the graph is of it.
    pub(super) certainty: Certainty,
    /// When its target loads.
    pub(super) loads: Loads,
    /// The line of the statement that gives it; none where no statement
    /// does.
    pub(super) line: Option<NonZeroU32>,
}

/// An edge into an external package, or a missing import, as it is given.
#[derive(Clone, Debug)]
pub(super) struct Outside {
    /// The path of the file that it is of.
    pub(super) path: u32,
    /// The package's dotted name, or the missing import's name.
    pub(super) name: Box<str>,
    /// The hop word of where the file writes it.
    pub(super) loads: Loads,
    /// The line on which the file writes it; none where it has none.
    pub(super) line: Option<NonZeroU32>,
}

/// A statement as a builder counts it: its path's number, and its line
/// and column.
type Statement = (u32, (u32, u32));

/// What the statements given to a builder name outside the codebase,
/// counted by statement: each statement is known by its file and where it
/// starts, however many names it imports (2.18, 2.26 and 2.27 of
/// `docs/spec/graph.md`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Statements {
    /// How many statements name an external package.
    pub external: u64,
    /// For each external package, by its import root, how many statements
    /// name it.
    pub packages: BTreeMap<String, u64>,
    /// How many statements write a missing import.
    pub missing: u64,
    /// How many statements name an external package whose import root is
    /// of the standard library: a statement that names several of them is
    /// counted once, as it is in `external`.
    pub standard_library: u64,
}

/// How several files come to bear one name (2.53 of
/// `docs/spec/graph.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Way {
    /// They are the `__init__.py` files of one namespace package.
    NamespacePackage,
    /// They are a regular package or a module that several projects each
    /// hold.
    SeveralProjects,
}

/// A dotted name that several files bear, as a builder was given it
/// (2.53 of `docs/spec/graph.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Borne {
    /// Which of the two ways it is.
    pub way: Way,
    /// The paths of the files that bear the name, in their order.
    pub files: Vec<String>,
}

/// Takes the content of a graph in any order, and freezes it.
///
/// The files, the edges, the units and everything else may arrive in any
/// order, an edge before its files and a file twice: only what was given
/// counts, never when. [`Builder::freeze`] gives the snapshot, the same
/// bytes for the same content.
///
/// # Examples
///
/// ```
/// use ordy_graph::{Builder, Certainty, Graph, Head, Kind, Loads};
///
/// let mut builder = Builder::default();
/// builder.edge(
///     "app.py",
///     "billing/ledger.py",
///     Certainty::Certain,
///     Loads::AtImport,
///     "import statement",
///     None,
/// );
/// builder.file("billing/ledger.py", Kind::Source);
/// builder.file("app.py", Kind::Source);
/// let snapshot = builder.freeze()?;
///
/// let graph: Graph<'_, Head> = Graph::of(&snapshot);
/// let paths: Vec<_> = graph.files().filter_map(|file| graph.path(file)).collect();
/// assert_eq!(paths, ["app.py", "billing/ledger.py"]);
/// # Ok::<(), ordy_graph::BuildError>(())
/// ```
#[derive(Clone, Debug, Default)]
pub struct Builder {
    /// Every path that was given: by a file, an edge, a unit, a module
    /// name, a name that gives a file, an edge into an external package or
    /// a missing import.
    pub(super) paths: Interner,
    /// What was given of the kind of each path, at the path's number.
    pub(super) kinds: Vec<Stated>,
    /// Every label that an edge gave.
    pub(super) labels: Interner,
    /// The edges, one entry for each group of them given at once.
    pub(super) edges: Vec<Drawn>,
    /// Every set of paths that a group of edges goes to, each kept once.
    pub(super) sets: Sets,
    /// The units: each name, and its paths.
    pub(super) units: Vec<(Box<str>, Vec<u32>)>,
    /// The files' module names: each path, and the name given to it.
    pub(super) modules: Vec<(u32, Box<str>)>,
    /// What dotted names give: each name, with the path of the file that
    /// it gives, or none for a package with no file.
    pub(super) given: Vec<(Box<str>, Option<u32>)>,
    /// The edges into external packages, each named by its package's
    /// import root, with its means.
    pub(super) entering: Vec<(Outside, Means)>,
    /// The missing imports.
    pub(super) missing: Vec<(Outside, Fails)>,
    /// Each statement that names an external package: its path, where it
    /// starts, and the package's name. It is counted, and not frozen.
    pub(super) entered: Vec<(u32, (u32, u32), Box<str>)>,
    /// Each statement that writes a missing import: its path and where it
    /// starts. It is counted, and not frozen.
    pub(super) missed: Vec<Statement>,
    /// Each missing import whose file would stand at an ignored path, as
    /// given, with that path. It is kept beside the content, and not
    /// frozen.
    pub(super) ignoring: Vec<Ignored>,
    /// Each dotted name that was said to be a namespace package's. It is
    /// kept beside the content, and not frozen.
    pub(super) namespaces: BTreeSet<Box<str>>,
    /// What the declarations given write that gives no edge. It is kept
    /// beside the content, and not frozen.
    pub(super) declared: super::declared::Kept,
    /// Each call that loads a module whose name its file does not work
    /// out. It is kept beside the content, and not frozen.
    pub(super) unresolved: BTreeSet<UnresolvedCall>,
    /// Each dotted name that a file's lookups asked, by the file's path,
    /// with how it was asked. It is kept beside the content, and not
    /// frozen.
    pub(super) asks: BTreeSet<(Box<str>, Box<str>, super::asks::AskedBy)>,
    /// Whether more texts were given than a number of 4 bytes counts.
    pub(super) full: bool,
}

impl Builder {
    /// Gives the file at `path`, of `kind`. A file given twice is one file.
    pub fn file(&mut self, path: &str, kind: Kind) {
        let Some(at) = self.path(path).and_then(|path| usize::try_from(path).ok()) else {
            return;
        };
        if let Some(given) = self.kinds.get_mut(at) {
            *given = match *given {
                Stated::Nothing => Stated::One(kind),
                Stated::One(before) if before == kind => Stated::One(kind),
                Stated::One(_) | Stated::Both => Stated::Both,
            };
        }
    }

    /// Gives the file at `path` its module name, `name`, which the file
    /// bears: one or more parts joined by dots, none of them empty; and
    /// says with it that the name gives the file, since a file's module
    /// name is one of the names that give it. A file has one module name
    /// at most, and several files may bear one name. The name is kept as
    /// it is given, and nothing is read from the path.
    pub fn module(&mut self, path: &str, name: &str) {
        if let Some(path) = self.path(path) {
            self.modules.push((path, name.into()));
        }
    }

    /// Says that the dotted name `name` gives the file at `path`: a file
    /// that an import statement of that name names. A name may give
    /// several files, each said once; its parent, the name less its last
    /// part, gives something too; and several names may give one file, as
    /// its names under several roots do. Nothing is looked up here:
    /// whoever knows the codebase's roots and the orders of them that
    /// are allowed says what each name gives.
    pub fn gives(&mut self, name: &str, path: &str) {
        if let Some(path) = self.path(path) {
            self.given.push((name.into(), Some(path)));
        }
    }

    /// Says that the dotted name `name` gives a package with no file:
    /// folders through which modules are named, and to which no edge goes.
    /// A name that is also said to give a file gives that file, and no
    /// package with no file.
    pub fn package(&mut self, name: &str) {
        self.given.push((name.into(), None));
    }

    /// Says that the files that bear the dotted name `name` are the
    /// `__init__.py` files of one namespace package (2.53 of
    /// `docs/spec/graph.md`). It is kept for [`Builder::borne`], and not
    /// frozen.
    pub fn namespace(&mut self, name: &str) {
        self.namespaces.insert(name.into());
    }

    /// Returns each dotted name that several files were given as their
    /// module name, with the paths of those files in their order and with
    /// which way it is: a namespace package's where the name was said to
    /// be one, and a regular package or a module of several projects
    /// otherwise (2.53 of `docs/spec/graph.md`). A file given the name
    /// twice bears it once.
    #[must_use]
    pub fn borne(&self) -> BTreeMap<String, Borne> {
        let mut bearers: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for (path, name) in &self.modules {
            let files = bearers.entry(name).or_default();
            files.insert(self.paths.text(*path));
        }
        let borne = |(name, files): (&str, BTreeSet<&str>)| {
            let way = if self.namespaces.contains(name) {
                Way::NamespacePackage
            } else {
                Way::SeveralProjects
            };
            let files = files.into_iter().map(str::to_owned).collect();
            (name.to_owned(), Borne { way, files })
        };
        let several = bearers.into_iter().filter(|(_, files)| files.len() > 1);
        several.map(borne).collect()
    }

    /// Gives an edge from the file at `path` into the external package
    /// named `package`, a node that is no file, with the hop word `loads`
    /// of where its statement stands, and the `line` on which that
    /// statement starts, or none where no statement gives the edge. A
    /// package is named by one part that gives nothing, its import root;
    /// or by a dotted name of several parts, whose first part, its import
    /// root, gives something: a part that a namespace package lacks
    /// (2.26 of `docs/spec/graph.md`). An edge given twice is one edge,
    /// and keeps the least line that it was given with.
    pub fn external(&mut self, path: &str, package: &str, loads: Loads, line: Option<NonZeroU32>) {
        self.external_by(path, package, (loads, Means::Statement), line);
    }

    /// Gives an edge from the file at `path` into the external package
    /// named `package`, as [`Builder::external`] does, with the hop word of
    /// where the file names the package and the means by which it does: an
    /// import statement, a declaration of loads or a call that loads a
    /// module by its name (2.26, 2.74 and 2.85 of `docs/spec/graph.md`).
    /// Two edges of one file into one package are two where their hop words
    /// or their means are.
    pub fn external_by(
        &mut self,
        path: &str,
        package: &str,
        (loads, means): (Loads, Means),
        line: Option<NonZeroU32>,
    ) {
        if let Some(path) = self.path(path) {
            let given = Outside {
                path,
                name: package.into(),
                loads,
                line,
            };
            self.entering.push((given, means));
        }
    }

    /// Gives a missing import of the file at `path`: a name that a
    /// statement writes and that names something that does not exist,
    /// with the hop word `loads` of where it stands, and the `line` on
    /// which that statement starts, or none where no statement writes it.
    /// `name` is the dotted name that was looked up, or the name as it is
    /// written, with its dots, where none was, and is kept as it is given.
    /// The first part of a name from the top gives something: where that
    /// part gives nothing, the statement names an external package. One
    /// given twice is one missing import, and keeps the least line that a
    /// giving not caught gave, or, where each is caught, the least line of
    /// them all (2.35 of `docs/spec/graph.md`). `fails` says how it fails
    /// (2.60 to 2.62): one given twice is caught where both givings are,
    /// and each of the rest where either is.
    pub fn missing(
        &mut self,
        path: &str,
        name: &str,
        loads: Loads,
        line: Option<NonZeroU32>,
        fails: Fails,
    ) {
        if let Some(path) = self.path(path) {
            let given = Outside {
                path,
                name: name.into(),
                loads,
                line,
            };
            self.missing.push((given, fails));
        }
    }

    /// Gives a statement of the file at `path`, which starts at `at`, its
    /// line and its column, and which names the external package named
    /// `package`. A statement is counted once for each import root that
    /// it names, however often it is given (2.26 of
    /// `docs/spec/graph.md`).
    pub fn statement_entering(&mut self, path: &str, package: &str, at: (u32, u32)) {
        if let Some(path) = self.path(path) {
            self.entered.push((path, at, package.into()));
        }
    }

    /// Gives a statement of the file at `path`, which starts at `at`, its
    /// line and its column, and which writes a missing import, however
    /// many it writes (2.27 of `docs/spec/graph.md`).
    pub fn statement_missing(&mut self, path: &str, at: (u32, u32)) {
        if let Some(path) = self.path(path) {
            self.missed.push((path, at));
        }
    }

    /// Returns what the statements given name outside the codebase,
    /// counted by statement, a statement known by its file and where it
    /// starts, and a package by its import root, the first part of its
    /// name: the external packages of one import root are counted
    /// together.
    #[must_use]
    pub fn statements(&self) -> Statements {
        let external: BTreeSet<Statement> = self
            .entered
            .iter()
            .map(|(path, at, _)| (*path, *at))
            .collect();
        let mut packages: BTreeMap<&str, BTreeSet<Statement>> = BTreeMap::new();
        for (path, at, package) in &self.entered {
            let root = first_part(package);
            packages.entry(root).or_default().insert((*path, *at));
        }
        let library: BTreeSet<Statement> = self
            .entered
            .iter()
            .filter(|(_, _, package)| standard_library(first_part(package)))
            .map(|(path, at, _)| (*path, *at))
            .collect();
        let missed: BTreeSet<&Statement> = self.missed.iter().collect();
        let count = |set: usize| u64::try_from(set).unwrap_or(u64::MAX);
        Statements {
            external: count(external.len()),
            packages: packages
                .into_iter()
                .map(|(package, statements)| (package.to_owned(), count(statements.len())))
                .collect(),
            missing: count(missed.len()),
            standard_library: count(library.len()),
        }
    }

    /// Gives an edge from the file at `from` to the file at `to`, of
    /// `certainty`, whose target `loads` so, known by the mechanism whose
    /// label is `mechanism`, with the `line` of `from` on which the
    /// statement that gives it starts, or none where no statement gives
    /// it. An edge given twice is one edge, and one given as certain and
    /// as possible is certain. It keeps the least line among those that it
    /// was given with as it is kept, as certain where it is certain, and
    /// none where it was given so with none: no line is made up (2.32 and
    /// 2.33 of `docs/spec/graph.md`).
    pub fn edge(
        &mut self,
        from: &str,
        to: &str,
        certainty: Certainty,
        loads: Loads,
        mechanism: &str,
        line: Option<NonZeroU32>,
    ) {
        self.edges(from, &[to], certainty, loads, mechanism, line);
    }

    /// Gives an edge from the file at `from` to each file at `to`, each as
    /// [`Builder::edge`] gives one, all of `certainty`, `loads`,
    /// `mechanism` and `line`: so that one statement's edges into many
    /// files are kept as one entry and one set of the files, and a set
    /// that many files' statements go to is kept once. A graph given its
    /// edges one by one and in groups freezes to the same bytes. No file
    /// at `to` gives nothing, not even its label.
    pub fn edges(
        &mut self,
        from: &str,
        to: &[&str],
        certainty: Certainty,
        loads: Loads,
        mechanism: &str,
        line: Option<NonZeroU32>,
    ) {
        if to.is_empty() {
            return;
        }
        let label = self.labels.number(mechanism);
        let from = self.path(from);
        let mut targets = Vec::with_capacity(to.len());
        for path in to {
            targets.extend(self.path(path));
        }
        let (Some(from), Some(label)) = (from, label) else {
            self.full = true;
            return;
        };
        let Some(to) = self.sets.number(targets) else {
            self.full = true;
            return;
        };
        self.edges.push(Drawn {
            from,
            to,
            label,
            certainty,
            loads,
            line,
        });
    }

    /// Returns how many groups of edges were given, each one entry
    /// however many files it goes to, so that a test holds linking to
    /// giving a statement's edges into many files at once.
    #[cfg(test)]
    pub(crate) const fn groups(&self) -> usize {
        self.edges.len()
    }

    /// Returns how many sets of paths the groups of edges go to, each set
    /// kept once.
    #[cfg(test)]
    pub(crate) const fn sets(&self) -> usize {
        self.sets.len()
    }

    /// Gives the unit `name`, which holds the files at `files`.
    pub fn unit(&mut self, name: &str, files: &[&str]) {
        let files = files.iter().filter_map(|file| self.path(file)).collect();
        self.units.push((name.into(), files));
    }

    /// Returns the number of `path`, and notes where no number is left.
    pub(super) fn path(&mut self, path: &str) -> Option<u32> {
        let number = self.paths.number(path);
        if number.is_none() {
            self.full = true;
        }
        if self.kinds.len() < self.paths.len() {
            self.kinds.push(Stated::Nothing);
        }
        number
    }
}
