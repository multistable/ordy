// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graphs that a law compares with a given one: with fewer edges or more, between its certain and its possible graph, with more learnt, changed into a head, given in another order, with the edges of some of its files changed, and with a namespace package added to its codebase.

use crate::graph::{Certainty, Edge, External, Files, Graph};

use super::super::random::Random;
use super::{Mix, edge};

/// Returns `graph` with each of its edges dropped once in two.
#[must_use]
pub fn smaller(random: &mut Random, graph: &Graph) -> Graph {
    let edges = graph
        .edges()
        .iter()
        .filter(|_| !random.one_in(2))
        .cloned()
        .collect();
    graph.with_edges(edges)
}

/// Returns `graph` with a certain edge added between two distinct files
/// once in three.
#[must_use]
pub fn larger(random: &mut Random, graph: &Graph) -> Graph {
    let mut edges = graph.edges().to_vec();
    for from in graph.files() {
        for to in graph.files() {
            if from != to && random.one_in(3) {
                edges.push(Edge::new(from, to, Certainty::Certain));
            }
        }
    }
    graph.with_edges(edges)
}

/// Returns a graph between the certain and the possible graph of `graph`
/// (2.5 of `docs/spec/graph.md`): every certain edge, and each possible
/// edge, made certain, once in two.
#[must_use]
pub fn between(random: &mut Random, graph: &Graph) -> Graph {
    let edges = graph
        .edges()
        .iter()
        .filter(|edge| edge.certainty == Certainty::Certain || random.one_in(2))
        .map(|edge| Edge {
            certainty: Certainty::Certain,
            ..edge.clone()
        })
        .collect();
    graph.with_edges(edges)
}

/// Returns `graph` with more learnt of the same code: each possible edge
/// found certain once in three, found absent once in three, and left
/// possible otherwise.
#[must_use]
pub fn learnt(random: &mut Random, graph: &Graph) -> Graph {
    let mut edges = Vec::new();
    for edge in graph.edges() {
        match (edge.certainty, random.below(3)) {
            (Certainty::Certain, _) | (Certainty::Possible, 2) => edges.push(edge.clone()),
            (Certainty::Possible, 0) => edges.push(Edge {
                certainty: Certainty::Certain,
                ..edge.clone()
            }),
            (Certainty::Possible, _) => {}
        }
    }
    graph.with_edges(edges)
}

/// Returns a head made from the base `graph`: each edge dropped once in
/// four, its certainty turned once in four, and an edge of [`edge`], of
/// either certainty, added between two distinct files once in six; and
/// the certainty of each missing import turned once in four, from a stream
/// of its own, as `missing.rs` turns it.
#[must_use]
pub fn changed(random: &mut Random, graph: &Graph) -> Graph {
    let mut edges = Vec::new();
    for edge in graph.edges() {
        if random.one_in(4) {
            continue;
        }
        let certainty = match (random.one_in(4), edge.certainty) {
            (true, Certainty::Certain) => Certainty::Possible,
            (true, Certainty::Possible) => Certainty::Certain,
            (false, certainty) => certainty,
        };
        edges.push(Edge {
            certainty,
            ..edge.clone()
        });
    }
    for from in graph.files() {
        for to in graph.files() {
            if from != to && random.one_in(6) {
                edges.push(edge(random, from, to, Mix::Mixed));
            }
        }
    }
    super::missing::turned(graph.with_edges(edges))
}

/// Returns `graph` with its files, its edges, its units, each unit's files
/// and its test files each put in a random order, and its missing imports
/// and module names in one of a stream of their own, as `missing.rs`
/// draws one: the same graph, given otherwise.
#[must_use]
pub fn shuffled(random: &mut Random, graph: &Graph) -> Graph {
    let mut files = graph.files().to_vec();
    let mut edges = graph.edges().to_vec();
    let mut units = graph.units().to_vec();
    let mut tests = graph.tests().to_vec();
    random.shuffle(&mut files);
    random.shuffle(&mut edges);
    random.shuffle(&mut units);
    for unit in &mut units {
        random.shuffle(&mut unit.files);
    }
    random.shuffle(&mut tests);
    let mut externals = graph.externals().to_vec();
    random.shuffle(&mut externals);
    let mut missing = graph.missing().to_vec();
    super::missing::stream_of(&files).shuffle(&mut missing);
    Graph::unchecked(files, edges, units)
        .tested(tests)
        .leading_out(externals)
        .writing(missing, graph.named_files().clone())
}

/// Returns `graph` with each of its files left out once in four: the files
/// kept, the edges between them, and each unit with its files among them,
/// as a base lacks the files that a change adds, and a head those that it
/// removes.
#[must_use]
pub fn lacking(random: &mut Random, graph: &Graph) -> Graph {
    let kept = graph
        .files()
        .iter()
        .filter(|_| !random.one_in(4))
        .cloned()
        .collect();
    graph.within(&kept)
}

/// Returns `graph` with each edge that goes from or to a file of `outside`
/// dropped once in two, and an edge of [`edge`] added from each file of
/// `outside` to each other file, and from each other file to each file of
/// `outside`, once in three: the same graph but for the edges of those
/// files.
#[must_use]
pub fn rewired(random: &mut Random, graph: &Graph, outside: &Files) -> Graph {
    let test = |file: &str| outside.contains(file);
    let mut edges: Vec<Edge> = graph
        .edges()
        .iter()
        .filter(|given| !(test(&given.from) || test(&given.to)) || !random.one_in(2))
        .cloned()
        .collect();
    for from in graph.files() {
        for to in graph.files() {
            if from != to && (test(from) || test(to)) && random.one_in(3) {
                edges.push(edge(random, from, to, Mix::Mixed));
            }
        }
    }
    graph.with_edges(edges)
}

/// Returns `graph` as its codebase reads with a namespace package of each
/// external package's name added: each edge into an external package goes
/// into a package under it instead, its name followed by `.cloud` or by
/// `.auth`, as likely, so that no edge into a package of the graph's names
/// is left, and every other edge stays (2.26 of `docs/spec/graph.md`).
#[must_use]
pub fn renamed(random: &mut Random, graph: &Graph) -> Graph {
    let externals = graph
        .externals()
        .iter()
        .map(|edge| {
            let part = if random.one_in(2) { "cloud" } else { "auth" };
            External {
                package: format!("{}.{part}", edge.package),
                ..edge.clone()
            }
        })
        .collect();
    graph.clone().leading_out(externals)
}
