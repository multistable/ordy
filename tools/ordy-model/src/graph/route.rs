// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reach, dependents, the chain and the components, on one set of edges, and imports and importers, one hop on the edges that files name (3.1 to 3.7 and 2.12 to 2.14 of `docs/spec/graph.md`).

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use super::edges::Edges;
use super::given::{File, Files};

/// Returns the reach of `from` on `edges`: every node that a node of `from`
/// reaches, those of `from` among them (3.3).
#[must_use]
pub fn reach<N: Ord + Clone>(from: &BTreeSet<N>, edges: &BTreeSet<(N, N)>) -> BTreeSet<N> {
    reach_avoiding(from, edges, &BTreeSet::new())
}

/// Returns the dependents of `to` on `edges`: every node that reaches a node
/// of `to`, those of `to` among them (3.4).
#[must_use]
pub fn dependents<N: Ord + Clone>(to: &BTreeSet<N>, edges: &BTreeSet<(N, N)>) -> BTreeSet<N> {
    dependents_avoiding(to, edges, &BTreeSet::new())
}

/// Returns the reach of `from` on `edges` by the routes of which no node but
/// the first and the last is in `avoided` (3.21, 3.22 of
/// `docs/spec/selector.md`).
#[must_use]
pub fn reach_avoiding<N: Ord + Clone>(
    from: &BTreeSet<N>,
    edges: &BTreeSet<(N, N)>,
    avoided: &BTreeSet<N>,
) -> BTreeSet<N> {
    walk(from, edges, avoided, |(before, after)| (before, after))
}

/// Returns the dependents of `to` on `edges` by the routes of which no node
/// but the first and the last is in `avoided` (3.21, 3.22 of
/// `docs/spec/selector.md`).
#[must_use]
pub fn dependents_avoiding<N: Ord + Clone>(
    to: &BTreeSet<N>,
    edges: &BTreeSet<(N, N)>,
    avoided: &BTreeSet<N>,
) -> BTreeSet<N> {
    walk(to, edges, avoided, |(before, after)| (after, before))
}

/// Returns the components of `files` on `edges`: each a set of the files
/// each of which reaches every other, part of no larger such set, so that
/// every file is in exactly one, and a file that reaches back to none is
/// one alone; in the order of their first paths (3.10).
#[must_use]
pub fn components(files: &Files, edges: &Edges) -> Vec<Files> {
    let mut found: BTreeSet<Files> = BTreeSet::new();
    for file in files {
        let alone = Files::from([file.clone()]);
        let there = reach(&alone, edges);
        let back = dependents(&alone, edges);
        found.insert(there.intersection(&back).cloned().collect());
    }
    found.into_iter().collect()
}

/// Returns the imports of `from` on `named`: every node that a file of
/// `from` names, by one edge, and no other (3.10 to 3.12 of
/// `docs/spec/selector.md`).
#[must_use]
pub fn imports<N: Ord + Clone>(from: &BTreeSet<N>, named: &BTreeSet<(N, N)>) -> BTreeSet<N> {
    named
        .iter()
        .filter(|(before, _)| from.contains(before))
        .map(|(_, after)| after.clone())
        .collect()
}

/// Returns the importers of `to` on `named`: every file that names a node
/// of `to`, by one edge, and no other.
#[must_use]
pub fn importers<N: Ord + Clone>(to: &BTreeSet<N>, named: &BTreeSet<(N, N)>) -> BTreeSet<N> {
    named
        .iter()
        .filter(|(_, after)| to.contains(after))
        .map(|(before, _)| before.clone())
        .collect()
}

/// Returns `start`, and every node that a node of it reaches when each edge
/// is read through `direction` as a pair of the node it leaves and the node
/// it enters, and no route goes on from a node of `avoided` that it did not
/// start at.
fn walk<'e, N: Ord + Clone>(
    start: &BTreeSet<N>,
    edges: &'e BTreeSet<(N, N)>,
    avoided: &BTreeSet<N>,
    direction: impl Fn((&'e N, &'e N)) -> (&'e N, &'e N),
) -> BTreeSet<N> {
    let mut reached = start.clone();
    let mut frontier: Vec<N> = start.iter().cloned().collect();
    while let Some(node) = frontier.pop() {
        for (leaves, enters) in edges
            .iter()
            .map(|(before, after)| direction((before, after)))
        {
            if *leaves == node && reached.insert(enters.clone()) && !avoided.contains(enters) {
                frontier.push(enters.clone());
            }
        }
    }
    reached
}

/// Returns the chain from `from` to `to` on `edges`: of the routes that start
/// at a file of `from` and end at a file of `to`, the shortest, and of the
/// shortest the one whose paths come first (3.5, 3.6); `None` where no file
/// of `from` reaches a file of `to`.
#[must_use]
pub fn chain(from: &Files, to: &Files, edges: &Edges) -> Option<Vec<File>> {
    chain_avoiding(from, to, edges, &Files::new())
}

/// Returns the chain from `from` to `to` on `edges` by the routes of which no
/// file but the first and the last is in `avoided`, as [`chain`] chooses it
/// among them (3.21 of `docs/spec/selector.md`; 1.32 of
/// `docs/spec/rules.md`); `None` where no such route joins them.
#[must_use]
pub fn chain_avoiding(
    from: &Files,
    to: &Files,
    edges: &Edges,
    avoided: &Files,
) -> Option<Vec<File>> {
    let distance = distances(to, edges, avoided);
    let (mut left, first) = from
        .iter()
        .filter_map(|file| distance.get(file).map(|steps| (*steps, file)))
        .min()?;
    let mut at = first.clone();
    let mut route = vec![at.clone()];
    while left > 0 {
        let next = edges
            .iter()
            .filter(|(before, after)| *before == at && distance.get(after) == Some(&(left - 1)))
            .filter(|(_, after)| left == 1 || !avoided.contains(after))
            .map(|(_, after)| after)
            .min()?
            .clone();
        route.push(next.clone());
        at = next;
        left -= 1;
    }
    Some(route)
}

/// Returns, for each file that reaches a file of `to` by a route of which no
/// file but the first and the last is in `avoided`, the fewest edges of such
/// a route from it to a file of `to`: a file of `avoided` is given its
/// number, as the first of a route, and no route goes on through it.
fn distances(to: &Files, edges: &Edges, avoided: &Files) -> BTreeMap<File, usize> {
    let mut distance: BTreeMap<File, usize> = to.iter().map(|file| (file.clone(), 0)).collect();
    let mut layer: Vec<File> = to.iter().cloned().collect();
    let mut steps = 0;
    while !layer.is_empty() {
        steps += 1;
        let mut next = Vec::new();
        for file in &layer {
            for (before, _) in edges.iter().filter(|(_, after)| after == file) {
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
