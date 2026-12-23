// SPDX-License-Identifier: MIT OR Apache-2.0
//! The witness from one set to another: the chain on the certain graph followed, and else on the possible one, each hop the first edge that joins its two nodes (3.5, 3.6 and 3.11 to 3.18 of `docs/spec/graph.md`).

use crate::edge::{Certainty, Edge, Loads};
use crate::graph::{External, Graph, MissingAt};
use crate::id::{ExternalId, FileId, Role};
use crate::row::Row;
use crate::select::Set;
use crate::view::{Followed, View};

use super::layers::{Search, Until};
use super::walk::{Nodes, Ways};

/// A node of a graph: a file, or an external package (2.26 of
/// `docs/spec/graph.md`). A file comes before a package, and two of one
/// sort compare by their ids, which is the order of their paths or of their
/// names (3.18).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Node<R: Role> {
    /// A file.
    File(FileId<R>),
    /// An external package.
    External(ExternalId<R>),
}

/// One hop of a chain: the edge that it shows (3.11, 3.17); or the missing
/// import that a breach of missing names shows, which no chain holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hop<R: Role> {
    /// An edge from a file to a file.
    File(Edge<R>),
    /// An edge from a file into an external package.
    External(External<R>),
    /// A missing import by which a file writes a missing name (1.16 of
    /// `docs/spec/selector.md`), which goes to no node: certain, or
    /// possible where its file would stand at an ignored path (2.68 of
    /// `docs/spec/graph.md`).
    Missing(MissingAt<R>),
}

impl<R: Role> Hop<R> {
    /// Returns the file that the hop leaves.
    #[must_use]
    pub const fn from(&self) -> FileId<R> {
        match self {
            Self::File(edge) => edge.from,
            Self::External(edge) => edge.from,
            Self::Missing(missing) => missing.from,
        }
    }

    /// Returns the node that the hop reaches; none for a missing import,
    /// since a missing name is no node of the graph.
    #[must_use]
    pub const fn to(&self) -> Option<Node<R>> {
        match self {
            Self::File(edge) => Some(Node::File(edge.to)),
            Self::External(edge) => Some(Node::External(edge.package)),
            Self::Missing(_) => None,
        }
    }

    /// Returns how sure the graph is of the edge that the hop shows.
    #[must_use]
    pub const fn certainty(&self) -> Certainty {
        match self {
            Self::File(edge) => edge.certainty,
            Self::Missing(missing) => missing.certainty,
            Self::External(edge) => edge.means.certainty(),
        }
    }

    /// Returns the hop word of the edge that the hop shows.
    #[must_use]
    pub const fn loads(&self) -> Loads {
        match self {
            Self::File(edge) => edge.loads,
            Self::External(edge) => edge.loads,
            Self::Missing(missing) => missing.loads,
        }
    }
}

/// The witness from one set to another: a chain, as its first node and its
/// hops (3.14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Witness<R: Role> {
    /// The first node of the chain, in the first set.
    pub start: Node<R>,
    /// Its hops, in the route's order: none where the start is in the
    /// second set.
    pub hops: Vec<Hop<R>>,
}

impl<R: Role> Witness<R> {
    /// Returns the last node of the chain, in the second set.
    #[must_use]
    pub fn end(&self) -> Node<R> {
        self.hops.last().and_then(Hop::to).unwrap_or(self.start)
    }

    /// Returns whether the chain is certain, each of its hops showing a
    /// certain edge, or possible (3.13).
    #[must_use]
    pub fn certainty(&self) -> Certainty {
        if self
            .hops
            .iter()
            .all(|hop| hop.certainty() == Certainty::Certain)
        {
            Certainty::Certain
        } else {
            Certainty::Possible
        }
    }

    /// Returns the chain's weakest hop word: the last, at import before
    /// later before for types only, of those that its hops show; none for
    /// a chain of no hop (3.13).
    #[must_use]
    pub fn weakest(&self) -> Option<Loads> {
        self.hops.iter().map(Hop::loads).max()
    }
}

impl<R: Role> Graph<'_, R> {
    /// Returns the witness from `from` to `to`, following what `followed`
    /// follows and avoiding `avoided`: the chain on the certain graph so
    /// followed where there is one, else on the possible graph so
    /// followed, else none (3.14 of `docs/spec/graph.md`). A route takes no
    /// step in `avoided`, a node between its first and its last (3.16),
    /// and ends at an external package by the edge into it, never passing
    /// through one (3.17). Of a set of units, its files are asked.
    #[must_use]
    pub fn witness(
        &self,
        from: &Set<R>,
        to: &Set<R>,
        followed: &Followed,
        avoided: &Set<R>,
    ) -> Option<Witness<R>> {
        self.view(Certainty::Possible, followed)
            .witness(from, to, avoided)
    }
}

impl<R: Role> View<'_, R> {
    /// Returns the witness from `from` to `to` on the view, avoiding
    /// `avoided`: the chain on the certain graph that the view follows where
    /// there is one, and on a view of the possible graph else the chain on
    /// the possible graph that it follows; else none (3.14 of
    /// `docs/spec/graph.md`). A route takes no step in `avoided`, a node
    /// between its first and its last (3.16), and ends at an external
    /// package by the edge into it, never passing through one (3.17). Of a
    /// set of units, its files are asked.
    #[must_use]
    pub fn witness(&self, from: &Set<R>, to: &Set<R>, avoided: &Set<R>) -> Option<Witness<R>> {
        let graph = self.graph();
        let (from, to, avoided) = (
            nodes(&graph, from),
            nodes(&graph, to),
            nodes(&graph, avoided),
        );
        self.readings().into_iter().find_map(|view| {
            let ways = Ways::of(view);
            Search::new(&ways, &from, &to, &avoided, Until::First).witness()
        })
    }

    /// Returns the witness from `from` to each node of `to` alone that it
    /// reaches on the view, avoiding `avoided`, each as
    /// [`View::witness`] gives it, in the order of their last nodes: a
    /// file before an external package, each in the order of its id.
    ///
    /// One search from `from` serves every node of `to` on each graph read,
    /// and each witness is then read back from its last node, so that its
    /// cost is the search's once and, for each node, its chain's hops. The
    /// possible graph is not searched where the search of the certain graph
    /// met no possible edge that it would follow, since it would reach the
    /// same nodes, nor where it left no node to reach. A hop is read from the
    /// edge rows of the file that it leaves, a target set's files found by
    /// binary search, so each hop costs that file's edge rows and not its
    /// edges.
    #[must_use]
    pub fn witnesses(&self, from: &Set<R>, to: &Set<R>, avoided: &Set<R>) -> Vec<Witness<R>> {
        self.searched(self.readings(), from, to, avoided)
    }

    /// Returns the chain from `from` to each node of `to` alone that it
    /// reaches on the view's own graph, the certain or the possible one,
    /// avoiding `avoided`, in the order of their last nodes (3.6 and 3.16
    /// of `docs/spec/graph.md`): on a view of the possible graph, the
    /// shortest route there and the first of the shortest, whether or not a
    /// route of certain edges joins the two, where [`View::witnesses`]
    /// gives that route first, as 3.2 of `docs/spec/rules.md` reads a
    /// chain on the graph of one reading. It is found as [`View::witnesses`] finds its witnesses, from one search.
    #[must_use]
    pub fn chains(&self, from: &Set<R>, to: &Set<R>, avoided: &Set<R>) -> Vec<Witness<R>> {
        self.searched(vec![self.clone()], from, to, avoided)
    }

    /// Returns the chain from `from` to each node of `to` that it reaches,
    /// avoiding `avoided`, on the first of `readings` that reaches it, from
    /// one search of each, in the order of their last nodes.
    fn searched(
        &self,
        readings: Vec<Self>,
        from: &Set<R>,
        to: &Set<R>,
        avoided: &Set<R>,
    ) -> Vec<Witness<R>> {
        let graph = self.graph();
        let (from, avoided) = (nodes(&graph, from), nodes(&graph, avoided));
        let mut left = nodes(&graph, to);
        let mut found = Vec::new();
        for view in readings {
            let ways = Ways::of(view);
            let search = Search::new(&ways, &from, &left, &avoided, Until::Every);
            let reached: Vec<Witness<R>> = left
                .0
                .iter()
                .map(Node::File)
                .chain(left.1.iter().map(Node::External))
                .filter(|node| search.reached(*node))
                .filter_map(|end| search.witness_to(end))
                .collect();
            let passed = search.passed_a_possible_edge();
            drop(search);
            for witness in &reached {
                match witness.end() {
                    Node::File(file) => left.0 = left.0.difference(&Row::from_iter([file])),
                    Node::External(package) => {
                        left.1 = left.1.difference(&Row::from_iter([package]));
                    }
                }
            }
            found.extend(reached);
            if !passed || left.0.iter().next().is_none() && left.1.iter().next().is_none() {
                break;
            }
        }
        found.sort_by_key(Witness::end);
        found
    }

    /// Returns the views that a witness reads in turn: the certain graph
    /// that the view follows, and on a view of the possible graph that
    /// view after it.
    fn readings(&self) -> Vec<Self> {
        match self.certainty() {
            Certainty::Certain => vec![self.clone()],
            Certainty::Possible => vec![self.at(Certainty::Certain), self.clone()],
        }
    }
}

/// Returns the files and the external packages of `set` on `graph`: its
/// own, or the files of its units.
fn nodes<R: Role>(graph: &Graph<'_, R>, set: &Set<R>) -> Nodes<R> {
    (set.files(graph).collect(), set.externals().collect())
}
