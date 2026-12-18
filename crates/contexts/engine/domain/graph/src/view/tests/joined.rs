// SPDX-License-Identifier: MIT OR Apache-2.0
//! A view whose sets of files are joined: each set's files share a component, the components stay numbered sinks first, and a closure reaches through a set from any of its files (1.6 of `docs/spec/rules.md`).

use super::{STATEMENT, written};
use crate::{Builder, Certainty, Followed, Graph, Head, Kind, Loads, Point, Set, Snapshot};

/// Returns a graph of three pairs of files, `a1.py` and `a2.py`, `b1.py`
/// and `b2.py`, `c1.py` and `c2.py`, in a ring that only joined pairs
/// close: `a2.py` loads `b1.py`, `b2.py` loads `c1.py` and `c2.py` loads
/// `a1.py`; and `x.py`, which loads `b1.py` and `w.py` by the same target
/// set as `a2.py`, which loads them too.
fn ring() -> Snapshot {
    let mut builder = Builder::default();
    for path in [
        "a1.py", "a2.py", "b1.py", "b2.py", "c1.py", "c2.py", "w.py", "x.py",
    ] {
        builder.file(path, Kind::Source);
    }
    for from in ["a2.py", "x.py"] {
        builder.edges(
            from,
            &["b1.py", "w.py"],
            Certainty::Certain,
            Loads::AtImport,
            STATEMENT,
            None,
        );
    }
    for (from, to) in [("b2.py", "c1.py"), ("c2.py", "a1.py")] {
        builder.edge(
            from,
            to,
            Certainty::Certain,
            Loads::AtImport,
            STATEMENT,
            None,
        );
    }
    builder.freeze().unwrap()
}

/// Joined sets share a component and close the ring that they stand in, the components stay numbered sinks first, and a closure reaches every set through the files of each.
///
/// Scenario: on the ring of three pairs, the view is read joined: each pair a set; then the pairs of `a` and `b` alone, `c1.py` and `c2.py` apart; then nothing joined. The closure of the first, on a column for each pair, is read at `x.py`, `w.py` and `c2.py`.
///
/// Expected behavior:
/// - with every pair joined, the six files of the ring are one component, after `w.py`, which it reaches, and before `x.py`, which reaches it;
/// - with `c` apart, the ring is open: each joined pair is one component, and `c1.py` and `c2.py` stand alone;
/// - with nothing joined, every file stands alone;
/// - in each, every edge that the view follows goes to a component of the same number or a smaller one;
/// - `x.py` and `c2.py` reach all three columns, and `w.py` none.
#[test]
fn joined_sets_share_a_component_and_close_the_ring_that_they_stand_in() {
    let snapshot = ring();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let view = graph.view(Certainty::Certain, &Followed::up_to(Point::Mentioned));
    let pair = |name: &str| {
        let file = |at| graph.file(&format!("{name}{at}.py")).unwrap();
        vec![file(1), file(2)]
    };
    let paths = |sets: Vec<Vec<_>>, sorted: bool| {
        let condensed = view.joining(sets).condensed();
        let sinks_first = graph.files().all(|file| {
            let number = condensed.of(file);
            view.edges_from(file)
                .all(|edge| condensed.of(edge.to) <= number)
        });
        let path = |file: &_| graph.path(*file).unwrap().to_owned();
        let mut found: Vec<Vec<String>> = condensed
            .iter()
            .map(|files| files.iter().map(path).collect())
            .collect();
        if sorted {
            found.sort();
        }
        (written(&found), sinks_first)
    };
    let columns: Vec<Set<Head>> = ["a", "b", "c"]
        .iter()
        .map(|name| Set::of_files(pair(name), []))
        .collect();
    let closure = view.joining(["a", "b", "c"].map(pair)).closure(&columns);
    let reached = |path: &str| {
        let file = graph.file(path).unwrap();
        closure.reached(file).collect::<Vec<usize>>()
    };

    assert_eq!(
        paths(["a", "b", "c"].map(pair).to_vec(), false),
        (
            "w.py | a1.py a2.py b1.py b2.py c1.py c2.py | x.py".to_owned(),
            true
        )
    );
    assert_eq!(
        paths(vec![pair("a"), pair("b")], true),
        (
            "a1.py a2.py | b1.py b2.py | c1.py | c2.py | w.py | x.py".to_owned(),
            true
        )
    );
    assert_eq!(
        paths(Vec::new(), true),
        (
            "a1.py | a2.py | b1.py | b2.py | c1.py | c2.py | w.py | x.py".to_owned(),
            true
        )
    );
    assert_eq!(
        [reached("x.py"), reached("w.py"), reached("c2.py")],
        [vec![0, 1, 2], vec![], vec![0, 1, 2]]
    );
}
