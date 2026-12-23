// SPDX-License-Identifier: MIT OR Apache-2.0
//! A change that is empty owes what the policy owes on every change alone; and what is no empty change though no text of a module differs (2.1 and 2.10 of `docs/spec/impact.md`).

use impact::{Actor, Ran};
use ports::{MemoryProjects, MemoryTree, Revision, TreePath};

use super::super::policy::{OWN, asked as policed, entries, projects, table, text};
use super::super::recorded::{asked_of, recording};
use super::super::{owed, these, with};
use super::plugged::plugged;
use crate::check::tests::{FOLDER, engine, engine_of, history, tree};
use crate::engine::{Asked, Engine};
use crate::impact::{Asking, Impacted};

/// Returns whether `impacted` is empty and says nothing else of a change: no test owed, no cause, no ground, nothing changed.
fn says_nothing(impacted: &Impacted) -> bool {
    impacted.untouched
        && impacted.tests.is_empty()
        && impacted.causes.is_empty()
        && impacted.grounds.is_empty()
        && impacted.changed.is_empty()
        && impacted.widened.is_none()
}

/// An empty change owes no test for a file that may load any file and holds no ground, whatever recording it is given, since nothing that a test uses is other than at the base.
///
/// Scenario: `shop/plugins.py` loads a module whose name it makes as it runs, and `tests/test_plugins.py` loads it. The working tree and the commit `c2` hold what the base `c1` holds, and each is asked with no recording; the working tree is asked too with a whole and fresh recording that names neither that test nor any load, with one of part of the suite, and with one that is stale.
///
/// Expected behavior:
/// - each answer is empty, with no test, no cause and no ground;
/// - the recording that is given is named, with no count of loads.
#[test]
fn an_empty_change_owes_no_test_for_a_load_and_holds_no_ground() {
    let files = plugged();
    let engine = engine(&files, history(&files, &files), MemoryProjects::new());
    let ask = |asked: Asked| engine.impact(&asked, &Asking::of(None, None)).unwrap();
    let recorded = |ran: Ran, hours: i64| {
        let used = recording("c0", ran, Actor::Run);
        let head = tree(Revision::Working, &files);
        asked_of(&files, head, hours, Some(Ok(used)))
    };

    let plain = [
        ask(Asked::at(FOLDER)),
        ask(Asked::at(FOLDER).at_revision("c2")),
    ];
    let given = [
        recorded(Ran::Whole, 1),
        recorded(Ran::Part, 1),
        recorded(Ran::Whole, 1_000),
    ];

    for (at, impacted) in plain.iter().chain(&given).enumerate() {
        assert!(says_nothing(impacted), "{at}: {impacted:?}");
    }
    for impacted in &given {
        let read = impacted.recording.as_ref().unwrap();
        assert_eq!((read.name.as_str(), read.unmodelled), ("r7", None));
    }
}

/// An empty change owes the tests that an entry of the policy owes on every change, and no other.
///
/// Scenario: beside a file that may load any file and a test that loads it, a policy owes `tests/test_alone.py` on every change, and `tests/test_orders.py` on a change to `shop`; the head holds what its base holds.
///
/// Expected behavior:
/// - the change is empty and owes `tests/test_alone.py` alone, by its entry's `why`, with no ground.
#[test]
fn an_empty_change_owes_what_the_policy_owes_on_every_change() {
    let policy = table(&[(
        "owes",
        entries(&[
            &[
                ("tests", text("//tests/test_alone.py")),
                ("why", text("It reads the clock.")),
            ],
            &[
                ("change", text("//shop")),
                ("tests", text("//tests/test_orders.py")),
                ("why", text("It reads the shop's files.")),
            ],
        ]),
    )]);
    let files = with(&plugged(), "ordy.toml", OWN);

    let impacted = policed(&files, &files, projects(&[(OWN, &policy)])).unwrap();

    assert!(impacted.untouched);
    assert_eq!(
        owed(&impacted),
        these(&[("tests/test_alone.py", "stage It reads the clock.")])
    );
    assert_eq!(impacted.grounds, []);
}

/// Returns the tree of `files` at `revision`, with a submodule at `vendored` whose files are as `held` names them.
fn holding(revision: Revision, files: &[(&str, &str)], held: &str) -> MemoryTree {
    let at = TreePath::new("vendored").unwrap();
    let tree = tree(revision, files);
    tree.with_nested_holding(at, held).unwrap()
}

/// A change that git lists is never empty, though it changes the text of no module: the tests owed for a load stay owed.
///
/// Scenario: beside a file that may load any file and a test that loads it, the base holds `run.sh` and a submodule at `vendored`. The members are four heads: the commit `c2`, with the line ends of `shop/rates.py` as CRLF; and the working tree with `run.sh` as a file that may be run, with `shop/rates.py` as one, and with the submodule holding other files.
///
/// Expected behavior:
/// - no answer is empty, and each owes `tests/test_plugins.py` for the call on line 3;
/// - the paths changed are none for the two of `shop/rates.py`, whose text is the same, `run.sh`, and `vendored`.
#[test]
fn a_change_of_line_ends_of_a_mode_or_of_a_submodule_is_not_empty() {
    let files = with(&plugged(), "run.sh", "exit 0\n");
    let ends = with(&files, "shop/rates.py", "RATE = 1\r\n");
    let runs = |path: &str| {
        let head = holding(Revision::Working, &files, "one");
        head.with_executable(TreePath::new(path).unwrap())
    };
    let recorded = || Asked::at(FOLDER).at_revision("c2");
    let heads = [
        (
            holding(Revision::Working, &files, "one"),
            recorded(),
            vec![],
        ),
        (runs("run.sh"), Asked::at(FOLDER), vec!["run.sh"]),
        (runs("shop/rates.py"), Asked::at(FOLDER), vec![]),
        (
            holding(Revision::Working, &files, "two"),
            Asked::at(FOLDER),
            vec!["vendored"],
        ),
    ];

    for (at, (head, asked, changed)) in heads.into_iter().enumerate() {
        let commit = |id: &str, files| holding(Revision::Fixed(id.to_owned()), files, "one");
        let history = ports::MemoryRevisions::new()
            .with("c1", commit("c1", &files))
            .with_parents("c2", commit("c2", &ends), &["c1"])
            .named("HEAD", "c1")
            .named("origin/main", "c1")
            .with_default("origin/main");
        let impacted = engine_of(head, history, MemoryProjects::new())
            .impact(&asked, &Asking::of(None, None))
            .unwrap();

        assert!(!impacted.untouched, "{at}");
        assert_eq!(impacted.changed, changed, "{at}");
        let call = "possible 1 unresolved shop/plugins.py:3 importlib.import_module";
        assert_eq!(
            owed(&impacted),
            these(&[("tests/test_plugins.py", call)]),
            "{at}"
        );
    }
}

/// A working tree whose files differ from the base's by their line ends alone, of a module and of a file that is no Python alike, is an empty change: it may be what git checked out.
///
/// Scenario: beside a file that may load any file and a test that loads it, the base holds `run.sh`, and the working tree holds `shop/rates.py` and `run.sh` with their line ends as CRLF; then `run.sh` with another line too.
///
/// Expected behavior:
/// - the first is empty and says nothing of a change;
/// - the second is not, and `run.sh` alone is changed.
#[test]
fn a_working_tree_whose_line_ends_alone_differ_is_an_empty_change() {
    let files = with(&plugged(), "run.sh", "exit 0\n");
    let python = with(&files, "shop/rates.py", "RATE = 1\r\n");
    let ends = with(&python, "run.sh", "exit 0\r\n");
    let edited = with(&python, "run.sh", "exit 1\r\n");
    let asked = |head: &[(&str, &str)]| {
        engine(head, history(&files, head), MemoryProjects::new())
            .impact(&Asked::at(FOLDER), &Asking::of(None, None))
            .unwrap()
    };

    let (turned, edited) = (asked(&ends), asked(&edited));

    assert!(says_nothing(&turned), "{turned:?}");
    assert!(!edited.untouched);
    assert_eq!(edited.changed, ["run.sh"]);
}
