// SPDX-License-Identifier: MIT OR Apache-2.0
//! A stage of policy returns at least what it was given: it adds tests and explains paths, and takes no test away (section 7 of `docs/spec/impact.md`).

use std::collections::{BTreeMap, BTreeSet};

use graph::{Graph, Head, Selector};
use ordy_impact::{Actor, Declared, Owes, Paths, Policy, Reason, Staged, Touch};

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

/// A stage adds a test that no other reason owes, keeps each that one owes with its reason, and explains a path only where an entry holds it.
///
/// Scenario: `test_a.py` and `test_c.py` opened `data.json` and `test_b.py` nothing, as a recording that names all three shows; the change edits `data.json` and `notes.txt`; a policy owes `test_a.py` and `test_b.py` on every change and holds `notes.txt` as inert.
///
/// Expected behavior:
/// - `test_a.py` keeps its reason, the recording's, `test_b.py` is owed by the stage with its entry's `why`, and `test_c.py`, which the policy names not, is still owed by the recording;
/// - `notes.txt`, which nothing else explains, is explained by the stage, and nothing else changes.
#[test]
fn a_stage_of_policy_adds_and_takes_no_test_away() {
    let tests = ["test_a.py", "test_b.py", "test_c.py"];
    let graph = frozen(&tests, &[]);
    let actors = tests
        .iter()
        .map(|test| Actor::Test((*test).to_owned()))
        .collect();
    let recording = recording(actors, &[("data.json", [&[0, 2], &[], &[], &[]])]);
    let asked = Asked {
        graph: &graph,
        touched: &[],
        touches: &[("data.json", Touch::Edited), ("notes.txt", Touch::Edited)],
        held: &[],
    };
    let policy = Policy {
        owes: vec![Owes {
            change: None,
            tests: Selector::read("test_a.py union test_b.py", "").unwrap(),
            why: "They read every file.".to_owned(),
        }],
        inert: vec![Declared {
            change: paths(&["notes.txt"]),
            why: "Prose.".to_owned(),
        }],
        ..Policy::default()
    };
    let head: Graph<'_, Head> = Graph::of(&graph);
    let changed: BTreeSet<String> = ["data.json", "notes.txt"].map(str::to_owned).into();

    let before = selected(&asked, &recording);
    let staged = policy.staged(&head, &changed);
    let after = before.clone().staged(&staged);

    let why = "They read every file.".to_owned();
    let expected = Staged {
        tests: BTreeMap::from([
            ("test_a.py".to_owned(), why.clone()),
            ("test_b.py".to_owned(), why.clone()),
        ]),
        explained: BTreeSet::from(["notes.txt".to_owned()]),
        everything: BTreeMap::new(),
    };
    assert_eq!(staged, expected);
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
            ("test_c.py", &recorded(1, touched("data.json")))
        ]
    );
    assert_eq!(before.unexplained, ["notes.txt"]);
    assert_eq!(after.unexplained, Vec::<String>::new());
    assert_eq!(
        (after.ran, after.untested, after.unmodelled),
        (before.ran, before.untested, before.unmodelled)
    );
}
