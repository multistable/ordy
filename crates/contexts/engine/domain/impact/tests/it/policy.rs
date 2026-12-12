// SPDX-License-Identifier: MIT OR Apache-2.0
//! A stage of policy returns at least what it was given: it adds tests and explains paths, and takes no test away (section 7 of `docs/spec/impact.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{Graph, Head, Selector};
use ordy_impact::{Actor, Declared, Owes, Paths, Policy, Reason, Touch};

use crate::asked::{Asked, frozen, recorded, recording, selected, touched};

/// Returns the paths that `texts` write.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn paths(texts: &[&str]) -> Paths {
    Paths(
        texts
            .iter()
            .map(|text| Selector::read(text, "").unwrap())
            .collect(),
    )
}

/// A stage adds a test that no other reason owes, keeps each that one owes with its reason, and the run's uses, even of the paths that it explains, and explains a path only where an entry holds it.
///
/// Scenario: `test_a.py` and `test_c.py` opened `data.json`, and the run as a whole opened `run.json`, as a recording that names the four tests shows; the change edits `data.json`, `notes.txt`, `run.json` and the test `test_d.py`; a policy owes `test_a.py` and `test_b.py` on every change and holds all four paths as inert.
///
/// Expected behavior:
/// - `test_a.py` and `test_c.py` keep the recording's reason, `test_d.py` its own, `changed`, and `test_b.py` is owed by the stage with its entry's `why`;
/// - the run's use of `run.json` stays, and `notes.txt`, which nothing else explains, is explained by the stage.
#[test]
fn a_stage_of_policy_adds_and_takes_no_test_away() {
    let tests = ["test_a.py", "test_b.py", "test_c.py", "test_d.py"];
    let graph = frozen(&tests, &[]);
    let actors = tests
        .iter()
        .map(|test| Actor::Test((*test).to_owned()))
        .chain([Actor::Run])
        .collect();
    let used: [(&str, [&[u32]; 4]); 2] = [
        ("data.json", [&[0, 2], &[], &[], &[]]),
        ("run.json", [&[4], &[], &[], &[]]),
    ];
    let recording = recording(actors, &used);
    let paths_changed = ["data.json", "notes.txt", "run.json", "test_d.py"];
    let touches: Vec<(&str, Touch)> = paths_changed
        .iter()
        .map(|path| (*path, Touch::Edited))
        .collect();
    let asked = Asked {
        graph: &graph,
        touched: &["test_d.py"],
        touches: &touches,
        held: &[],
    };
    let policy = Policy {
        owes: vec![Owes {
            change: None,
            tests: Selector::read("test_a.py union test_b.py", "").unwrap(),
            why: "They read every file.".to_owned(),
        }],
        inert: vec![Declared {
            change: paths(&paths_changed),
            why: "Prose.".to_owned(),
        }],
        ..Policy::default()
    };
    let head: Graph<'_, Head> = Graph::of(&graph);
    let changed: BTreeSet<String> = paths_changed.map(str::to_owned).into();
    let suite: BTreeSet<String> = tests.map(str::to_owned).into();

    let before = selected(&asked, &recording);
    let staged = policy.staged(&head, &changed, &suite);
    let after = before.clone().staged(&staged);

    let why = "They read every file.".to_owned();
    let tests_owed = BTreeMap::from([
        ("test_a.py".to_owned(), why.clone()),
        ("test_b.py".to_owned(), why.clone()),
    ]);
    assert_eq!((staged.tests, staged.explained), (tests_owed, changed));
    let reasons: Vec<(&str, &Reason)> = after
        .tests
        .iter()
        .map(|test| (test.path.as_str(), &test.reason))
        .collect();
    assert_eq!(
        reasons,
        [
            ("test_a.py", &recorded(1, touched("data.json"))),
            ("test_b.py", &Reason::Stage { why }),
            ("test_c.py", &recorded(1, touched("data.json"))),
            ("test_d.py", &Reason::Changed),
        ]
    );
    assert_eq!(before.unexplained, ["notes.txt"]);
    assert_eq!(after.unexplained, Vec::<String>::new());
    assert_eq!(after.ran, ["run.json"]);
    assert_eq!(
        (after.ran, after.untested, after.unmodelled),
        (before.ran, before.untested, before.unmodelled)
    );
}
