// SPDX-License-Identifier: MIT OR Apache-2.0
//! The witness from one set to another: the chain on the certain graph followed, and else on the possible one, each hop the first edge that joins its two nodes (3.5, 3.6 and 3.11 to 3.18 of `docs/spec/graph.md`).

use std::cmp::Ordering;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use crate::graph::{Certainty, File, Followed, Graph, IMPORT_STATEMENT, Loads, Mechanism};
use crate::selector::{Node, Nodes};

/// One hop of a chain: the edge that it shows, from a file to a file or into
/// an external package (3.11, 3.17).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Hop {
    /// The file that the edge goes from.
    pub from: File,
    /// The file or the external package that it goes to.
    pub to: Node,
    /// How sure the graph is of the edge shown.
    pub certainty: Certainty,
    /// The hop word of the edge shown.
    pub loads: Loads,
    /// The label of the edge's mechanism.
    pub mechanism: Mechanism,
}

/// The witness from one set to another: a chain, as a start and its hops
/// (3.14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Witness {
    /// The first node of the chain, in the first set.
    pub start: Node,
    /// Its hops, in the route's order: none where the start is in the
    /// second set.
    pub hops: Vec<Hop>,
}

impl Witness {
    /// Returns the last node of the chain, in the second set.
    #[must_use]
    pub fn end(&self) -> &Node {
        self.hops.last().map_or(&self.start, |hop| &hop.to)
    }

    /// Returns the chain's nodes, in the route's order.
    #[must_use]
    pub fn route(&self) -> Vec<Node> {
        std::iter::once(self.start.clone())
            .chain(self.hops.iter().map(|hop| hop.to.clone()))
            .collect()
    }

    /// Returns whether the chain is certain, each of its hops showing a
    /// certain edge, or possible (3.13).
    #[must_use]
    pub fn certainty(&self) -> Certainty {
        if self
            .hops
            .iter()
            .all(|hop| hop.certainty == Certainty::Certain)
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
        self.hops.iter().map(|hop| hop.loads).max()
    }
}

/// Edges between files and external packages, each a pair.
type Hops = BTreeSet<(Node, Node)>;

/// Returns the witness from `from` to `to` on `graph`, following what
/// `followed` follows and avoiding `avoided`: the chain on the certain graph
/// so followed where there is one, else on the possible graph so followed,
/// else none (3.14). A route takes no step in `avoided`, a node between its
/// first and its last (3.16), and ends at an external package by the edge
/// into it, never passing through one (3.17).
#[must_use]
pub fn witness(
    graph: &Graph,
    from: &Nodes,
    to: &Nodes,
    followed: &Followed,
    avoided: &Nodes,
) -> Option<Witness> {
    let asked = Asked {
        from,
        to,
        followed,
        avoided,
    };
    witness_by(
        graph,
        &asked,
        &[Certainty::Certain, Certainty::Possible],
        &Ord::cmp,
    )
}

/// A question of a witness: from a set to a set, following some edges and
/// avoiding a set.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Asked<'a> {
    /// The first set.
    pub(crate) from: &'a Nodes,
    /// The second set.
    pub(crate) to: &'a Nodes,
    /// The edges followed.
    pub(crate) followed: &'a Followed,
    /// The set that a route avoids.
    pub(crate) avoided: &'a Nodes,
}

/// Returns the witness that [`witness`] gives, the graph read at each of
/// `views` in turn, and of two routes of one length the first by `order`
/// at the first place where they differ: [`witness`] reads the certain
/// view, then the possible, and orders the nodes as they compare.
pub(crate) fn witness_by(
    graph: &Graph,
    asked: &Asked<'_>,
    views: &[Certainty],
    order: &dyn Fn(&Node, &Node) -> Ordering,
) -> Option<Witness> {
    views.iter().find_map(|&certainty| {
        let edges = hops(graph, certainty, asked.followed);
        let route = chain(asked, &edges, order)?;
        let hops = route
            .windows(2)
            .map(|pair| match pair {
                [Node::File(before), after] => {
                    shown(graph, certainty, asked.followed, before, after)
                }
                _ => None,
            })
            .collect::<Option<Vec<Hop>>>()?;
        Some(Witness {
            start: route.first()?.clone(),
            hops,
        })
    })
}

/// Returns the edges between files of `graph` read at `certainty` and
/// followed as `followed` says, with each followed edge into an external
/// package (3.17 of `docs/spec/selector.md`).
pub(crate) fn hops(graph: &Graph, certainty: Certainty, followed: &Followed) -> Hops {
    graph
        .followed(certainty, followed)
        .into_iter()
        .map(|(before, after)| (Node::File(before), Node::File(after)))
        .chain(
            graph
                .externals()
                .iter()
                .filter(|edge| followed.follows_out(edge, certainty))
                .map(|edge| {
                    (
                        Node::File(edge.file.clone()),
                        Node::External(edge.package.clone()),
                    )
                }),
        )
        .collect()
}

/// Returns the hop from `before` to `after` on the graph read at
/// `certainty`: of the followed edges that join them, the first by hop
/// word, then a certain one before a possible one, then one by an import
/// statement before any other, then by the mechanism's label (3.11), every
/// edge of the certain graph being certain; into a
/// package, the first in the same order (3.17).
#[must_use]
pub fn shown(
    graph: &Graph,
    certainty: Certainty,
    followed: &Followed,
    before: &File,
    after: &Node,
) -> Option<Hop> {
    match after {
        Node::File(file) => graph
            .edges()
            .iter()
            .filter(|edge| edge.from == *before && edge.to == *file)
            .filter(|edge| certainty == Certainty::Possible || edge.certainty == Certainty::Certain)
            .filter(|edge| followed.follows(edge))
            .map(|edge| {
                let other = edge.mechanism != IMPORT_STATEMENT;
                (edge.loads, edge.certainty, other, edge.mechanism.clone())
            })
            .min()
            .map(|(loads, certainty, _, mechanism)| (loads, certainty, mechanism)),
        Node::External(package) => graph
            .externals()
            .iter()
            .filter(|edge| edge.file == *before && edge.package == *package)
            .filter(|edge| followed.follows_out(edge, certainty))
            .map(|edge| {
                let (certainty, mechanism) = (edge.means.certainty(), edge.means.mechanism());
                let other = mechanism != IMPORT_STATEMENT;
                (edge.loads, certainty, other, mechanism.to_owned())
            })
            .min()
            .map(|(loads, certainty, _, mechanism)| (loads, certainty, mechanism)),
        Node::Missing(_) => None,
    }
    .map(|(loads, certainty, mechanism)| Hop {
        from: before.clone(),
        to: after.clone(),
        certainty,
        loads,
        mechanism,
    })
}

/// Returns the chain that `asked` asks for on `edges`: of the routes that
/// start at a node of its first set, end at a node of its second and take
/// no step in the set it avoids, the shortest, and of those the first by
/// `order` at the first node where two differ (3.5, 3.6, 3.16, 3.18);
/// `None` where there is none.
pub(crate) fn chain(
    asked: &Asked<'_>,
    edges: &Hops,
    order: &dyn Fn(&Node, &Node) -> Ordering,
) -> Option<Vec<Node>> {
    let distance = distances(asked, edges);
    let (mut left, first) = asked
        .from
        .iter()
        .filter_map(|node| distance.get(node).map(|steps| (*steps, node)))
        .min_by(|one, other| one.0.cmp(&other.0).then(order(one.1, other.1)))?;
    let mut at = first.clone();
    let mut route = vec![at.clone()];
    while left > 0 {
        let next = edges
            .iter()
            .filter(|(before, after)| *before == at && distance.get(after) == Some(&(left - 1)))
            .map(|(_, after)| after)
            .filter(|after| left == 1 || !asked.avoided.contains(*after))
            .min_by(|one, other| order(one, other))?
            .clone();
        route.push(next.clone());
        at = next;
        left -= 1;
    }
    Some(route)
}

/// Returns, for each node that reaches a node of the second set that
/// `asked` names by a route that takes no step in the set avoided, the
/// fewest edges of such a route. A node avoided is only a route's last, or
/// its first where the first set holds it.
fn distances(asked: &Asked<'_>, edges: &Hops) -> BTreeMap<Node, usize> {
    let Asked {
        from, to, avoided, ..
    } = *asked;
    let mut distance: BTreeMap<Node, usize> = to.iter().map(|node| (node.clone(), 0)).collect();
    let mut layer: Vec<Node> = to.iter().cloned().collect();
    let mut steps = 0;
    while !layer.is_empty() {
        steps += 1;
        let mut next = Vec::new();
        for node in &layer {
            for (before, _) in edges.iter().filter(|(_, after)| after == node) {
                if avoided.contains(before) && !from.contains(before) {
                    continue;
                }
                if let Entry::Vacant(slot) = distance.entry(before.clone()) {
                    slot.insert(steps);
                    if !avoided.contains(before) {
                        next.push(before.clone());
                    }
                }
            }
        }
        layer = next;
    }
    distance
}
