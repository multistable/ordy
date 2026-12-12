// SPDX-License-Identifier: MIT OR Apache-2.0
//! The end that a chain takes of several, the reason that a test shows of two bases, and the order of the causes, on graphs written by hand (2.6, 2.8 and 3.3 of `docs/spec/impact.md`).

use graph::{Alignment, Builder, Certainty, Graph, Head, Kind, Loads, Snapshot};
use ordy_impact::{Cause, Chains, Change, Reason, Selection, Start, select};

use Certainty::{Certain, Possible};

/// An edge as a test writes it: the file that it leaves, the one that it goes to, and how sure it is.
type Written<'a> = (&'a str, &'a str, Certainty);

/// Returns a graph of `paths` and `edges`, each at import by an import
/// statement.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn frozen(paths: &[&str], edges: &[Written<'_>]) -> Snapshot {
    let mut builder = Builder::default();
    for path in paths {
        builder.file(path, Kind::Source);
    }
    for (from, to, certainty) in edges {
        let label = "import statement";
        builder.edge(from, to, *certainty, Loads::AtImport, label, None);
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// What a base is to a test of a selection: its graph, the files that the
/// change touches, and those that may load any file.
type Against<'a> = (&'a Snapshot, &'a [&'a str], &'a [&'a str]);

/// Returns what the change of `head` against each of `bases` owes.
fn selected(head: &Snapshot, bases: &[Against<'_>]) -> Selection {
    let head: Graph<'_, Head> = Graph::of(head);
    let aligned: Vec<Alignment<'_, '_>> = bases
        .iter()
        .map(|(base, _, _)| Alignment::of(Graph::of(base), head))
        .collect();
    let changes: Vec<Change<'_, '_, '_>> = aligned
        .iter()
        .zip(bases)
        .map(|(aligned, (_, touched, any))| {
            Change::new(aligned, touched.iter().copied(), any.iter().copied())
        })
        .collect();
    select(&head, &changes, Chains::Left)
}

/// Returns a chain's reason, its end a file that the change touches.
fn reached(certainty: Certainty, hops: usize, touched: &str) -> Reason {
    Reason::Reached {
        certainty,
        hops,
        start: Start::Touched(touched.to_owned()),
    }
}

/// Of the edges of a test that differ and go to touched files, its chain goes on by a certain one, then by one of the head, then by the first by path.
///
/// Scenario: a test, left alone, that loads touched files. On the base it loads `a.py` and on the head it does not, as the members say: `a.py` certainly, and `b.py` on the head, possibly; `a.py` certainly, and `c.py` and `b.py` on the head, certainly; `a.py` alone, certainly.
///
/// Expected behavior:
/// - the chain ends at `a.py`, the one certain edge, though it went away;
/// - it ends at `b.py`, certain, of the head, and before `c.py` by path;
/// - it ends at `a.py`, the one edge that differs.
#[test]
fn a_chain_goes_on_by_a_certain_edge_then_by_one_of_the_head_then_by_the_first_path() {
    let test = "test_x.py";
    let paths = ["a.py", "b.py", "c.py", test];
    let base = frozen(&paths, &[(test, "a.py", Certain)]);
    let touched = ["a.py", "b.py", "c.py"];

    let members: [(&[Written<'_>], &str); 3] = [
        (&[(test, "b.py", Possible)], "a.py"),
        (&[(test, "b.py", Certain), (test, "c.py", Certain)], "b.py"),
        (&[], "a.py"),
    ];
    for (edges, end) in members {
        // The test imports every file that its head's edges name, beside the
        // touched files that nothing joins it to.
        let head = frozen(&paths, edges);
        let selection = selected(&head, &[(&base, &touched, &[])]);
        assert_eq!(selection.tests.len(), 1, "{end}");
        assert_eq!(selection.tests[0].reason, reached(Certain, 1, end), "{end}");
    }
}

/// A test owed against several bases shows the first of its reasons: that the change touches it, then a chain to a start, the certain, then the shorter, and a file that may load any file last.
///
/// Scenario: a head whose tests are joined to the files that each base's change touches: `test_both.py` touched against the second base alone; `test_sure.py` reaching a touched file possibly by one hop against the first and certainly by two against the second; `test_near.py` certainly by two against the first and by one against the second; and `test_open.py`, that may load any file against the first, and reaches a touched file possibly by one hop against the second.
///
/// Expected behavior:
/// - `test_both.py` is owed as touched, against the second base;
/// - `test_sure.py` by its certain chain of two hops, against the second;
/// - `test_near.py` by its chain of one hop, against the second;
/// - `test_open.py` by its possible chain to the touched file, against the second.
#[test]
fn a_test_shows_the_first_reason_that_one_of_its_bases_gives() {
    let paths = [
        "far.py",
        "near.py",
        "one.py",
        "test_both.py",
        "test_near.py",
        "test_open.py",
        "test_sure.py",
        "two.py",
    ];
    let edges = [
        ("near.py", "far.py", Certain),
        ("test_both.py", "one.py", Certain),
        ("test_near.py", "near.py", Certain),
        ("test_open.py", "two.py", Possible),
        ("test_sure.py", "near.py", Certain),
        ("test_sure.py", "one.py", Possible),
    ];
    let graph = frozen(&paths, &edges);

    let first: Against<'_> = (&graph, &["one.py"], &["test_open.py"]);
    let second: Against<'_> = (&graph, &["far.py", "test_both.py", "two.py"], &[]);
    let selection = selected(&graph, &[first, second]);

    let shown: Vec<(&str, &Reason, usize)> = selection
        .tests
        .iter()
        .map(|owed| (owed.path.as_str(), &owed.reason, owed.against))
        .collect();
    assert_eq!(
        shown,
        [
            ("test_both.py", &Reason::Changed, 1),
            ("test_near.py", &reached(Certain, 2, "far.py"), 1),
            ("test_open.py", &reached(Possible, 1, "two.py"), 1),
            ("test_sure.py", &reached(Certain, 2, "far.py"), 1),
        ]
    );

    let nearer: Against<'_> = (&graph, &["near.py"], &[]);
    let selection = selected(&graph, &[second, nearer]);
    let near = selection
        .tests
        .iter()
        .find(|owed| owed.path == "test_near.py");
    let near = near.map(|owed| (&owed.reason, owed.against));
    assert_eq!(near, Some((&reached(Certain, 1, "near.py"), 1)));
}

/// Of two chains as sure and as short against two bases, a test shows the one that ends at a file that the change touches before one that ends at a file that it leaves alone, though that one's path comes first and its base does.
///
/// Scenario: a criss-cross history of two merge bases. Against the first, the change touches nothing and moves an edge of `a.py`, which the test loads, so the test's chain is one certain hop to `a.py`, left alone; against the second, the change touches `z.py`, which the test loads, one certain hop.
///
/// Expected behavior:
/// - the test is owed by its chain to `z.py`, against the second base.
#[test]
fn a_chain_to_a_touched_file_comes_before_one_to_a_file_left_alone() {
    let test = "test_x.py";
    let paths = ["a.py", "m.py", test, "z.py"];
    let head = frozen(&paths, &[(test, "a.py", Certain), (test, "z.py", Certain)]);
    let moved = frozen(
        &paths,
        &[
            (test, "a.py", Certain),
            (test, "z.py", Certain),
            ("a.py", "m.py", Certain),
        ],
    );

    let selection = selected(&head, &[(&moved, &[], &[]), (&head, &["z.py"], &[])]);

    let shown: Vec<(&str, &Reason, usize)> = selection
        .tests
        .iter()
        .map(|owed| (owed.path.as_str(), &owed.reason, owed.against))
        .collect();
    assert_eq!(shown, [(test, &reached(Certain, 1, "z.py"), 1)]);
}

/// Of two chains that end at touched files, as sure and as short, against two bases, a test shows the one whose last file comes first by path, though its base is the second.
///
/// Scenario: a test that loads `a.py` and `z.py`; against the first base the change touches `z.py`, and against the second `a.py`.
///
/// Expected behavior:
/// - the test is owed by its chain to `a.py`, against the second base.
#[test]
fn of_two_chains_to_touched_files_the_first_by_path_is_shown() {
    let test = "test_x.py";
    let paths = ["a.py", test, "z.py"];
    let graph = frozen(&paths, &[(test, "a.py", Certain), (test, "z.py", Certain)]);

    let selection = selected(
        &graph,
        &[(&graph, &["z.py"], &[]), (&graph, &["a.py"], &[])],
    );

    let shown: Vec<(&str, &Reason, usize)> = selection
        .tests
        .iter()
        .map(|owed| (owed.path.as_str(), &owed.reason, owed.against))
        .collect();
    assert_eq!(shown, [(test, &reached(Certain, 1, "a.py"), 1)]);
}

/// Of two reasons that are equal, against two bases, a test shows the one against the first base.
///
/// Scenario: a test that loads `z.py`, which the change touches against each of two bases whose graphs are the same.
///
/// Expected behavior:
/// - the test is owed by its chain to `z.py`, against the first base.
#[test]
fn of_two_equal_reasons_the_one_against_the_first_base_is_shown() {
    let test = "test_x.py";
    let graph = frozen(&["z.py", test], &[(test, "z.py", Certain)]);

    let selection = selected(
        &graph,
        &[(&graph, &["z.py"], &[]), (&graph, &["z.py"], &[])],
    );

    let shown: Vec<(&str, &Reason, usize)> = selection
        .tests
        .iter()
        .map(|owed| (owed.path.as_str(), &owed.reason, owed.against))
        .collect();
    assert_eq!(shown, [(test, &reached(Certain, 1, "z.py"), 0)]);
}

/// The causes stand the one that the most tests end at first, then by path, and a file that the change touches is none that may load any file.
///
/// Scenario: a change that touches `hub.py`, which two tests load, `b.py` and `a.py`, which one test each loads, and `test_own.py`; each of them given as a file that may load any file too.
///
/// Expected behavior:
/// - the causes are `hub.py` with two, then `a.py`, `b.py` and `test_own.py` with one each;
/// - the suite counts the five test modules, and four and the touched one are owed.
#[test]
fn the_causes_stand_by_how_many_tests_they_pull_then_by_path() {
    let tests = [
        "test_1.py",
        "test_2.py",
        "test_3.py",
        "test_4.py",
        "test_own.py",
    ];
    let sources = ["a.py", "b.py", "hub.py"];
    let paths: Vec<&str> = sources.iter().chain(&tests).copied().collect();
    let edges = [
        ("test_1.py", "hub.py", Certain),
        ("test_2.py", "hub.py", Certain),
        ("test_3.py", "b.py", Certain),
        ("test_4.py", "a.py", Certain),
    ];
    let graph = frozen(&paths, &edges);
    let touched = ["a.py", "b.py", "hub.py", "test_own.py"];
    let selection = selected(&graph, &[(&graph, &touched, &touched)]);

    let cause = |start: &str, tests| Cause {
        start: start.to_owned(),
        tests,
    };
    let expected = [
        cause("hub.py", 2),
        cause("a.py", 1),
        cause("b.py", 1),
        cause("test_own.py", 1),
    ];
    assert_eq!(selection.causes, expected);
    assert_eq!((selection.suite, selection.tests.len()), (5, 5));
}
