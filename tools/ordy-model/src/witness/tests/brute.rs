// SPDX-License-Identifier: MIT OR Apache-2.0
//! The witness read again from the page's definitions alone, by a search of every route.

use std::collections::BTreeSet;

use crate::graph::{Certainty, Followed, Graph, Means};
use crate::selector::{Node, Nodes};
use crate::witness::Hop;

/// Returns the edges of `graph` on the view `certainty` that `followed`
/// follows, each with its manner, and each followed edge into a package.
fn edges(graph: &Graph, certainty: Certainty, followed: &Followed) -> BTreeSet<Hop> {
    let files = graph.edges().iter().filter(|edge| {
        (certainty == Certainty::Possible || edge.certainty == Certainty::Certain)
            && followed.up_to.includes(edge.loads)
            && followed
                .mechanisms
                .as_ref()
                .is_none_or(|named| named.is_empty() || named.contains(&edge.mechanism))
    });
    let outside = graph.externals().iter().filter(|edge| {
        (certainty == Certainty::Possible || edge.means != Means::Call)
            && followed.up_to.includes(edge.loads)
            && followed
                .mechanisms
                .as_ref()
                .is_none_or(|named| named.is_empty() || named.contains(edge.means.mechanism()))
    });
    files
        .map(|edge| Hop {
            from: edge.from.clone(),
            to: Node::File(edge.to.clone()),
            certainty: edge.certainty,
            loads: edge.loads,
            mechanism: edge.mechanism.clone(),
        })
        .chain(outside.map(|edge| Hop {
            from: edge.file.clone(),
            to: Node::External(edge.package.clone()),
            certainty: edge.means.certainty(),
            loads: edge.loads,
            mechanism: edge.means.mechanism().to_owned(),
        }))
        .collect()
}

/// Returns the witness's route and hops: on the certain view, and else
/// the possible one, of every route from a node of `from` to a node of
/// `to` that passes no node twice and has no step in `avoided`, the
/// shortest and then the least by its nodes; each hop the least edge
/// that joins its two nodes.
pub(super) fn witness(
    graph: &Graph,
    from: &Nodes,
    to: &Nodes,
    followed: &Followed,
    avoided: &Nodes,
) -> Option<(Vec<Node>, Vec<Hop>)> {
    [Certainty::Certain, Certainty::Possible]
        .into_iter()
        .find_map(|certainty| {
            let edges = edges(graph, certainty, followed);
            let mut best: Option<Vec<Node>> = None;
            for start in from {
                search(&edges, to, avoided, &mut vec![start.clone()], &mut best);
            }
            let route = best?;
            let hops = route
                .windows(2)
                .map(|pair| {
                    edges
                        .iter()
                        .filter(|hop| Node::File(hop.from.clone()) == pair[0] && hop.to == pair[1])
                        .min_by_key(|hop| (hop.loads, hop.certainty, hop.mechanism.clone()))
                        .cloned()
                })
                .collect::<Option<Vec<Hop>>>()?;
            Some((route, hops))
        })
}

/// Extends `route` by each edge out of its last node, keeping in `best`
/// the shortest and least route that ends in `to`; a route stops at its
/// first node of `to`, and goes on from no avoided node but its first.
fn search(
    edges: &BTreeSet<Hop>,
    to: &Nodes,
    avoided: &Nodes,
    route: &mut Vec<Node>,
    best: &mut Option<Vec<Node>>,
) {
    let last = route.last().cloned().unwrap();
    if to.contains(&last) {
        if best
            .as_ref()
            .is_none_or(|best| (route.len(), &*route) < (best.len(), best))
        {
            *best = Some(route.clone());
        }
        return;
    }
    if route.len() > 1 && avoided.contains(&last) {
        return;
    }
    for hop in edges
        .iter()
        .filter(|hop| Node::File(hop.from.clone()) == last)
    {
        if !route.contains(&hop.to) {
            route.push(hop.to.clone());
            search(edges, to, avoided, route, best);
            route.pop();
        }
    }
}
