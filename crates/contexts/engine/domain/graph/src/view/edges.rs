// SPDX-License-Identifier: MIT OR Apache-2.0
//! A view: a frozen graph read as the certain graph or the possible one, followed up to a point and of a set of mechanisms.

use std::sync::Arc;

use super::cut::Cut;
use super::followed::Followed;
use super::point::Point;
use crate::edge::{Certainty, Edge, Loads, Manner, Means};
use crate::graph::{External, Graph};
use crate::id::{FileId, MechanismId, Role};
use crate::kind::Kind;
use crate::row::Row;
use crate::select::Set;

/// A view of a frozen graph: the certain graph or the possible one,
/// followed up to a point and of a set of mechanisms.
///
/// The view holds the graph's files, all of them, and follows some of its
/// edges: on the certain graph the certain edges alone, on the possible
/// graph every edge; of those, the edges whose hop word the point includes
/// and whose mechanism is named, or of any mechanism where none is named.
/// A view of the source files alone follows an edge only between two
/// source files, and a view within a set only between two files of the
/// set; either follows an edge into an external package from such a file
/// alone, where it follows those at all.
#[derive(Clone, Debug)]
pub struct View<'bytes, R: Role> {
    /// The graph.
    graph: Graph<'bytes, R>,
    /// Which of the two graphs is read.
    certainty: Certainty,
    /// The point that the edges are followed up to.
    point: Point,
    /// The mechanisms named that the graph holds, in their order; none
    /// where every mechanism is followed.
    named: Option<Vec<MechanismId<R>>>,
    /// The means of the edges into external packages whose mechanism is
    /// named, or every means where none is.
    means: [Option<Means>; Means::ALL.len()],
    /// Which files an edge is followed between.
    among: Among<R>,
    /// The edges that the view does not follow, where it has a cut.
    cut: Option<Arc<Cut<R>>>,
}

/// The files that a view follows an edge between.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Among<R: Role> {
    /// Every file of the graph.
    Files,
    /// The source files alone.
    Sources,
    /// The files of a set alone, of either kind.
    Named(Row<FileId<R>>),
}

impl<'bytes, R: Role> Graph<'bytes, R> {
    /// Returns the view of the graph read at `certainty`, the certain
    /// graph or the possible one, that follows what `followed` says. A
    /// label named that no edge of the graph is known by names no edge.
    #[must_use]
    pub fn view(&self, certainty: Certainty, followed: &Followed) -> View<'bytes, R> {
        let labels = followed.labels();
        let named_out = |means: &Means| {
            labels.len() == 0 || followed.labels().any(|label| label == means.mechanism())
        };
        let means = Means::ALL.map(|means| Some(means).filter(named_out));
        let named =
            (labels.len() > 0).then(|| labels.filter_map(|label| self.mechanism(label)).collect());
        View {
            graph: *self,
            certainty,
            point: followed.point(),
            named,
            means,
            among: Among::Files,
            cut: None,
        }
    }
}

impl<'bytes, R: Role> View<'bytes, R> {
    /// Returns the same view of the graph's source files alone: it follows
    /// an edge only where both its files are source files, so a test file
    /// reaches itself and nothing else, and nothing else reaches it.
    #[must_use]
    pub fn sources(self) -> Self {
        Self {
            among: Among::Sources,
            ..self
        }
    }

    /// Returns the same view of the files of `set` alone, of either kind,
    /// in place of the files that it held: it follows an edge only where
    /// both its files are of the set, so a file outside it reaches itself
    /// and nothing else, and nothing else reaches it. Of a set of units,
    /// its files are taken; its external packages are no files, and none
    /// is taken.
    #[must_use]
    pub fn within(self, set: &Set<R>) -> Self {
        let files = set.files(&self.graph).collect();
        self.within_files(files)
    }

    /// Returns the same view of `files` alone, as [`View::within`] does.
    pub(crate) fn within_files(self, files: Row<FileId<R>>) -> Self {
        Self {
            among: Among::Named(files),
            ..self
        }
    }

    /// Returns the same view without the edges that `cut` holds: it follows
    /// no edge from a file to a file, nor into an external package, that
    /// the cut gives by its two ends, and every other edge that it followed
    /// (1.35 of `docs/spec/rules.md`). A cut that holds no edge leaves the
    /// view as it was, and one given to a view that has a cut adds to it.
    #[must_use]
    pub fn without(self, cut: &Cut<R>) -> Self {
        if cut.is_empty() {
            return self;
        }
        let cut = match &self.cut {
            Some(held) => held.and(cut),
            None => cut.clone(),
        };
        Self {
            cut: Some(Arc::new(cut)),
            ..self
        }
    }

    /// Returns whether the view follows no edge from `from` to the file
    /// `to`, for its cut alone.
    pub(crate) fn cuts(&self, from: FileId<R>, to: FileId<R>) -> bool {
        self.cut.as_ref().is_some_and(|cut| cut.cuts(from, to))
    }

    /// Returns whether the view's cut holds an edge from `file`.
    pub(crate) fn cuts_from(&self, file: FileId<R>) -> bool {
        self.cut.as_ref().is_some_and(|cut| cut.leaves(file))
    }

    /// Returns whether the view's cut holds an edge between two files that
    /// goes to `file`.
    pub(crate) fn cuts_into(&self, file: FileId<R>) -> bool {
        self.cut.as_ref().is_some_and(|cut| cut.enters(file))
    }

    /// Returns the same view read at `certainty`.
    pub(crate) fn at(&self, certainty: Certainty) -> Self {
        Self {
            certainty,
            ..self.clone()
        }
    }

    /// Returns which of the two graphs the view reads.
    #[must_use]
    pub const fn certainty(&self) -> Certainty {
        self.certainty
    }

    /// Returns the point up to which an edge into an external package is
    /// followed, from a file that the view holds; none where the view
    /// names mechanisms and that of no such edge (3.17 of
    /// `docs/spec/selector.md`).
    pub(crate) fn outward(&self) -> Option<Point> {
        self.means.iter().any(Option::is_some).then_some(self.point)
    }

    /// Returns the graph that the view reads.
    #[must_use]
    pub const fn graph(&self) -> Graph<'bytes, R> {
        self.graph
    }

    /// Returns the graph that the view reads, borrowed: a walk asks it of
    /// each file that it meets, and a graph is some hundreds of bytes to
    /// copy.
    pub(crate) const fn graph_borrowed(&self) -> &Graph<'bytes, R> {
        &self.graph
    }

    /// Returns whether the view follows `edge`, an edge of its graph.
    #[must_use]
    pub fn follows(&self, edge: &Edge<R>) -> bool {
        self.reads(edge.certainty, edge.loads, edge.mechanism)
            && self.holds(edge.from)
            && self.holds(edge.to)
            && !self.cuts(edge.from, edge.to)
    }

    /// Returns whether the view follows an edge of `manner` between two
    /// files that it holds.
    pub(crate) fn reads_manner(&self, manner: Manner) -> bool {
        let mechanism = MechanismId::new(u32::from(manner.mechanism));
        self.reads(manner.certainty, manner.loads, mechanism)
    }

    /// Returns whether the view, of the certain graph, follows no edge of
    /// `manner` for its certainty alone: the view of the possible graph
    /// that follows the same would follow it between two files that it
    /// holds.
    pub(crate) fn passes_over(&self, manner: Manner) -> bool {
        let mechanism = MechanismId::new(u32::from(manner.mechanism));
        self.certainty == Certainty::Certain
            && manner.certainty == Certainty::Possible
            && self.admits(manner.loads, mechanism)
    }

    /// Returns whether the view follows an edge of `certainty`, `loads` and
    /// `mechanism` between two files that it holds.
    fn reads(&self, certainty: Certainty, loads: Loads, mechanism: MechanismId<R>) -> bool {
        self.reads_certainty(certainty) && self.admits(loads, mechanism)
    }

    /// Returns whether an edge of `certainty` is of the graph that the view
    /// reads: a certain one of either graph, a possible one of the possible.
    pub(crate) const fn reads_certainty(&self, certainty: Certainty) -> bool {
        match (self.certainty, certainty) {
            (Certainty::Certain, Certainty::Possible) => false,
            (Certainty::Certain | Certainty::Possible, Certainty::Certain)
            | (Certainty::Possible, Certainty::Possible) => true,
        }
    }

    /// Returns whether the point includes `loads` and `mechanism` is named,
    /// or every mechanism is.
    fn admits(&self, loads: Loads, mechanism: MechanismId<R>) -> bool {
        let named = self
            .named
            .as_ref()
            .is_none_or(|named| named.binary_search(&mechanism).is_ok());
        self.point.includes(loads) && named
    }

    /// Returns whether the view follows edges from and to `file`: any file,
    /// a source file alone in a view of the source files, or a file of the
    /// set alone in a view within a set.
    pub(crate) fn holds(&self, file: FileId<R>) -> bool {
        match &self.among {
            Among::Files => true,
            Among::Sources => self.graph.kind(file) == Some(Kind::Source),
            Among::Named(files) => files.contains(file),
        }
    }

    /// Returns the edges that the view follows from `file`, in the graph's
    /// order, that of its edge rows.
    pub fn edges_from(
        &self,
        file: FileId<R>,
    ) -> impl Iterator<Item = Edge<R>> + use<'_, 'bytes, R> {
        self.graph
            .edges_from(file)
            .filter(|edge| self.follows(edge))
    }

    /// Returns the edges that the view follows to `file`, in the graph's
    /// order, that of the target sets that hold it and of their edge rows.
    pub fn edges_to(&self, file: FileId<R>) -> impl Iterator<Item = Edge<R>> + use<'_, 'bytes, R> {
        self.graph.edges_to(file).filter(|edge| self.follows(edge))
    }

    /// Returns the edges from `file` into external packages that the view
    /// follows, by their package, then their hop word and then their means:
    /// up to its point, of the mechanisms that it names or of every one, on
    /// the certain graph the certain ones alone, and none from a file that
    /// it does not hold (3.17 of `docs/spec/selector.md`).
    pub fn externals_from(
        &self,
        file: FileId<R>,
    ) -> impl Iterator<Item = External<R>> + use<'bytes, R> {
        let follows = self.follows_out(self.outward(), file);
        self.graph.externals_from(file).filter(follows)
    }

    /// Returns whether a walk on the view that follows the edges into
    /// external packages up to `outward` follows such an edge from `file`:
    /// none where `outward` is none, none from a file that the view does not
    /// hold, and otherwise each whose hop word the point includes, whose
    /// mechanism is named, or none is, and that is of the graph read. The
    /// one place that says which of those edges a view follows.
    pub(crate) fn follows_out(
        &self,
        outward: Option<Point>,
        file: FileId<R>,
    ) -> impl Fn(&External<R>) -> bool + use<R> {
        let admits = self.admits_out(outward, file);
        let possible = self.reads_certainty(Certainty::Possible);
        move |edge| admits(edge) && (possible || edge.means.certainty() == Certainty::Certain)
    }

    /// Returns whether a walk on the view that follows the edges into
    /// external packages up to `outward`, as [`View::follows_out`] says,
    /// follows such an edge from `file` on the possible graph: where the
    /// view is of the certain graph, one so admitted and not followed is
    /// left for its certainty alone.
    pub(crate) fn admits_out(
        &self,
        outward: Option<Point>,
        file: FileId<R>,
    ) -> impl Fn(&External<R>) -> bool + use<R> {
        let outward = outward.filter(|_| self.holds(file));
        let cut = self.cut.clone().filter(|cut| cut.leaves(file));
        let named = self.means;
        move |edge| {
            outward.is_some_and(|point| point.includes(edge.loads))
                && named.contains(&Some(edge.means))
                && cut
                    .as_ref()
                    .is_none_or(|cut| !cut.cuts_out(edge.from, edge.package))
        }
    }
}
