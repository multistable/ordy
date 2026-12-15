// SPDX-License-Identifier: MIT OR Apache-2.0
//! One graph with what each glob and kind of the selectors asked of it names, each found once, so that a pattern that many selectors share costs its files once and not once for each (1.2 and 1.8 to 1.12 of `docs/spec/selector.md`).

use std::cell::RefCell;
use std::collections::BTreeMap;

use super::among;
use super::evaluate::{Binding, Signs, Unbound};
use super::selector::Selector;
use super::set::Set;
use crate::graph::Graph;
use crate::id::{FileId, Role};
use crate::kind::Kind;
use crate::row::Row;

/// An atom whose files a graph gives whatever the reading, the member in
/// hand and the universe, which are each applied to what it names after.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Atom {
    /// A path or a glob, from the top.
    Path(String),
    /// A kind.
    Kind(Kind),
}

/// A graph, with the files that each glob and kind of the selectors asked
/// of it names, found the first time that one is asked and kept, a path
/// with no `*` found by its binary searches each time: a selector asked
/// through it names what [`Selector::set`] and [`Selector::set_within`]
/// name.
///
/// # Examples
///
/// ```
/// use ordy_graph::{Atoms, Builder, Certainty, Followed, Graph, Head, Kind, Point, Selector, Signs};
///
/// let mut builder = Builder::default();
/// for path in ["shop/a/const.py", "shop/b/const.py", "shop/b/api.py"] {
///     builder.file(path, Kind::Source);
/// }
/// let snapshot = builder.freeze()?;
/// let graph: Graph<'_, Head> = Graph::of(&snapshot);
/// let followed = Followed::up_to(Point::Mentioned);
/// let signs = Signs { positive: Certainty::Certain, negative: Certainty::Possible, followed: &followed };
///
/// let atoms = Atoms::of(&graph);
/// let of_b = Selector::read("//shop/*/const.py except //shop/b", "")?;
/// let named = atoms.set(&of_b, signs, None)?;
///
/// let paths: Vec<_> = named.files(&graph).filter_map(|file| graph.path(file)).collect();
/// assert_eq!(paths, ["shop/a/const.py"]);
/// assert_eq!(named, of_b.set(&graph, signs, None)?);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct Atoms<'bytes, R: Role> {
    /// The graph.
    graph: Graph<'bytes, R>,
    /// The files of each atom asked so far.
    found: RefCell<BTreeMap<Atom, Row<FileId<R>>>>,
}

impl<'bytes, R: Role> Atoms<'bytes, R> {
    /// Returns `graph`, no atom of it asked yet.
    #[must_use]
    pub const fn of(graph: &Graph<'bytes, R>) -> Self {
        Self {
            graph: *graph,
            found: RefCell::new(BTreeMap::new()),
        }
    }

    /// Returns the graph.
    #[must_use]
    pub const fn graph(&self) -> &Graph<'bytes, R> {
        &self.graph
    }

    /// Returns the set that `selector` names on the graph, as
    /// [`Selector::set`] gives it.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] as [`Selector::set`] does.
    pub fn set(
        &self,
        selector: &Selector,
        signs: Signs<'_>,
        binding: Option<Binding<'_, R>>,
    ) -> Result<Set<R>, Unbound> {
        selector.asked(&self.graph, signs, binding, Some(self))
    }

    /// Returns the set that `selector` names on the graph of the files of
    /// `universe` alone, as [`Selector::set_within`] gives it.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] as [`Selector::set`] does.
    pub fn set_within(
        &self,
        selector: &Selector,
        signs: Signs<'_>,
        binding: Option<Binding<'_, R>>,
        universe: &Set<R>,
    ) -> Result<Set<R>, Unbound> {
        selector.asked_within(&self.graph, signs, binding, (universe, Some(self)))
    }

    /// Returns the files that `atom` names on the graph: kept, or found and
    /// kept; a path with no `*`, which a few binary searches find, is found
    /// each time and never kept, so that the memory kept is the globs' and
    /// the kinds' alone.
    pub(super) fn files(&self, atom: Atom) -> Row<FileId<R>> {
        if let Atom::Path(path) = &atom
            && !path.contains('*')
        {
            return named(&self.graph, &atom);
        }
        if let Some(files) = self.found.borrow().get(&atom) {
            return files.clone();
        }
        let files = named(&self.graph, &atom);
        self.found.borrow_mut().insert(atom, files.clone());
        files
    }
}

/// Returns the files that `atom` names on `graph`: a path's own file and the
/// files under it, a glob's files, or the files of a kind.
pub(super) fn named<R: Role>(graph: &Graph<'_, R>, atom: &Atom) -> Row<FileId<R>> {
    match atom {
        Atom::Path(path) => among::named(graph, path).into_iter().collect(),
        Atom::Kind(kind) => graph
            .files()
            .filter(|file| graph.kind(*file) == Some(*kind))
            .collect(),
    }
}
