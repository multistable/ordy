// SPDX-License-Identifier: MIT OR Apache-2.0
//! A cut on one edge of a target set that two files share: the walk onward, the walk back and the closure each leave out that edge alone, whichever of the two files or of the two targets the walk meets first (1.35 of `docs/spec/rules.md`).

use super::super::{Nodes, Ways, dependents, reach};
use crate::row::Row;
use crate::{
    Builder, Certainty, Cut, Followed, Graph, Head, Kind, Loads, Node, Point, Set, Snapshot,
};

/// Returns a graph of `a.py` and `b.py`, each with one edge row, certain at
/// import, into `x.py` and `y.py`: one target set, which both share.
fn shared() -> Snapshot {
    let mut builder = Builder::default();
    for path in ["a.py", "b.py", "x.py", "y.py"] {
        builder.file(path, Kind::Source);
    }
    for from in ["a.py", "b.py"] {
        builder.edges(
            from,
            &["x.py", "y.py"],
            Certainty::Certain,
            Loads::AtImport,
            "import statement",
            None,
        );
    }
    builder.freeze().unwrap()
}

/// The four cuts of one edge each, as `(from, to)`: from either file, into
/// either target, so that each walk meets the file or the target with the
/// cut edge first in one of them.
const CUTS: [(&str, &str); 4] = [
    ("a.py", "x.py"),
    ("a.py", "y.py"),
    ("b.py", "x.py"),
    ("b.py", "y.py"),
];

/// Returns the ways of `graph` up to `mentioned`, without the edge from
/// `from` to `to`.
fn without<'bytes>(graph: &Graph<'bytes, Head>, (from, to): (&str, &str)) -> Ways<'bytes, Head> {
    let edge = (
        graph.file(from).unwrap(),
        Node::File(graph.file(to).unwrap()),
    );
    Ways {
        view: graph
            .view(Certainty::Certain, &Followed::up_to(Point::Mentioned))
            .without(&Cut::of([edge])),
        outward: None,
    }
}

/// Returns the files of `graph` named `paths`, with no external package.
fn nodes(graph: &Graph<'_, Head>, paths: &[&str]) -> Nodes<Head> {
    (
        paths.iter().filter_map(|path| graph.file(path)).collect(),
        Row::none(),
    )
}

/// Returns the paths of the files of `nodes` on `graph`, in their order.
fn paths<'graph>(graph: &Graph<'graph, Head>, nodes: &Nodes<Head>) -> Vec<&'graph str> {
    nodes.0.iter().filter_map(|file| graph.path(file)).collect()
}

/// A cut edge of a shared target set leaves out of the reach that edge alone: the other file still reaches both targets.
///
/// Scenario: on the graph where `a.py` and `b.py` share one target set, `x.py` and `y.py`, the reach of `a.py` and `b.py` together, and of each alone, is walked onward without each of the four edges in turn.
///
/// Expected behavior:
/// - the graph keeps one target set;
/// - without any one edge, the reach of both files holds all four files, the cut file's walk marking no target set that the other then skips;
/// - the reach of the file whose edge is cut holds it and the target that the cut leaves, and the reach of the other file holds it and both targets.
#[test]
fn a_cut_edge_of_a_shared_target_set_leaves_the_other_file_s_reach_whole() {
    let snapshot = shared();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let mut found = Vec::new();

    for (from, to) in CUTS {
        let ways = without(&graph, (from, to));
        let none = nodes(&graph, &[]);
        let both = reach(&ways, nodes(&graph, &["a.py", "b.py"]), &none);
        let other = if from == "a.py" { "b.py" } else { "a.py" };
        let left = if to == "x.py" { "y.py" } else { "x.py" };
        let alone = reach(&ways, nodes(&graph, &[from]), &none);
        let whole = reach(&ways, nodes(&graph, &[other]), &none);
        found.push((
            paths(&graph, &both),
            paths(&graph, &alone) == sorted(&[from, left]),
            paths(&graph, &whole) == sorted(&[other, "x.py", "y.py"]),
        ));
    }

    assert_eq!(graph.target_set_count(), 1);
    let every = (vec!["a.py", "b.py", "x.py", "y.py"], true, true);
    assert_eq!(found, vec![every; 4]);
}

/// A cut edge of a shared target set leaves out of the dependents that edge alone: each target still has the other file, and the target that the cut leaves both.
///
/// Scenario: on the graph where `a.py` and `b.py` share one target set, `x.py` and `y.py`, the dependents of `x.py` and `y.py` together, and of each alone, are walked back without each of the four edges in turn.
///
/// Expected behavior:
/// - without any one edge, the dependents of both targets hold all four files, the cut target's walk marking no target set that the other then skips;
/// - the dependents of the target whose edge is cut hold it and the file that the cut leaves, and those of the other target hold it and both files.
#[test]
fn a_cut_edge_of_a_shared_target_set_leaves_the_other_target_s_dependents_whole() {
    let snapshot = shared();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let mut found = Vec::new();

    for (from, to) in CUTS {
        let ways = without(&graph, (from, to));
        let none = nodes(&graph, &[]);
        let both = dependents(&ways, nodes(&graph, &["x.py", "y.py"]), &none);
        let other = if from == "a.py" { "b.py" } else { "a.py" };
        let left = if to == "x.py" { "y.py" } else { "x.py" };
        let alone = dependents(&ways, nodes(&graph, &[to]), &none);
        let whole = dependents(&ways, nodes(&graph, &[left]), &none);
        found.push((
            paths(&graph, &both),
            paths(&graph, &alone) == sorted(&[other, to]),
            paths(&graph, &whole) == sorted(&["a.py", "b.py", left]),
        ));
    }

    let every = (vec!["a.py", "b.py", "x.py", "y.py"], true, true);
    assert_eq!(found, vec![every; 4]);
}

/// A cut edge of a shared target set leaves out of the closure that edge alone.
///
/// Scenario: on the graph where `a.py` and `b.py` share one target set, `x.py` and `y.py`, the closure on the two columns `x.py` and `y.py` is taken without each of the four edges in turn.
///
/// Expected behavior:
/// - the file whose edge is cut does not reach the target of the cut, and reaches the other;
/// - the other file reaches both targets, and each target reaches its own column alone.
#[test]
fn a_cut_edge_of_a_shared_target_set_leaves_the_closure_of_that_edge_alone() {
    let snapshot = shared();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let column = |path| Set::of_files(graph.file(path), []);
    let mut found = Vec::new();

    for (from, to) in CUTS {
        let closure = without(&graph, (from, to))
            .view
            .closure(&[column("x.py"), column("y.py")]);
        let reached: Vec<(&str, bool, bool)> = graph
            .files()
            .map(|file| {
                let path = graph.path(file).unwrap();
                (path, closure.reaches(file, 0), closure.reaches(file, 1))
            })
            .collect();
        let expected: Vec<(&str, bool, bool)> = ["a.py", "b.py", "x.py", "y.py"]
            .into_iter()
            .map(|path| {
                let into = |target: &str| {
                    path == target || (path.starts_with(['a', 'b']) && (path, target) != (from, to))
                };
                (path, into("x.py"), into("y.py"))
            })
            .collect();
        found.push(reached == expected);
    }

    assert_eq!(found, [true; 4]);
}

/// A view given a second cut follows no edge of either, so that a rule's exceptions stay masked where its view is cut again.
///
/// Scenario: on the graph where `a.py` and `b.py` share one target set, `x.py` and `y.py`, the view is given the cut of `a.py` to `x.py`, then that of `b.py` to `y.py`, and, again, the two in the other order.
///
/// Expected behavior:
/// - in either order, `a.py` reaches `y.py` and not `x.py`, and `b.py` `x.py` and not `y.py`.
#[test]
fn a_second_cut_adds_to_the_first() {
    let snapshot = shared();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let cut = |from: &str, to: &str| {
        let to = Node::File(graph.file(to).unwrap());
        Cut::of([(graph.file(from).unwrap(), to)])
    };
    let cuts = [cut("a.py", "x.py"), cut("b.py", "y.py")];
    let mut found = Vec::new();

    for (first, second) in [(0, 1), (1, 0)] {
        let view = graph.view(Certainty::Certain, &Followed::up_to(Point::Mentioned));
        let ways = Ways {
            view: view.without(&cuts[first]).without(&cuts[second]),
            outward: None,
        };
        for from in ["a.py", "b.py"] {
            let reached = reach(&ways, nodes(&graph, &[from]), &nodes(&graph, &[]));
            found.push(paths(&graph, &reached));
        }
    }

    let each = [vec!["a.py", "y.py"], vec!["b.py", "x.py"]];
    assert_eq!(found, [each.clone(), each].concat());
}

/// Returns `paths` in the order of their paths.
fn sorted<'path>(paths: &[&'path str]) -> Vec<&'path str> {
    let mut sorted = paths.to_vec();
    sorted.sort_unstable();
    sorted
}
