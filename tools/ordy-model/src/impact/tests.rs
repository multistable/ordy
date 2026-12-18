// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of what a change owes, each against a statement of `docs/spec/impact.md`, and the claim of 2.4 that one walk is enough, on drawn changes.

use crate::graph::{Certainty, Edge, File, Files, Graph, IMPORT_STATEMENT, Loads};
use crate::laws::{Case, Outcome, change, check};

use super::owed::on;
use super::{Change, End, Reason, owed, untested};

use Certainty::{Certain, Possible};

/// Returns the set of the files `paths`.
fn files(paths: &[&str]) -> Files {
    paths.iter().map(|&path| path.to_owned()).collect()
}

/// Returns the graph of `paths` and `edges`, each at import by an import
/// statement.
fn given(paths: &[&str], edges: &[(&str, &str, Certainty)]) -> Graph {
    let edges = edges.iter().map(|(from, to, certainty)| {
        Edge::known(from, to, *certainty, Loads::AtImport, IMPORT_STATEMENT)
    });
    Graph::new(
        paths.iter().map(|&path| path.to_owned()).collect(),
        edges.collect(),
        Vec::new(),
    )
    .unwrap()
}

/// Returns, of `path`'s reason in what `change` owes, the files of its chain
/// after the test and where it ends; none where it is not owed or is touched
/// itself.
fn chain(change: &Change, path: &str) -> Option<(Vec<File>, End)> {
    match owed(change).remove(path)? {
        Reason::Changed => None,
        Reason::Reached(chain) => {
            let to = chain.hops.iter().map(|hop| format!("{:?}", hop.to));
            Some((to.collect(), chain.end))
        }
    }
}

/// A conftest added above a test is where the test's chain ends, and so is a module that hides another, and one that went away.
///
/// Scenario: three changes of a test that imports `rates.py`. The first adds `conftest.py`, which the test loads on the head alone. The second adds `rates/__init__.py`, which the test imports on the head in place of `rates.py`, left alone. The third removes `conftest.py`, which the test loads on the base alone.
///
/// Expected behavior:
/// - each owes the test, by a chain of one hop that ends at the file that the change touches: `conftest.py`, `rates/__init__.py` and `conftest.py`.
#[test]
fn a_chain_goes_on_to_the_touched_file_that_an_edge_that_differs_joins_it_to() {
    let test = "test_rates.py";
    let plain = given(&[test, "rates.py"], &[(test, "rates.py", Certain)]);
    let with_conftest = given(
        &[test, "conftest.py", "rates.py"],
        &[(test, "conftest.py", Certain), (test, "rates.py", Certain)],
    );
    let hidden = given(
        &[test, "rates.py", "rates/__init__.py"],
        &[(test, "rates/__init__.py", Certain)],
    );
    let of = |base: &Graph, head: &Graph, touched: &str| Change {
        base: base.clone(),
        head: head.clone(),
        touched: files(&[touched]),
        loads_any: Files::new(),
    };
    let ends = |touched: &str| {
        let hop = format!("File({touched:?})");
        Some((vec![hop], End::Touched(touched.to_owned())))
    };

    let added = of(&plain, &with_conftest, "conftest.py");
    assert_eq!(chain(&added, test), ends("conftest.py"));
    let hides = of(&plain, &hidden, "rates/__init__.py");
    assert_eq!(chain(&hides, test), ends("rates/__init__.py"));
    let removed = of(&with_conftest, &plain, "conftest.py");
    assert_eq!(chain(&removed, test), ends("conftest.py"));
}

/// A start whose edges that differ go to no touched file ends its own chain, and a file that may load any file is reached where no start is.
///
/// Scenario: a head where `app.py`, left alone, imports `new.py` in place of `old.py`, both left alone, and is imported by `test_app.py`; and `test_open.py` imports `open.py`, which may load any file. Then the same change with `app.py` the one file that may load any file.
///
/// Expected behavior:
/// - `test_app.py` is owed by a chain of one hop to `app.py`, whose edges differ, in both;
/// - `test_open.py` is owed by a chain of one hop to `open.py`, that may load any file, in the first, and not owed in the second.
#[test]
fn a_chain_ends_at_a_start_that_no_edge_joins_to_a_touched_file_and_at_a_file_that_may_load_any() {
    let paths = [
        "app.py",
        "new.py",
        "old.py",
        "open.py",
        "test_app.py",
        "test_open.py",
    ];
    let edges = |to| {
        vec![
            ("app.py", to, Certain),
            ("test_app.py", "app.py", Certain),
            ("test_open.py", "open.py", Certain),
        ]
    };
    let of = |any: &str| Change {
        base: given(&paths, &edges("old.py")),
        head: given(&paths, &edges("new.py")),
        touched: Files::new(),
        loads_any: files(&[any]),
    };

    for any in ["open.py", "app.py"] {
        let hop = vec!["File(\"app.py\")".to_owned()];
        let ends = End::Differing("app.py".to_owned());
        assert_eq!(chain(&of(any), "test_app.py"), Some((hop, ends)), "{any}");
    }
    let open = chain(&of("open.py"), "test_open.py");
    let hop = vec!["File(\"open.py\")".to_owned()];
    assert_eq!(open, Some((hop, End::LoadsAny("open.py".to_owned()))));
    assert_eq!(chain(&of("app.py"), "test_open.py"), None);
}

/// A touched file is untested where no test reaches it on either graph, and a test module never is.
///
/// Scenario: a change that touches `gone.py`, which the base's test reaches and the head does not hold; `fresh.py`, which the head's test reaches by a possible edge; `lone.py`, which no test reaches; and `test_lone.py`, which nothing reaches.
///
/// Expected behavior:
/// - `lone.py` alone is untested.
#[test]
fn a_touched_file_that_no_test_reaches_on_either_graph_is_untested() {
    let test = "test_a.py";
    let change = Change {
        base: given(
            &[test, "gone.py", "lone.py", "test_lone.py"],
            &[(test, "gone.py", Certain)],
        ),
        head: given(
            &[test, "fresh.py", "lone.py", "test_lone.py"],
            &[(test, "fresh.py", Possible)],
        ),
        touched: files(&["fresh.py", "gone.py", "lone.py", "test_lone.py"]),
        loads_any: Files::new(),
    };

    assert_eq!(untested(&change), files(&["lone.py"]));
}

/// Before the first start of a route no file's edges differ, so a walk of either graph gives each test the same chain to the nearest start.
///
/// Scenario: over the seeds 0 to 1999, a change drawn by `laws::change`, and for each test of both graphs that it leaves alone, the witness to the starts on the base's graph and on the head's.
///
/// Expected behavior:
/// - the two are the same, hop for hop, or neither is there;
/// - the outcome holds, so one change in ten or more has a test whose chain has a hop.
#[test]
fn one_walk_on_either_graph_gives_each_test_the_same_chain() {
    let outcome = check(0..2000, |random| {
        let change = change(random);
        let starts = change.starts();
        let (mut met, mut telling) = (false, false);
        for test in change.suite().difference(&change.touched) {
            let base = on(&change.base, test, &starts);
            let head = on(&change.head, test, &starts);
            if base != head {
                return Err(format!("{test}: {base:?}, {head:?} of {change:?}"));
            }
            met = true;
            telling |= base.is_some_and(|found| !found.hops.is_empty());
        }
        Ok(Case {
            met,
            could_fail: telling,
        })
    });

    assert!(matches!(outcome, Outcome::Held { .. }), "{outcome:?}");
}
