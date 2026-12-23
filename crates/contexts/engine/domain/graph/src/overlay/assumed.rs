// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a caller assumes of a frozen graph: imports cut, imports and files added, files removed, a file's edges and module name given whole or edges given beside its own, and what a dotted name gives.

use std::collections::{BTreeMap, BTreeSet};

use super::error::OverlayError;
use crate::link::{Entering, Missed, Row};
use crate::name::{is_dotted, is_missing_name};

/// What a dotted name gives in a graph overlaid, in place of what the
/// graph's table of names says of it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Gives {
    /// The files at these paths, each a file of the graph or one added: an
    /// import statement of the name names the one, or one of the several
    /// that bear it. None of them is the same as [`Gives::Nothing`].
    Files(BTreeSet<String>),
    /// A package with no file, through which modules are named.
    Package,
    /// Nothing: the table holds no entry of the name.
    Nothing,
}

/// What a caller assumes of a frozen graph: imports cut away, imports
/// added, files added that the graph does not hold, files that it holds
/// removed, the edges, the edges into external packages and the module
/// name of a file given whole, and what a dotted name gives.
///
/// A cut from `a` to `b` takes away every edge from the file `a` to the
/// file `b`, whatever its mechanism, its hop word and its certainty. An
/// import added from `a` to `b` is an edge, certain, at import, by an import
/// statement and with no line; a path that it names where the graph holds
/// no file is a file added. A file added is of the kind that its path gives,
/// as [`kind`](crate::kind()) reads it, and has no module name and no unit;
/// a file added that the graph holds is the graph's, as it is. The cuts are
/// taken from the graph's edges before the imports are added, so that a pair
/// both cut and added holds the edge added alone. A file whose edges are
/// given whole keeps none of the graph's: it has the edges given, with the
/// imports added from it. The overlay keeps each
/// thing once, in order, so that what is assumed never depends on the
/// order in which it was said. [`Graph::overlaid`](crate::Graph::overlaid)
/// writes the graph that it assumes.
///
/// A path is refused as it is said, [`OverlayError::NoPath`], where it is
/// no path of a file of a codebase: empty; opening or ending with `/`; with
/// an empty name, or a name `.` or `..`, between two `/`; or holding the
/// byte 0. A file and a folder at one path are refused where the overlay
/// is written, [`OverlayError::Nested`].
///
/// # Examples
///
/// ```
/// use ordy_graph::{Builder, Certainty, Graph, Head, Kind, Loads, Overlay};
///
/// let mut builder = Builder::default();
/// builder.file("app.py", Kind::Source);
/// builder.file("billing/ledger.py", Kind::Source);
/// builder.edge(
///     "app.py",
///     "billing/ledger.py",
///     Certainty::Certain,
///     Loads::AtImport,
///     "import statement",
///     None,
/// );
/// let snapshot = builder.freeze()?;
/// let graph: Graph<'_, Head> = Graph::of(&snapshot);
///
/// let mut overlay = Overlay::default();
/// overlay.cut("app.py", "billing/ledger.py")?;
/// overlay.add("app.py", "billing/refunds.py")?;
/// let overlaid = graph.overlaid(&overlay)?;
///
/// let assumed: Graph<'_, Head> = Graph::of(&overlaid);
/// let app = assumed.file("app.py").ok_or("the graph holds the file")?;
/// let loaded: Vec<_> = assumed
///     .edges_from(app)
///     .filter_map(|edge| assumed.path(edge.to))
///     .collect();
/// assert_eq!(loaded, ["billing/refunds.py"]);
/// assert_eq!(assumed.files().len(), 3);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Overlay {
    /// The pairs cut, each its two paths.
    pub(super) cuts: BTreeSet<(Box<str>, Box<str>)>,
    /// The imports added, each its two paths.
    pub(super) adds: BTreeSet<(Box<str>, Box<str>)>,
    /// The files added.
    pub(super) files: BTreeSet<Box<str>>,
    /// The files whose edges are given whole, each with its edges.
    pub(super) edges: BTreeMap<Box<str>, BTreeSet<Row>>,
    /// The files given edges beside those that they have, each with them.
    pub(super) beside: BTreeMap<Box<str>, BTreeSet<Row>>,
    /// The files whose edges into external packages are given whole, each
    /// with them.
    pub(super) entering: BTreeMap<Box<str>, BTreeSet<Entering>>,
    /// The files removed.
    pub(super) removed: BTreeSet<Box<str>>,
    /// The files whose module name is given, each with it, or with none.
    pub(super) modules: BTreeMap<Box<str>, Option<Box<str>>>,
    /// The dotted names whose giving is given, each with what it gives.
    pub(super) names: BTreeMap<Box<str>, Gives>,
    /// The files whose missing imports are given whole, each with them.
    pub(super) missing: BTreeMap<Box<str>, BTreeSet<Missed>>,
}

impl Overlay {
    /// Assumes away every edge from the file at `from` to the file at `to`.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::NoPath`] for `from` or `to`, the first of
    /// them that is no path of a file of a codebase; the overlay is then as
    /// it was.
    pub fn cut(&mut self, from: &str, to: &str) -> Result<(), OverlayError> {
        let pair = (path(from)?, path(to)?);
        self.cuts.insert(pair);
        Ok(())
    }

    /// Assumes an import from the file at `from` of the file at `to`:
    /// an edge, certain, at import, by an import statement and with no
    /// line; and each of the two files, where the graph holds none at its
    /// path.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::NoPath`] for `from` or `to`, the first of
    /// them that is no path of a file of a codebase; the overlay is then as
    /// it was.
    pub fn add(&mut self, from: &str, to: &str) -> Result<(), OverlayError> {
        let pair = (path(from)?, path(to)?);
        self.adds.insert(pair);
        Ok(())
    }

    /// Assumes a file at `path`, where the graph holds none there.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::NoPath`] where `path` is no path of a file of
    /// a codebase; the overlay is then as it was.
    pub fn file(&mut self, path: &str) -> Result<(), OverlayError> {
        let path = self::path(path)?;
        self.files.insert(path);
        Ok(())
    }

    /// Assumes that the file at `from` has the edges `edges`, each its
    /// target's path, its certainty, its hop word, its mechanism's label and
    /// its line, in place of every edge that the graph gives it, as a freeze
    /// keeps them (2.3 and 2.32 of `docs/spec/graph.md`); the imports added
    /// from it are added to them, and a cut from it cuts nothing. A path of
    /// them where the graph holds no file is a file added. Its edges into
    /// external packages, its missing imports and its module name stay the
    /// graph's, but where the overlay gives them too. Given twice, the edges
    /// given last are kept.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::NoPath`] for `from`, or else the first
    /// target of `edges`, that is no path of a file of a codebase; the
    /// overlay is then as it was.
    pub fn edges(&mut self, from: &str, edges: BTreeSet<Row>) -> Result<(), OverlayError> {
        let from = path(from)?;
        let targets: BTreeSet<&str> = edges.iter().map(|(to, ..)| to.as_str()).collect();
        for to in targets {
            path(to)?;
        }
        self.edges.insert(from, edges);
        Ok(())
    }

    /// Assumes that the file at `from` has the edges `edges` beside those
    /// that it has, the graph's or those given whole, each its target's
    /// path, its certainty, its hop word, its mechanism's label and its
    /// line; of an edge that it has and is given again, by its two files,
    /// its mechanism and its hop word, the certain one is kept and of one
    /// certainty the least line, as a freeze keeps an edge given twice (2.3
    /// and 2.32 of `docs/spec/graph.md`). A path of them where the graph
    /// holds no file is a file added; an edge into a file removed is cut.
    /// Given twice, the edges given last are kept.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::NoPath`] for `from`, or else the first
    /// target of `edges`, that is no path of a file of a codebase; the
    /// overlay is then as it was.
    pub fn beside(&mut self, from: &str, edges: BTreeSet<Row>) -> Result<(), OverlayError> {
        let from = path(from)?;
        let targets: BTreeSet<&str> = edges.iter().map(|(to, ..)| to.as_str()).collect();
        for to in targets {
            path(to)?;
        }
        self.beside.insert(from, edges);
        Ok(())
    }

    /// Assumes that the file at `from` has the edges into external packages
    /// `edges`, each the package's name, its hop word, its means and its line,
    /// in place of every one that the graph gives it, as a freeze keeps them:
    /// of one package, hop word and means given more than once, the least
    /// line, a line before none. Where the graph holds no file at `from`, it is a file
    /// added. A package that only the edges given away went into is named no
    /// more. Given twice, the edges given last are kept.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::NoPath`] where `from` is no path of a file of
    /// a codebase; the overlay is then as it was. A package that names none
    /// is refused where the overlay is written.
    pub fn externals(&mut self, from: &str, edges: BTreeSet<Entering>) -> Result<(), OverlayError> {
        let from = path(from)?;
        self.entering.insert(from, edges);
        Ok(())
    }

    /// Assumes that the graph holds no file at `path`: the file, its edges
    /// and every edge into it, its edges into external packages, its
    /// missing imports, its place in its unit and every name's giving of it
    /// go, and a name that gave it alone gives nothing, but where the
    /// overlay gives what the name gives. Nothing else that the overlay
    /// assumes may name the path, so that a file that a change edits is
    /// given its rows, its missing imports and its module name, and never
    /// removed and added back.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::NoPath`] where `path` is no path of a file of
    /// a codebase; the overlay is then as it was. A path at which the graph
    /// holds no file, or that another thing assumed names, is refused where
    /// the overlay is written.
    pub fn remove(&mut self, path: &str) -> Result<(), OverlayError> {
        let path = self::path(path)?;
        self.removed.insert(path);
        Ok(())
    }

    /// Assumes that the file at `path` has the module name `name`, or none,
    /// in place of the graph's; a module name gives its file besides, as a
    /// freeze keeps it ([`Builder::module`](crate::Builder::module)). Where
    /// the graph holds no file at `path`, it is a file added. Given twice,
    /// the name given last is kept.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::NoPath`] where `path` is no path of a file of
    /// a codebase, and [`OverlayError::NoName`] where `name` is no dotted
    /// name; the overlay is then as it was.
    pub fn module(&mut self, path: &str, name: Option<&str>) -> Result<(), OverlayError> {
        let path = self::path(path)?;
        let name = name.map(dotted).transpose()?;
        self.modules.insert(path, name);
        Ok(())
    }

    /// Assumes that the dotted name `name` gives what `gives` says, in
    /// place of what the graph's table of names says of it; each file whose
    /// module name is `name` is given by it besides, and a name that gives
    /// a file gives no package with no file, as a freeze keeps them. A path
    /// of the files given where the graph holds no file is a file added.
    /// Given twice, what is given last is kept.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::NoName`] where `name` is no dotted name, and
    /// [`OverlayError::NoPath`] for the first path of the files given that is
    /// no path of a file of a codebase; the overlay is then as it was. A
    /// name whose parent the table overlaid holds no entry of is refused
    /// where the overlay is written.
    pub fn gives(&mut self, name: &str, gives: Gives) -> Result<(), OverlayError> {
        let name = dotted(name)?;
        if let Gives::Files(paths) = &gives {
            for path in paths {
                self::path(path)?;
            }
        }
        self.names.insert(name, gives);
        Ok(())
    }

    /// Assumes that the file at `from` has the missing imports `missing`,
    /// each its name, its hop word, its line and how it fails, in place of
    /// every one that the graph gives it, as a freeze keeps them: of one
    /// name and hop word given more than once, the giving not caught and
    /// then the least line, with how each fails joined (2.35 of
    /// `docs/spec/graph.md`). Where the graph holds no file at `from`, it is
    /// a file added. Given twice, those given last are kept.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::NoPath`] where `from` is no path of a file of
    /// a codebase, and [`OverlayError::NoName`] for the first name that is
    /// no missing import's: a dotted name, or dots alone or before one; the
    /// overlay is then as it was. A name from the top whose first part has
    /// no entry in the table overlaid is refused where the overlay is
    /// written.
    pub fn missing(&mut self, from: &str, missing: BTreeSet<Missed>) -> Result<(), OverlayError> {
        let from = path(from)?;
        if let Some((name, ..)) = missing.iter().find(|(name, ..)| !is_missing_name(name)) {
            return Err(OverlayError::NoName { name: name.clone() });
        }
        self.missing.insert(from, missing);
        Ok(())
    }

    /// Returns whether the overlay assumes nothing: no cut, no import, no
    /// file added or removed, no file's edges, edges into external
    /// packages, missing imports or module name, and no name's giving.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        let given = self.edges.is_empty() && self.beside.is_empty();
        let given = given && self.entering.is_empty() && self.missing.is_empty();
        let named = self.removed.is_empty() && self.modules.is_empty() && self.names.is_empty();
        self.cuts.is_empty() && self.adds.is_empty() && self.files.is_empty() && given && named
    }

    /// Returns each path that the overlay names but in its removals: the
    /// ends of its cuts, and each path that [`Overlay::adding`] gives.
    pub(super) fn named(&self) -> impl Iterator<Item = &str> {
        let cut = self.cuts.iter().flat_map(|(from, to)| [&**from, &**to]);
        cut.chain(self.adding())
    }

    /// Returns each path that the overlay adds a file at where the graph
    /// holds none: the ends of its imports, its files added, the files
    /// whose edges are given, whole or beside theirs, and their targets, the files whose edges into
    /// external packages, missing imports or module names are given, and
    /// the files of its names.
    pub(super) fn adding(&self) -> impl Iterator<Item = &str> {
        let ends = self.adds.iter().flat_map(|(from, to)| [&**from, &**to]);
        let given = self
            .edges
            .iter()
            .chain(&self.beside)
            .flat_map(|(from, edges)| {
                let targets = edges.iter().map(|(to, ..)| to.as_str());
                std::iter::once(&**from).chain(targets)
            });
        let named = self.names.values().flat_map(|gives| match gives {
            Gives::Files(paths) => paths.iter().map(String::as_str).collect(),
            Gives::Package | Gives::Nothing => Vec::new(),
        });
        let files = self.files.iter().map(|path| &**path);
        let entering = self.entering.keys().map(|path| &**path);
        let modules = self.modules.keys().map(|path| &**path);
        let missing = self.missing.keys().map(|path| &**path);
        ends.chain(given)
            .chain(named)
            .chain(files)
            .chain(entering)
            .chain(modules)
            .chain(missing)
    }
}

/// Returns `text` as a dotted name: one or more parts, joined by dots, none
/// of them empty.
///
/// # Errors
///
/// Returns [`OverlayError::NoName`] with `text` where it is no such name.
fn dotted(text: &str) -> Result<Box<str>, OverlayError> {
    if is_dotted(text) {
        Ok(text.into())
    } else {
        Err(OverlayError::NoName {
            name: text.to_owned(),
        })
    }
}

/// Returns `text` as a path of a file of a codebase: the names of the
/// folders from its top down to the file, and the file's own, joined by `/`
/// (1.1 of `docs/spec/graph.md`), none of them empty, `.` or `..`, and no
/// byte 0 in any.
///
/// # Errors
///
/// Returns [`OverlayError::NoPath`] with `text` where it is no such path.
fn path(text: &str) -> Result<Box<str>, OverlayError> {
    let named = |name: &str| !matches!(name, "" | "." | "..") && !name.contains('\0');
    if text.split('/').all(named) {
        Ok(text.into())
    } else {
        Err(OverlayError::NoPath {
            path: text.to_owned(),
        })
    }
}
