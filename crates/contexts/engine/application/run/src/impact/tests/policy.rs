// SPDX-License-Identifier: MIT OR Apache-2.0
//! The repository's policy of selection, read from the table `impact` of its configuration: what each entry adds, the suite, the ceiling and the groups declined, a change to the policy itself, and what the reading refuses (section 7 of `docs/spec/impact.md`).

use std::collections::BTreeMap;

use declarations::Why;
use impact::{Actor, Ran};
use ports::{MemoryProjects, MemoryRevisions, Tool, Value};

use super::recorded::{Given, HOUR, recording};
use super::{SHOP, owed, these, with};
use crate::Because;
use crate::check::Unjudged;
use crate::check::tests::{FOLDER, commit, engine, history};
use crate::engine::{Asked, Engine};
use crate::impact::{Asking, Ground, Impacted, Input, Unimpacted, Unrecorded};

/// The bytes of the head's `ordy.toml`.
pub(super) const OWN: &str = "[impact]\n";

/// Returns a text.
pub(super) fn text(text: &str) -> Value {
    Value::Text(text.to_owned())
}

/// Returns the table of `pairs`.
pub(super) fn table(pairs: &[(&str, Value)]) -> Tool {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), value.clone()))
        .collect::<BTreeMap<_, _>>()
}

/// Returns a list of the tables of `entries`.
pub(super) fn entries(entries: &[&[(&str, Value)]]) -> Value {
    Value::List(
        entries
            .iter()
            .map(|pairs| Value::Table(table(pairs)))
            .collect(),
    )
}

/// Returns the reader of projects for which each `ordy.toml` of the bytes of `policies` holds the table `impact` that it gives.
pub(super) fn projects(policies: &[(&str, &Tool)]) -> MemoryProjects {
    policies
        .iter()
        .fold(MemoryProjects::new(), |projects, (own, policy)| {
            let keys: Vec<String> = policy.keys().cloned().collect();
            projects
                .with_keys(own.as_bytes(), &[], Ok(Some(vec!["impact".to_owned()])))
                .with_keys(own.as_bytes(), &["impact"], Ok(Some(keys)))
                .with_table(own.as_bytes(), &["impact"], (*policy).clone())
        })
}

/// Returns what the working tree `head` owes against `base`, each with `ordy.toml` of the bytes that `projects` reads.
pub(super) fn asked(
    base: &[(&str, &str)],
    head: &[(&str, &str)],
    projects: MemoryProjects,
) -> Result<Impacted, Unimpacted> {
    engine(head, history(base, head), projects).impact(&Asked::at(FOLDER), &Asking::of(None, None))
}

/// Each entry widens: `everything` makes its path an input, an `owes` owes its tests on a change to its paths, or on every change where it names none, and an `inert` path is no ground; each test so owed says its entry's `why`.
///
/// Scenario: the shop beside `config/settings.yaml`, `api/schema.json` and `docs/guide.md`, which the change edits, and `ordy.toml`; a policy whose `everything` holds `config/settings.yaml`, whose first `owes` owes `tests/test_alone.py` on a change to `api`, whose second owes `tests/test_orders.py` on every change, whose third owes `tests/test_gone.py`, which names no test, and whose `inert` holds `docs`.
///
/// Expected behavior:
/// - both tests are owed by the stage, each with its entry's `why`, and the entry that names no test owes nothing and refuses nothing;
/// - the grounds are the input `config/settings.yaml`, by its entry's `why`, the ceiling and no recording: no path is unread.
#[test]
fn each_entry_widens_and_says_why() {
    let base = with(
        &with(
            &with(
                &with(&SHOP, "ordy.toml", OWN),
                "config/settings.yaml",
                "a: 1\n",
            ),
            "api/schema.json",
            "{}\n",
        ),
        "docs/guide.md",
        "Old.\n",
    );
    let head = with(
        &with(
            &with(&base, "config/settings.yaml", "a: 2\n"),
            "api/schema.json",
            "[]\n",
        ),
        "docs/guide.md",
        "New.\n",
    );
    let policy = table(&[
        (
            "everything",
            entries(&[&[
                ("change", text("//config/settings.yaml")),
                ("why", text("Every test runs under it.")),
            ]]),
        ),
        (
            "owes",
            entries(&[
                &[
                    ("change", text("//api")),
                    ("tests", text("//tests/test_alone.py")),
                    ("why", text("It compares the schema.")),
                ],
                &[
                    ("tests", text("//tests/test_orders.py")),
                    ("why", text("It reads the whole tree.")),
                ],
                &[
                    ("tests", text("//tests/test_gone.py")),
                    ("why", text("It was removed.")),
                ],
            ]),
        ),
        (
            "inert",
            entries(&[&[("change", text("//docs")), ("why", text("Prose."))]]),
        ),
    ]);

    let impacted = asked(&base, &head, projects(&[(OWN, &policy)])).unwrap();

    assert_eq!(
        owed(&impacted),
        these(&[
            ("tests/test_alone.py", "stage It compares the schema."),
            ("tests/test_orders.py", "stage It reads the whole tree."),
        ])
    );
    let input = Ground::Input {
        paths: vec![(
            "config/settings.yaml".to_owned(),
            Input::Declared("Every test runs under it.".to_owned()),
        )],
    };
    assert_eq!(
        impacted.grounds,
        [
            input,
            Ground::Ceiling { share: (1, 2) },
            Ground::Unrecorded(Unrecorded::NotGiven)
        ]
    );
}

/// A data file stands for its nearest package's tests, or for the tests beneath the folder so many above it, only where an entry of `stands_for` says so.
///
/// Scenario: the shop and `test_root.py`, a test at the top, beside `shop/rates.yaml` and `tests/data/rows.json`, which the change edits, and `ordy.toml`; asked with no policy, then with one whose first `stands_for` lets a path under `shop` stand for its package and whose second lets one under `tests` stand for the folder two above it.
///
/// Expected behavior:
/// - with no policy, no test is owed, and both paths are unread;
/// - with it, `tests/test_orders.py` is owed by the package, which it reaches, and `tests/test_alone.py` by the folder `tests`, and not `test_root.py`, which stands above it; no path is unread.
#[test]
fn a_path_stands_for_tests_only_where_the_policy_says_so() {
    let base = with(
        &with(
            &with(&with(&SHOP, "test_root.py", "x = 1\n"), "ordy.toml", OWN),
            "shop/rates.yaml",
            "rate: 1\n",
        ),
        "tests/data/rows.json",
        "[]\n",
    );
    let head = with(
        &with(&base, "shop/rates.yaml", "rate: 2\n"),
        "tests/data/rows.json",
        "[1]\n",
    );
    let policy = table(&[(
        "stands_for",
        entries(&[
            &[
                ("change", text("//shop")),
                ("as", text("package")),
                ("why", text("A package loads its data.")),
            ],
            &[
                ("change", text("//tests")),
                ("as", text("folder")),
                ("up", Value::Written("2".to_owned())),
                ("why", text("Fixtures are read beside them.")),
            ],
        ]),
    )]);

    let none = asked(&base, &head, projects(&[(OWN, &table(&[]))])).unwrap();
    let stood = asked(&base, &head, projects(&[(OWN, &policy)])).unwrap();

    let unread = Ground::Unread {
        paths: vec![
            "shop/rates.yaml".to_owned(),
            "tests/data/rows.json".to_owned(),
        ],
    };
    assert_eq!((owed(&none), none.grounds[0].clone()), (these(&[]), unread));
    assert_eq!(
        owed(&stood),
        these(&[
            (
                "tests/test_alone.py",
                "stage Fixtures are read beside them."
            ),
            ("tests/test_orders.py", "stage A package loads its data."),
        ])
    );
    assert!(
        !stood
            .grounds
            .iter()
            .any(|ground| matches!(ground, Ground::Unread { .. }))
    );
}

/// The suite bounds the tests chosen among, the ceiling may be lowered, and a declined group's path is unread until an entry holds it.
///
/// Scenario: the shop beside `uv.lock` and `ordy.toml`; the change edits `shop/rates.py` and `uv.lock`; the policy's suite is `tests/test_orders.py` alone, its ceiling `0.4`, and it declines the group `lock`.
///
/// Expected behavior:
/// - the suite is one test, and `tests/test_orders.py` is owed by its chain;
/// - the grounds are `uv.lock` unread, the ceiling at the policy's share, and no recording: no input.
#[test]
fn the_suite_the_ceiling_and_the_groups_declined_are_the_policy_s() {
    let base = with(&with(&SHOP, "ordy.toml", OWN), "uv.lock", "version = 1\n");
    let head = with(
        &with(&base, "uv.lock", "version = 2\n"),
        "shop/rates.py",
        "RATE = 2\n",
    );
    let policy = table(&[
        ("suite", text("//tests/test_orders.py")),
        ("ceiling", Value::Written("0.4".to_owned())),
        ("decline", Value::List(vec![text("lock")])),
    ]);

    let impacted = asked(&base, &head, projects(&[(OWN, &policy)])).unwrap();

    assert_eq!(impacted.suite, ["tests/test_orders.py"]);
    assert_eq!(
        owed(&impacted),
        these(&[("tests/test_orders.py", "2 shop/rates.py")])
    );
    let unread = Ground::Unread {
        paths: vec!["uv.lock".to_owned()],
    };
    let ceiling = Ground::Ceiling { share: (2, 5) };
    assert_eq!(
        impacted.grounds,
        [unread, ceiling, Ground::Unrecorded(Unrecorded::NotGiven)]
    );
}

/// A change to the policy itself is an input, so that no change narrows its own run; a change that leaves the policy as it reads is none.
///
/// Scenario: the shop and `ordy.toml`; one change rewrites the file's bytes and moves the ceiling from `0.5` to `0.4`; another writes the same ceiling as `0.50`, a number that reads as the same value.
///
/// Expected behavior:
/// - the first's grounds begin with the input `ordy.toml`, as the policy;
/// - the second's hold no input.
#[test]
fn a_change_to_the_policy_is_an_input() {
    let (was, now, same) = (
        "[impact]\nceiling = 0.5\n",
        "[impact]\nceiling = 0.4\n",
        "[impact]\nceiling = 0.50\n",
    );
    let half = table(&[("ceiling", Value::Written("0.5".to_owned()))]);
    let less = table(&[("ceiling", Value::Written("0.4".to_owned()))]);
    let written = table(&[("ceiling", Value::Written("0.50".to_owned()))]);
    let base = with(&SHOP, "ordy.toml", was);
    let read = projects(&[(was, &half), (now, &less), (same, &written)]);

    let moved = asked(&base, &with(&SHOP, "ordy.toml", now), read.clone()).unwrap();
    let kept = asked(&base, &with(&SHOP, "ordy.toml", same), read).unwrap();

    let input = Ground::Input {
        paths: vec![("ordy.toml".to_owned(), Input::Policy)],
    };
    assert_eq!(moved.grounds.first(), Some(&input));
    assert!(
        !kept
            .grounds
            .iter()
            .any(|ground| matches!(ground, Ground::Input { .. }))
    );
}

/// The policy's keys are closed and each entry gives its `why`: a key that this version does not know, an entry with no `why`, a share past one and a `change` that is no path are each refused, the configuration's refusal.
///
/// Scenario: four policies: one with the key `celing`; one whose `inert` entry holds no `why`; one whose ceiling is `1.5`; one whose `everything` entry's `change` is `kind:test`.
///
/// Expected behavior:
/// - the first is refused `unknown_key` at `impact.celing`, the nearest known key `impact.ceiling`;
/// - each other is refused as an invalid configuration of `ordy.toml`, saying which key and why.
#[test]
fn the_policy_s_keys_are_closed_and_each_entry_says_why() {
    let tree = with(&SHOP, "ordy.toml", OWN);
    let refused = |policy: Tool| asked(&tree, &tree, projects(&[(OWN, &policy)])).unwrap_err();
    let invalid = |why: &str| {
        Unimpacted::Configuration(Unjudged::InvalidConfiguration {
            file: "ordy.toml".to_owned(),
            line: None,
            why: Because::words(why),
        })
    };

    let keyed = refused(table(&[("celing", Value::Written("0.5".to_owned()))]));
    let unsaid = refused(table(&[(
        "inert",
        entries(&[&[("change", text("//docs"))]]),
    )]));
    let past = refused(table(&[("ceiling", Value::Written("1.5".to_owned()))]));
    let kind = refused(table(&[(
        "everything",
        entries(&[&[("change", text("kind:test")), ("why", text("All."))]]),
    )]));

    let unknown = Unimpacted::Configuration(Unjudged::UnknownKey {
        file: "ordy.toml".to_owned(),
        key: "impact.celing".to_owned(),
        nearest: "impact.ceiling".to_owned(),
        line: 1,
    });
    assert_eq!(keyed, unknown);
    assert_eq!(
        unsaid,
        invalid("`impact.inert[1]` holds no `why`, which every entry gives")
    );
    assert_eq!(
        past,
        invalid("`impact.ceiling` is no share from 0 to one half, 0.5")
    );
    let quoting = Why::words("`impact.everything[1].change` holds `")
        .quoting("kind:test")
        .then("`, which is no path, folder or glob");
    assert_eq!(
        kind,
        Unimpacted::Configuration(Unjudged::InvalidConfiguration {
            file: "ordy.toml".to_owned(),
            line: None,
            why: Because::of(quoting),
        })
    );
}

/// The policy names the recording's file where no option does, and may shorten how long a recording stays fresh.
///
/// Scenario: the shop beside `shop/rates.yaml`, which the change edits, and `ordy.toml`; a recording of a whole run at `c0`, whose test `tests/test_alone.py` opened the data file, of a base `c1` made 30 hours after `c0`; asked with no `--recording`, under a policy that names the file `run.jsonl` alone, then under one whose `fresh_for` is also `24h`.
///
/// Expected behavior:
/// - the first is narrowed, owing `tests/test_alone.py` by the recording, which it names;
/// - the second is everything, its recording stale at 30 hours, past the 24 that the policy states.
#[test]
fn the_policy_names_the_recording_and_how_long_it_stays_fresh() {
    let base = with(
        &with(&SHOP, "ordy.toml", OWN),
        "shop/rates.yaml",
        "rate: 1\n",
    );
    let head = with(&base, "shop/rates.yaml", "rate: 2\n");
    let history = MemoryRevisions::new()
        .with("c0", commit("c0", &base))
        .with_parents("c1", commit("c1", &base), &["c0"])
        .named("HEAD", "c1")
        .named("origin/main", "c1")
        .with_default("origin/main")
        .with_time("c0", 1_000)
        .with_time("c1", 1_000 + 30 * HOUR);
    let opened = recording(
        "c0",
        Ran::Whole,
        Actor::Test("tests/test_alone.py".to_owned()),
    );
    let answer = |policy: &Tool| {
        engine(&head, history.clone(), projects(&[(OWN, policy)]))
            .recorded_by(Given(Ok(opened.clone())))
            .impact(&Asked::at(FOLDER), &Asking::of(None, None))
            .unwrap()
    };
    let named = table(&[("recording", text("run.jsonl"))]);
    let shorter = table(&[("recording", text("run.jsonl")), ("fresh_for", text("24h"))]);

    let narrowed = answer(&named);
    let stale = answer(&shorter);

    assert_eq!(narrowed.grounds, []);
    assert_eq!(
        narrowed.recording.as_ref().map(|read| read.name.as_str()),
        Some("r7")
    );
    assert_eq!(
        owed(&narrowed),
        these(&[("tests/test_alone.py", "recorded 1 shop/rates.yaml")])
    );
    let hours = Unrecorded::Stale {
        base: "c1".to_owned(),
        hours: 30,
        bound: 24,
    };
    assert_eq!(stale.grounds.last(), Some(&Ground::Unrecorded(hours)));
}
