// SPDX-License-Identifier: MIT OR Apache-2.0
//! A cut given to a view that holds one: the view follows neither cut's edges, and walks back past neither, and the two cuts joined cut what either cuts (1.35 of `docs/spec/rules.md`).

use super::STATEMENT;
use crate::{Builder, Certainty, Cut, Followed, Graph, Head, Kind, Loads, Node, Point, Set};

/// A view given a second cut walks back past the edges of both: a file
/// that an edge of the second goes to reads its target sets whole, so that
/// another file of a set still reads what the cut left out for it.
///
/// Scenario: `a.py` and `x.py` load `b.py` and `w.py` by one target set, and `c.py` loads `a.py`, each at import by an import statement. The view is given a first cut, of the edge from `c.py` to `a.py`, then a second, of the edge from `a.py` to `w.py`; its dependents of `b.py` and `w.py` are asked, `w.py` walked back from first.
///
/// Expected behavior:
/// - they are `a.py`, by its edge to `b.py`, `b.py`, `w.py` and `x.py`, and not `c.py`.
#[test]
fn a_view_given_a_second_cut_walks_back_past_the_edges_of_both() {
    let mut builder = Builder::default();
    for path in ["a.py", "b.py", "c.py", "w.py", "x.py"] {
        builder.file(path, Kind::Source);
    }
    let (certain, at) = (Certainty::Certain, Loads::AtImport);
    for from in ["a.py", "x.py"] {
        builder.edges(from, &["b.py", "w.py"], certain, at, STATEMENT, None);
    }
    builder.edge("c.py", "a.py", certain, at, STATEMENT, None);
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let file = |path: &str| graph.file(path).unwrap();
    let first = Cut::of([(file("c.py"), Node::File(file("a.py")))]);
    let second = Cut::of([(file("a.py"), Node::File(file("w.py")))]);
    let view = graph
        .view(certain, &Followed::up_to(Point::AtImport))
        .without(&first)
        .without(&second);
    let targets = Set::of_files([file("b.py"), file("w.py")], []);

    let found = view.dependents(&targets, &Set::of_files([], []));

    let paths: Vec<&str> = found
        .files(&graph)
        .filter_map(|file| graph.path(file))
        .collect();
    assert_eq!(paths, ["a.py", "b.py", "w.py", "x.py"]);
}

/// Two cuts joined cut every missing import that either cuts.
///
/// Scenario: of two files, `a.py` and `b.py`, a first cut of the missing import by which `a.py` writes `gone`, and a second of the one by which `b.py` writes `lost`; the first joined to the second, and each asked of both.
///
/// Expected behavior:
/// - the joined cut cuts both missing imports, and neither cut alone cuts the other's.
#[test]
fn two_cuts_joined_cut_every_missing_import_that_either_cuts() {
    let mut builder = Builder::default();
    for path in ["a.py", "b.py"] {
        builder.file(path, Kind::Source);
    }
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let (a, b) = (graph.file("a.py").unwrap(), graph.file("b.py").unwrap());
    let first = Cut::of([]).with_missing([(a, "gone".to_owned())]);
    let second = Cut::of([]).with_missing([(b, "lost".to_owned())]);

    let joined = first.and(&second);

    let asked = |cut: &Cut<Head>| [cut.cuts_missing(a, "gone"), cut.cuts_missing(b, "lost")];
    assert_eq!(asked(&joined), [true, true]);
    assert_eq!(asked(&first), [true, false]);
    assert_eq!(asked(&second), [false, true]);
}
