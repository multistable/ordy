// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests owed for a load alone and the files that hold them: how many of the tests each file holds, and how many are left once it and each before it are settled, held to a plain count on changes drawn from seeds (3.8 of `docs/spec/impact.md`).

use std::cmp::Reverse;
use std::collections::BTreeSet;

use graph::{Alignment, Graph, Head};
use model::laws::{Case, Outcome, change, check};
use ordy_impact::{Actor, Chains, Change, Reason, Selection, Start, Widened, Widening, select};

use crate::asked::{Asked, frozen, recording, widened_beside};

/// Returns each file of `widened` with how many tests reach it and how many are left after it, then how many tests there are, and how many files are to be settled before they fall the furthest.
fn counts(widened: &Widened) -> (Vec<(&str, usize, usize)>, usize, usize) {
    let files = widened.files.iter();
    let files = files.map(|file| (file.path.as_str(), file.tests, file.left));
    (files.collect(), widened.tests, widened.falls)
}

/// A test is held by every file that may load any file which it reaches, so settling one frees the tests alone that reach no other, and a test that the change reaches otherwise is not counted.
///
/// Scenario: `one.py`, `two.py` and `three.py` may load any file; `test_a.py` and `test_b.py` load the first two, `test_c.py` loads `two.py`, `test_d.py` loads `three.py`, and `test_e.py` loads `one.py` and `edited.py`, which the change edits; then the same with no file that may load any file.
///
/// Expected behavior:
/// - four tests are owed for a load alone, `test_e.py` not among them;
/// - `two.py` comes first with three of them, and the three that reach another after it are left; then `one.py` with two, after which one is left; then `three.py`, after which none is;
/// - two files are to be settled before the count falls the furthest, by two;
/// - with no such file there is nothing to say.
#[test]
fn settling_a_file_frees_the_tests_that_reach_no_other() {
    let paths = [
        "edited.py",
        "one.py",
        "test_a.py",
        "test_b.py",
        "test_c.py",
        "test_d.py",
        "test_e.py",
        "three.py",
        "two.py",
    ];
    let graph = frozen(
        &paths,
        &[
            ("test_a.py", "one.py"),
            ("test_a.py", "two.py"),
            ("test_b.py", "one.py"),
            ("test_b.py", "two.py"),
            ("test_c.py", "two.py"),
            ("test_d.py", "three.py"),
            ("test_e.py", "edited.py"),
            ("test_e.py", "one.py"),
        ],
    );
    let head: Graph<'_, Head> = Graph::of(&graph);
    let aligned = Alignment::of(Graph::of(&graph), head);
    let ask = |any: &[&str]| {
        let changes = [Change::new(&aligned, ["edited.py"], any.iter().copied())];
        select(&head, &changes, Chains::Left).widened(&changes)
    };

    let widened = ask(&["one.py", "three.py", "two.py"]).unwrap();

    assert_eq!(
        counts(&widened),
        (
            vec![("two.py", 3, 3), ("one.py", 2, 1), ("three.py", 1, 0)],
            4,
            2
        )
    );
    assert_eq!(ask(&[]), None);
}

/// Of several files whose settling frees as many tests, the first is where the count is said to fall, so that no more files are named than have to be.
///
/// Scenario: `a.py` and `b.py` may load any file, and one test loads each.
///
/// Expected behavior:
/// - each frees one test, and one file is to be settled before the count falls the furthest.
#[test]
fn of_several_equal_falls_the_first_is_named() {
    let edges = [("test_1.py", "a.py"), ("test_2.py", "b.py")];
    let graph = frozen(&["a.py", "b.py", "test_1.py", "test_2.py"], &edges);
    let head: Graph<'_, Head> = Graph::of(&graph);
    let aligned = Alignment::of(Graph::of(&graph), head);
    let changes = [Change::new(&aligned, [], ["a.py", "b.py"])];

    let widened = select(&head, &changes, Chains::Left).widened(&changes);

    assert_eq!(
        counts(&widened.unwrap()),
        (vec![("a.py", 1, 1), ("b.py", 1, 0)], 2, 1)
    );
}

/// A test reaches a file where the edges or the uses of a recording lead it there, a use by a folder made by each test beneath it.
///
/// Scenario: `plug.py` and `hub.py` may load any file; `api.py` loads `mid.py`, and `test_c.py` loads `api.py`; a recording in which the tests beneath `unit` loaded `hub.py`, `unit/test_a.py` loaded `api.py`, and the file `mid.py` loaded `plug.py`; the change touches nothing that a test used.
///
/// Expected behavior:
/// - `hub.py` holds the two tests beneath `unit`, and `plug.py` holds `test_c.py`, by its edges and the file's use, and `unit/test_a.py`, by its own use, an edge and the file's use;
/// - with `hub.py` settled, the two that reach `plug.py` are left.
#[test]
fn a_test_reaches_a_file_by_the_edges_and_by_the_uses_of_a_recording() {
    let paths = [
        "api.py",
        "hub.py",
        "mid.py",
        "plug.py",
        "test_c.py",
        "unit/test_a.py",
        "unit/test_b.py",
    ];
    let graph = frozen(&paths, &[("api.py", "mid.py"), ("test_c.py", "api.py")]);
    let actors = vec![
        Actor::Test("test_c.py".to_owned()),
        Actor::Test("unit/test_a.py".to_owned()),
        Actor::Test("unit/test_b.py".to_owned()),
        Actor::Folder("unit".to_owned()),
        Actor::File("mid.py".to_owned()),
    ];
    let used: [(&str, [&[u32]; 4]); 3] = [
        ("api.py", [&[], &[1], &[], &[]]),
        ("hub.py", [&[], &[3], &[], &[]]),
        ("plug.py", [&[], &[4], &[], &[]]),
    ];
    let asked = Asked {
        graph: &graph,
        touched: &[],
        touches: &[],
        held: &[],
    };

    let widened = widened_beside(&asked, &recording(actors, &used), &["hub.py", "plug.py"]);

    assert_eq!(
        counts(&widened.unwrap()),
        (vec![("hub.py", 2, 2), ("plug.py", 2, 0)], 3, 2)
    );
}

/// Returns what a plain count makes of `selection` on the graph `base`, whose files `any` may load any file: every test owed for a load alone walked to every file that it reaches, and for each place of the order the tests that still reach a file after it.
fn counted(selection: &Selection, base: &model::Graph, any: &BTreeSet<String>) -> Option<Widened> {
    let held = selection.tests.iter().filter(|test| {
        matches!(
            &test.reason,
            Reason::Reached {
                start: Start::LoadsAny(_),
                ..
            }
        )
    });
    let reached: Vec<BTreeSet<&str>> = held
        .map(|test| {
            let mut reached = BTreeSet::from([test.path.as_str()]);
            loop {
                let before = reached.len();
                for edge in base.edges() {
                    if reached.contains(edge.from.as_str()) {
                        reached.insert(edge.to.as_str());
                    }
                }
                if reached.len() == before {
                    break reached;
                }
            }
        })
        .collect();
    let holds = |path: &str| reached.iter().filter(|files| files.contains(path)).count();
    let mut files: Vec<&str> = any.iter().map(String::as_str).collect();
    files.retain(|path| holds(path) > 0);
    files.sort_by_key(|path| (Reverse(holds(path)), *path));
    let after = |settled: usize| {
        let rest = files.get(settled..).unwrap_or_default();
        let still = |test: &&BTreeSet<&str>| rest.iter().any(|path| test.contains(path));
        reached.iter().filter(still).count()
    };
    let falls = (1..=files.len()).min_by_key(|settled| {
        let falls = after(settled - 1) - after(*settled);
        (Reverse(falls), *settled)
    })?;
    let files = files.iter().enumerate().map(|(place, path)| Widening {
        path: (*path).to_owned(),
        tests: holds(path),
        left: after(place + 1),
    });
    Some(Widened {
        tests: reached.len(),
        files: files.collect(),
        falls,
    })
}

/// What the closure counts is what a plain walk from each test counts, on any graph, whichever base of the change it is asked of first.
///
/// Scenario: over the seeds 0 to 3999, the two sides of a change drawn by `laws::change`; its base is the head here, one of its files edited once in two, and one file in two of the others may load any file; the change is asked against that head itself, and once in four against the drawn change's other side too, that one first and last.
///
/// Expected behavior:
/// - the tests owed for a load alone, the files with their two counts, their order and the place where the count falls the furthest are those of a walk from each such test over every edge of the head, whichever base comes first;
/// - the outcome holds, so one change in ten or more holds such tests at two files.
#[test]
fn what_is_left_is_what_a_walk_from_each_test_counts() {
    let outcome = check(0..4000, |random| {
        let drawn = change(random);
        let files: Vec<String> = drawn.base.files().iter().map(ToString::to_string).collect();
        let edited: BTreeSet<&str> = if random.one_in(2) {
            random
                .pick(&files)
                .map(String::as_str)
                .into_iter()
                .collect()
        } else {
            BTreeSet::new()
        };
        let any: BTreeSet<String> = files
            .iter()
            .filter(|_| random.one_in(2))
            .filter(|path| !edited.contains(path.as_str()))
            .cloned()
            .collect();
        let (new, other) = (
            crate::drawn::frozen(&drawn.base),
            crate::drawn::frozen(&drawn.head),
        );
        let head: Graph<'_, Head> = Graph::of(&new);
        let itself = Alignment::of(Graph::of(&new), head);
        let beside = Alignment::of(Graph::of(&other), Graph::of(&new));
        let paths = || any.iter().map(String::as_str);
        let mut changes = vec![Change::new(&itself, edited.iter().copied(), paths())];
        if random.one_in(4) {
            let touched = drawn.touched.iter().map(String::as_str);
            let touched = touched.chain(edited.iter().copied());
            changes.push(Change::new(&beside, touched, paths()));
        }
        let selection = select(&head, &changes, Chains::Left);
        let plain = counted(&selection, &drawn.base, &any);

        let told = selection.widened(&changes);
        changes.reverse();
        let turned = selection.widened(&changes);

        if told != plain || turned != plain {
            return Err(format!("{told:?}, {turned:?}, {plain:?} of {drawn:?}"));
        }
        Ok(Case {
            met: told.is_some(),
            could_fail: told.is_some_and(|told| told.files.len() > 1),
        })
    });

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}
