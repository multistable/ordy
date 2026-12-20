// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why a change has no answer: those of a check for its folder, its head and its base, the three of the test asked about, and which comes first (1.3, 1.4 and 4.3 of `docs/spec/impact.md`).

use ports::{MemoryProjects, MemoryRevisions};

use super::policy::{OWN, projects, table, text};
use super::{SHOP, owed, these, with};
use crate::check::tests::{FOLDER, commit, engine, history};
use crate::engine::{Asked, Engine, Unanswered};
use crate::impact::{Asking, Unimpacted};
use crate::resolve::{Side, Unresolved};
use crate::spell::impact;

/// Each refusal of a change's folder and revisions is the check's, with the side of the revision.
///
/// Scenario: the change is asked of a folder that is not there; at `--at nope`; against `--base nope`; against an orphan commit; and in a history that records no default branch, with none named.
///
/// Expected behavior:
/// - they are refused as no such folder, of the head; as no such revision, of the head and of the base; as no merge base; and as no default base, offering `origin/main`.
#[test]
fn a_change_is_refused_as_a_check_is_for_its_folder_and_its_revisions() {
    let whole = history(&SHOP, &SHOP).with("c9", commit("c9", &SHOP));
    let undefaulted = MemoryRevisions::new()
        .with("c1", commit("c1", &SHOP))
        .named("HEAD", "c1")
        .named("origin/main", "c1");
    let engine = |history: &MemoryRevisions| engine(&SHOP, history.clone(), MemoryProjects::new());
    let here = || Asked::at(FOLDER);
    let ask = |asked: Asked, base: Option<&str>| {
        let refused = engine(&whole).impact(&asked, &Asking::of(base, None));
        refused.unwrap_err()
    };

    let absent = ask(Asked::at("nope"), None);
    let no_head = ask(here().at_revision("nope"), None);
    let no_base = ask(here(), Some("nope"));
    let orphan = ask(here(), Some("c9"));
    let none = engine(&undefaulted).impact(&here(), &Asking::of(None, None));

    let revision = |side| {
        let unanswered = Unanswered::NoSuchRevision {
            folder: FOLDER.to_owned(),
            revision: "nope".to_owned(),
        };
        Unimpacted::from(Unresolved::of(unanswered, side))
    };
    let folder = Unanswered::NoSuchFolder {
        folder: "nope".to_owned(),
    };
    assert_eq!(absent, Unresolved::of(folder, Side::Head).into());
    assert_eq!(no_head, revision(Side::Head));
    assert_eq!(no_base, revision(Side::Base));
    assert_eq!(
        orphan,
        Unimpacted::from(Unresolved::NoMergeBase {
            folder: FOLDER.to_owned(),
            revision: "c9".to_owned(),
        })
    );
    assert_eq!(
        none.unwrap_err(),
        Unimpacted::from(Unresolved::NoDefaultBase {
            folder: FOLDER.to_owned(),
            remote: "origin".to_owned(),
            branches: vec!["origin/main".to_owned()],
        })
    );
}

/// A test asked about that writes no one path, and one at which no test of the head stands, are refused, the second with the nearest tests of the head.
///
/// Scenario: the change that removes `tests/test_alone.py` is asked about `tag:core`, a prefix that no selector of this version has; `kind:test`, a selector that is no path; `tests`, a folder; `tests/test_order.py`, at which nothing stands; `shop/orders.py`, a file that is no test; and `tests/test_alone.py`, which the head no longer holds. Each is spelled.
///
/// Expected behavior:
/// - the first two are refused `invalid_selector`, with the option `--test`;
/// - the other four `names_nothing`, with the option `--test`, and the selector's canonical form both as its `selector` and as its `name`, the one test of the head offered.
#[test]
fn a_test_that_is_no_path_or_no_test_is_refused() {
    let removed = super::without(&SHOP, "tests/test_alone.py");
    let engine = engine(&removed, history(&SHOP, &removed), MemoryProjects::new());
    let ask = |test: &str| {
        let refused = impact(
            &engine,
            &Asked::at(FOLDER),
            &Asking::of(None, Some(test)),
            "0.0.1",
        );
        let refused = *refused.0.unwrap_err();
        let details = refused.refusal.details();
        let detail = |key: &str| {
            details
                .get(key)
                .and_then(|value| value.as_str())
                .map(str::to_owned)
        };
        (
            refused.refusal.reason().to_owned(),
            detail("option"),
            detail("selector").filter(|selector| detail("name").as_ref() == Some(selector)),
            refused.nearest,
        )
    };

    for text in ["tag:core", "kind:test"] {
        let (reason, option, _, nearest) = ask(text);
        assert_eq!(
            (reason.as_str(), option.as_deref(), nearest.len()),
            ("invalid_selector", Some("--test"), 0),
            "{text}"
        );
    }
    for path in [
        "tests",
        "tests/test_order.py",
        "shop/orders.py",
        "tests/test_alone.py",
    ] {
        let (reason, option, selector, nearest) = ask(path);
        assert_eq!(
            (reason.as_str(), option.as_deref(), selector),
            ("names_nothing", Some("--test"), Some(format!("//{path}")))
        );
        assert_eq!(nearest, ["tests/test_orders.py"]);
    }
}

/// A test that writes no path is refused before the folder is opened, and a path at which no test stands, or a test that the suite leaves out, after every refusal of the folder and the revisions.
///
/// Scenario: a folder that is not there is asked about `tag:core` and about `tests/test_nope.py`; and the folder there, against the base `nope`, about `tests/test_nope.py`. Then, where the policy's suite is `tests/test_orders.py` alone, a folder that is not there, and the folder there against the base `nope`, are asked about `tests/test_alone.py`, which the suite leaves out.
///
/// Expected behavior:
/// - the first is refused as no path, the second as no such folder, and the third as no such revision;
/// - with a base that stands, the third is refused as no test;
/// - the test outside the suite is refused as no such folder, then as no such revision, and with a base that stands as outside the suite.
#[test]
fn a_test_s_words_are_refused_first_and_a_test_not_there_last() {
    let policy = table(&[("suite", text("//tests/test_orders.py"))]);
    let base = with(&SHOP, "ordy.toml", OWN);
    let suited = with(&base, "shop/rates.py", "RATE = 2\n");
    let suited = engine(
        &suited,
        history(&base, &suited),
        projects(&[(OWN, &policy)]),
    );
    let outside = |folder: &str, base: Option<&str>| {
        let asking = Asking::of(base, Some("tests/test_alone.py"));
        suited.impact(&Asked::at(folder), &asking).unwrap_err()
    };
    let head = with(&SHOP, "shop/rates.py", "RATE = 2\n");
    let engine = engine(&head, history(&SHOP, &head), MemoryProjects::new());
    let ask = |folder: &str, base: Option<&str>, test: &str| {
        let refused = engine.impact(&Asked::at(folder), &Asking::of(base, Some(test)));
        refused.unwrap_err()
    };
    let nope = "tests/test_nope.py";

    let worded = ask("nope", None, "tag:core");
    let absent = ask("nope", None, nope);
    let unbased = ask(FOLDER, Some("nope"), nope);
    let untested = ask(FOLDER, None, nope);
    let outside = [
        outside("nope", None),
        outside(FOLDER, Some("nope")),
        outside(FOLDER, None),
    ];

    assert!(matches!(worded, Unimpacted::NoPath { .. }), "{worded:?}");
    for (refused, missing) in [(absent, "NoSuchFolder"), (unbased, "NoSuchRevision")] {
        let Unimpacted::Unresolved(Unresolved::Unanswered { unanswered, .. }) = &refused else {
            panic!("{refused:?}");
        };
        assert!(
            format!("{unanswered:?}").starts_with(missing),
            "{refused:?}"
        );
    }
    assert!(
        matches!(untested, Unimpacted::NoTest { .. }),
        "{untested:?}"
    );
    let [absent, unbased, left_out] = outside;
    for (refused, missing) in [(absent, "NoSuchFolder"), (unbased, "NoSuchRevision")] {
        let Unimpacted::Unresolved(Unresolved::Unanswered { unanswered, .. }) = &refused else {
            panic!("{refused:?}");
        };
        assert!(
            format!("{unanswered:?}").starts_with(missing),
            "{refused:?}"
        );
    }
    assert!(
        matches!(left_out, Unimpacted::OutsideSuite { .. }),
        "{left_out:?}"
    );
}

/// A test of the head that the policy's suite leaves out is refused with the suite and the nearest tests of the suite, and a path at which no test stands is offered those tests alone; where the change moves the policy, every test is chosen among and the same test is answered.
///
/// Scenario: the shop and `ordy.toml`, whose suite is `tests/test_orders.py` alone; the change edits `shop/rates.py`. It is asked about `tests/test_alone.py`, a test outside the suite; `tests/test_orders.py`; and `tests/test_order.py`, at which nothing stands. Then a head that adds that policy, where the base holds none, and edits `tests/test_alone.py`, is asked about `tests/test_alone.py`.
///
/// Expected behavior:
/// - the first is refused as outside the suite, spelled `outside_suite` with the option `--test`, the test `//tests/test_alone.py` and the suite `//tests/test_orders.py`, `tests/test_orders.py` offered;
/// - the second is answered, the test owed by its chain;
/// - the third is refused as no test, `tests/test_orders.py` alone offered;
/// - where the policy moves, `tests/test_alone.py` is answered, owed as changed.
#[test]
fn a_test_that_the_suite_leaves_out_is_refused_with_the_suite_and_the_tests_of_it_nearest() {
    let policy = table(&[("suite", text("//tests/test_orders.py"))]);
    let base = with(&SHOP, "ordy.toml", OWN);
    let head = with(&base, "shop/rates.py", "RATE = 2\n");
    let moved_head = with(
        &base,
        "tests/test_alone.py",
        "def test_one():\n    assert 2\n",
    );
    let moved = engine(
        &moved_head,
        history(&SHOP, &moved_head),
        projects(&[(OWN, &policy)]),
    );
    let suited = engine(&head, history(&base, &head), projects(&[(OWN, &policy)]));
    let ask = |test: &str| suited.impact(&Asked::at(FOLDER), &Asking::of(None, Some(test)));

    let outside = ask("tests/test_alone.py");
    let spelled = impact(
        &suited,
        &Asked::at(FOLDER),
        &Asking::of(None, Some("tests/test_alone.py")),
        "0.0.1",
    );
    let inside = ask("tests/test_orders.py");
    let absent = ask("tests/test_order.py");
    let chosen = moved.impact(
        &Asked::at(FOLDER),
        &Asking::of(None, Some("tests/test_alone.py")),
    );

    let nearest = vec!["tests/test_orders.py".to_owned()];
    assert_eq!(
        outside.unwrap_err(),
        Unimpacted::OutsideSuite {
            selector: "//tests/test_alone.py".to_owned(),
            suite: "//tests/test_orders.py".to_owned(),
            nearest: nearest.clone(),
        }
    );
    let spelled = *spelled.0.unwrap_err();
    let details = spelled.refusal.details();
    let detail = |key: &str| details.get(key).and_then(|value| value.as_str());
    assert_eq!(
        (
            spelled.refusal.reason(),
            details.len(),
            [detail("option"), detail("selector"), detail("suite")],
            &spelled.nearest,
        ),
        (
            "outside_suite",
            3,
            [
                Some("--test"),
                Some("//tests/test_alone.py"),
                Some("//tests/test_orders.py")
            ],
            &nearest,
        )
    );
    assert_eq!(
        owed(&inside.unwrap()),
        these(&[("tests/test_orders.py", "2 shop/rates.py")])
    );
    assert_eq!(
        absent.unwrap_err(),
        Unimpacted::NoTest {
            selector: "//tests/test_order.py".to_owned(),
            nearest,
        }
    );
    assert_eq!(
        owed(&chosen.unwrap()),
        these(&[("tests/test_alone.py", "changed")])
    );
}
