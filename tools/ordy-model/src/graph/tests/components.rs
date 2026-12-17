// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a graph's components, against 3.10 of `docs/spec/graph.md`, with the model's reach as their oracle.

use crate::graph::{
    Certainty, Edge, Files, Followed, Graph, IMPORT_STATEMENT, Loads, Point, components, reach,
};
use crate::laws::{Mix, Random, graph};

use super::set;

/// A component is a set of files each of which reaches every other, part of no larger such set, at the certainty and up to the point that the graph is read at, and the components stand in the order of their first paths.
///
/// Scenario: on the files `a` to `f`, `a` loads `b` at import and `b` loads `a` later; `b` loads `c`; `c` loads `d`, certainly, and `d` loads `c`, possibly; `f` loads `a`; and `e` has no edge. The components are asked on the possible graph up to `mentioned`, on the certain graph up to `mentioned`, and on the possible graph up to `at-import`.
///
/// Expected behavior:
/// - on the possible graph up to `mentioned` they are `a` with `b`, `c` with `d`, `e` alone and `f` alone, in that order: `f` reaches `a` and is not reached back;
/// - on the certain graph `c` and `d` are each alone;
/// - up to `at-import` `a` and `b` are each alone, the edge back loading later.
#[test]
fn a_component_is_the_files_that_each_reach_every_other_at_a_certainty_and_up_to_a_point() {
    let edge =
        |from, to, certainty, loads| Edge::known(from, to, certainty, loads, IMPORT_STATEMENT);
    let (certain, possible) = (Certainty::Certain, Certainty::Possible);
    let given = Graph::new(
        ["a", "b", "c", "d", "e", "f"].map(str::to_owned).to_vec(),
        vec![
            edge("a", "b", certain, Loads::AtImport),
            edge("b", "a", certain, Loads::Later),
            edge("b", "c", certain, Loads::AtImport),
            edge("c", "d", certain, Loads::AtImport),
            edge("d", "c", possible, Loads::AtImport),
            edge("f", "a", certain, Loads::AtImport),
        ],
        Vec::new(),
    )
    .unwrap();
    let asked = |certainty, point| {
        components(
            &given.file_set(),
            &given.followed(certainty, &Followed::up_to(point)),
        )
    };

    let every = asked(possible, Point::Mentioned);
    let sure = asked(certain, Point::Mentioned);
    let at_import = asked(possible, Point::AtImport);

    assert_eq!(
        every,
        [set(&["a", "b"]), set(&["c", "d"]), set(&["e"]), set(&["f"])]
    );
    assert_eq!(
        sure,
        [
            set(&["a", "b"]),
            set(&["c"]),
            set(&["d"]),
            set(&["e"]),
            set(&["f"])
        ]
    );
    assert_eq!(
        at_import,
        [
            set(&["a"]),
            set(&["b"]),
            set(&["c", "d"]),
            set(&["e"]),
            set(&["f"])
        ]
    );
}

/// On the graphs of the strategies, two files are in one component exactly where the model's reach gives each from the other, every file is in exactly one component, and the components stand in the order of their first paths.
///
/// Scenario: over the seeds 0 to 299, a graph of `strategy::graph` with certain and possible edges is drawn, and its components are asked on its possible graph with every edge followed; each pair of its files is asked of the model's reach.
///
/// Expected behavior:
/// - for each pair of files of each graph, the two are in one component exactly where each is in the reach of the other;
/// - each graph's components hold each of its files once, and no other;
/// - each graph's components stand in the order of their first paths;
/// - at least 100 of the graphs hold a component of two files or more, so that the first outcome is not held on files alone.
#[test]
fn two_files_are_in_one_component_exactly_where_the_model_s_reach_gives_each_from_the_other() {
    let mut joined = 0;
    for seed in 0..300 {
        let given = graph(&mut Random::new(seed), Mix::Mixed);
        let edges = given.view(Certainty::Possible);
        let files = given.file_set();

        let found = components(&files, &edges);

        let reaches =
            |from: &String, to: &String| reach(&Files::from([from.clone()]), &edges).contains(to);
        for one in &files {
            for other in &files {
                let together = found
                    .iter()
                    .any(|component| component.contains(one) && component.contains(other));
                assert_eq!(
                    together,
                    reaches(one, other) && reaches(other, one),
                    "{seed}: {one}, {other}"
                );
            }
        }
        let held: Vec<&String> = found.iter().flatten().collect();
        assert_eq!(held.len(), files.len(), "{seed}");
        assert_eq!(
            held.iter().copied().cloned().collect::<Files>(),
            files,
            "{seed}"
        );
        let firsts: Vec<_> = found.iter().map(|component| component.first()).collect();
        assert!(firsts.is_sorted(), "{seed}: {found:?}");
        joined += u32::from(found.iter().any(|component| component.len() > 1));
    }

    assert!(joined >= 100, "{joined}");
}
