// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each test that a change owes, with why, from a whole walk of the base's graph and one of the head's, and the touched files that no test reaches (sections 2 and 3 of `docs/spec/impact.md`).

use std::collections::BTreeMap;

use crate::graph::{Certainty, Edge, File, Files, Followed, Graph, Point, reach};
use crate::selector::{Node, Nodes};
use crate::witness::{Hop, Witness, witness};

use super::change::{Change, test_module};

/// Where a chain ends, and why there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// At a file that the change touches.
    Touched(File),
    /// At a file that the change leaves alone, whose edges differ, none of
    /// those that differ going to a file that the change touches.
    Differing(File),
    /// At a file that may load any file.
    LoadsAny(File),
}

/// The chain of a test that reaches a start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chain {
    /// Its hops, from the test on.
    pub hops: Vec<Hop>,
    /// Where it ends.
    pub end: End,
}

impl Chain {
    /// Returns how sure the chain is: possible where a hop of it is, or
    /// where it ends at a file that may load any file.
    #[must_use]
    pub fn certainty(&self) -> Certainty {
        let any = matches!(self.end, End::LoadsAny(_));
        let certain = |hop: &Hop| hop.certainty == Certainty::Certain;
        if !any && self.hops.iter().all(certain) {
            Certainty::Certain
        } else {
            Certainty::Possible
        }
    }
}

/// Why a change owes a test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The change touches the test itself.
    Changed,
    /// The test reaches a start.
    Reached(Chain),
}

/// Returns each test of the head that `change` owes, with why (2.4 to 2.7):
/// one that it touches; one that reaches a start on the base's graph or on
/// the head's, each walked whole; and one that reaches so a file that may
/// load any file, where it reaches no start.
#[must_use]
pub fn owed(change: &Change) -> BTreeMap<File, Reason> {
    let reason = |test: &File| {
        if change.touched.contains(test) {
            return Some(Reason::Changed);
        }
        let to_start = on_either(change, test, &change.starts()).map(|found| ended(change, found));
        let chain = to_start.or_else(|| {
            let found = on_either(change, test, &change.loads_any)?;
            let end = End::LoadsAny(last(&found)?);
            Some(Chain {
                hops: found.hops,
                end,
            })
        })?;
        Some(Reason::Reached(chain))
    };
    let suite = change.suite().into_iter();
    suite
        .filter_map(|test| Some((test.clone(), reason(&test)?)))
        .collect()
}

/// Returns the witness from `test` to the files of `to` on the base's graph,
/// or, where that has none, on the head's (2.4).
fn on_either(change: &Change, test: &File, to: &Files) -> Option<Witness> {
    on(&change.base, test, to).or_else(|| on(&change.head, test, to))
}

/// Returns the witness from `test` to the files of `to` that `graph` holds,
/// every edge followed.
pub(super) fn on(graph: &Graph, test: &File, to: &Files) -> Option<Witness> {
    let held = graph.file_set();
    let nodes = |files: &Files| -> Nodes {
        files
            .intersection(&held)
            .map(|file| Node::File(file.clone()))
            .collect()
    };
    let from = nodes(&Files::from([test.clone()]));
    witness(graph, &from, &nodes(to), &everything(), &Nodes::new())
}

/// Returns what a selection follows: every edge.
fn everything() -> Followed {
    Followed::up_to(Point::Mentioned)
}

/// Returns the file that `found` ends at.
fn last(found: &Witness) -> Option<File> {
    match found.route().pop()? {
        Node::File(file) => Some(file),
        Node::External(_) | Node::Missing(_) => None,
    }
}

/// Returns the chain of a test whose witness to the nearest start is
/// `found`: that one, where the change touches the start; else one hop
/// further, by the edge of the start that differs and goes to a touched
/// file, a certain one first, then one that the head holds, then the first
/// by the path of that file, its hop word and its mechanism; and that one
/// where no such edge is (2.6). The model's graphs name no module and hold
/// no `__init__.py`, so no file that a lookup reads is asked of, as 2.6
/// asks one of a named graph.
fn ended(change: &Change, found: Witness) -> Chain {
    let start = last(&found).unwrap_or_default();
    let mut hops = found.hops;
    if change.touched.contains(&start) {
        let end = End::Touched(start);
        return Chain { hops, end };
    }
    let graphs = [(&change.head, &change.base), (&change.base, &change.head)];
    let differ = graphs.iter().enumerate().flat_map(|(at, (graph, other))| {
        let goes = |edge: &&Edge| edge.from == start && change.touched.contains(&edge.to);
        let edges = graph.edges().iter().filter(goes);
        edges
            .filter(|edge| !other.edges().contains(edge))
            .map(move |edge| (at, edge))
    });
    let first = differ.min_by_key(|(at, edge)| {
        let Edge {
            to,
            certainty,
            loads,
            mechanism,
            ..
        } = edge;
        (*certainty, *at, to, *loads, mechanism)
    });
    let Some((_, edge)) = first else {
        let end = End::Differing(start);
        return Chain { hops, end };
    };
    hops.push(Hop {
        from: edge.from.clone(),
        to: Node::File(edge.to.clone()),
        certainty: edge.certainty,
        loads: edge.loads,
        mechanism: edge.mechanism.clone(),
    });
    let end = End::Touched(edge.to.clone());
    Chain { hops, end }
}

/// Returns the files that `change` touches, its test modules apart, that no
/// test of the head reaches on the base's graph or on the head's (3.4).
#[must_use]
pub fn untested(change: &Change) -> Files {
    let reached = |graph: &Graph| {
        let from: Files = change
            .suite()
            .intersection(&graph.file_set())
            .cloned()
            .collect();
        reach(&from, &graph.view(Certainty::Possible))
    };
    let (base, head) = (reached(&change.base), reached(&change.head));
    change
        .touched
        .iter()
        .filter(|file| !test_module(file))
        .filter(|file| !base.contains(*file) && !head.contains(*file))
        .cloned()
        .collect()
}
