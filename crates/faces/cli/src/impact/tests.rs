// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `impact`: its folder, its revisions and the test that it asks about reaching the engine whole, each option given once, and the next actions offered and not (1.1, 1.3, 3.5 and 4.3 of `docs/spec/impact.md`).

use std::sync::Arc;

use ::run::impacted::{
    BaseAsked, Cause, Deprecated, End, Ground, Impacted, Owed, Owing, RecordingRead, Unimpacted,
    Unrecorded, Unresolved,
};
use ::run::{InMemory, Sure};
use formats::Outcome;
use serde_json::{Value, json};

use crate::impact::command;
use crate::{Answered, Tree, answer};

/// Returns the change at the commit `commit`, of a suite of two, whose test `tests/test_a.py` is changed and whose `tests/test_b c.py` reaches `cause` by a chain, `standing` the file that a next action may ask about.
fn reaching(commit: &str, cause: &str, standing: Option<&str>) -> Impacted {
    let pulls = |start: &str| Cause {
        start: start.to_owned(),
        tests: 1,
    };
    Impacted {
        commit: commit.to_owned(),
        working: true,
        base: BaseAsked {
            asked: "main".to_owned(),
            default: false,
            commits: vec!["c1".to_owned()],
            shallow: false,
        },
        changed: vec!["shop/rates.py".to_owned(), "tests/test_a.py".to_owned()],
        digests: None,
        recording: None,
        grounds: vec![Ground::Unrecorded(Unrecorded::NotGiven)],
        suite: vec!["tests/test_a.py".to_owned(), "tests/test_b c.py".to_owned()],
        tests: vec![
            Owed {
                path: "tests/test_a.py".to_owned(),
                why: Owing::Changed,
                chain: None,
            },
            Owed {
                path: "tests/test_b c.py".to_owned(),
                why: Owing::Reached {
                    sure: Sure::Certain,
                    end: End::Touched(cause.to_owned()),
                    hops: 1,
                },
                chain: None,
            },
        ],
        causes: vec![pulls(cause), pulls("tests/test_a.py")],
        standing: standing.map(str::to_owned),
        untested: Vec::new(),
        asked: None,
    }
}

/// Returns the answer of the leaf over `engine` to `line`, its words one space apart.
fn told(engine: &InMemory, line: &str) -> Answered {
    let tree = Tree::new(vec![command(Arc::new(engine.clone()))]);
    let words: Vec<String> = line.split(' ').map(str::to_owned).collect();
    answer(&tree, &words, None, "1.2.3")
}

/// Returns the command of each next action of `answered` before the two that follow every answer.
fn offered(answered: &Answered) -> Vec<&str> {
    let next = answered.output().next_actions();
    let commands: Vec<&str> = next.iter().map(|next| next.command.as_str()).collect();
    let (first, last) = commands.split_at(commands.len() - 2);
    assert_eq!(last, ["ordy describe impact", "ordy describe"]);
    first.to_vec()
}

/// The folder, `--base`, `--at` and `--test` reach the engine whole, in either spelling, and each option is given once, with its value.
///
/// Scenario: over a stand-in that answers the current folder's change against `main`, at `v2` against `main` asked about `tests/test_a.py`, and `pkg`'s with none named, the leaf is asked each; then with `--test` given twice and with no value, with `--base` given twice, and with `--exit-zero`, which it does not take.
///
/// Expected behavior:
/// - the first three are results of the commit that each names, and exit `0`, the second with `at`, `base` and `test` among its arguments;
/// - the next three are refused `invalid_option_use`, `twice` or `no_value`, and the last `unknown_option`; each exits `2`.
#[test]
fn the_folder_and_each_option_reach_the_engine_whole() {
    let test = Some("tests/test_a.py");
    let engine = InMemory::new()
        .with_impact(
            ".",
            (None, Some("main"), None),
            Ok(reaching("c2", "a.py", None)),
        )
        .with_impact(
            ".",
            (Some("v2"), Some("main"), test),
            Ok(reaching("v2", "a.py", None)),
        )
        .with_impact("pkg", (None, None, None), Ok(reaching("p1", "a.py", None)));
    let answered = |line: &str| -> (Value, u8) {
        let answered = told(&engine, line);
        let told = match answered.output().outcome() {
            Outcome::Result { result, .. } => result["commit"].clone(),
            Outcome::Refusal { refusal, .. } => json!([refusal.reason(), refusal.details()]),
        };
        (told, answered.exit())
    };

    let results = [
        "impact --base main",
        "impact --at v2 --base=main --test=tests/test_a.py",
        "impact pkg",
    ]
    .map(answered);
    let refusals = [
        "impact --test a.py --test a.py",
        "impact --test",
        "impact --base a --base b",
        "impact --exit-zero",
    ]
    .map(answered);

    assert_eq!(
        results,
        [(json!("c2"), 0), (json!("v2"), 0), (json!("p1"), 0)]
    );
    let misused = |option: &str, why: &str| {
        (
            json!(["invalid_option_use", {"option": option, "why": why}]),
            2,
        )
    };
    assert_eq!(
        refusals,
        [
            misused("--test", "twice"),
            misused("--test", "no_value"),
            misused("--base", "twice"),
            (json!(["unknown_option", {"option": "--exit-zero"}]), 2),
        ]
    );
    let whole = told(&engine, "impact --at v2 --base=main --test=tests/test_a.py");
    let Outcome::Result { args, .. } = whole.output().outcome() else {
        panic!("{}", whole.text());
    };
    assert_eq!(
        Value::Object(args.clone()),
        json!({ "at": "v2", "base": "main", "test": "tests/test_a.py" })
    );
}

/// After a result the next actions are the chain of the first test that a chain joins and the tests that can load the file that pulls the most, each only where a line can ask it with no word of the caller's.
///
/// Scenario: a stand-in answers one change as the current folder's with no option, against `main`, at `v2`, asked about a test, and as `pkg`'s; its first test is changed, and its second, whose path holds a space, reaches `shop/rates.py`. Another answers a change whose cause the head no longer holds.
///
/// Expected behavior:
/// - with no option both are offered, the test's path in quotes of a selector and of a shell;
/// - against `main`, and asked about a test, the second alone is offered;
/// - at `v2` and of `pkg`, neither is;
/// - of a cause that the head does not hold, the first alone is.
#[test]
fn a_next_action_is_offered_only_where_a_line_can_ask_it() {
    let rates = || Ok(reaching("c2", "shop/rates.py", Some("shop/rates.py")));
    let engine = InMemory::new()
        .with_impact(".", (None, None, None), rates())
        .with_impact(".", (None, Some("main"), None), rates())
        .with_impact(".", (Some("v2"), None, None), rates())
        .with_impact(".", (None, None, Some("tests/test_a.py")), rates())
        .with_impact("pkg", (None, None, None), rates());
    let gone = InMemory::new().with_impact(
        ".",
        (None, None, None),
        Ok(reaching("c2", "shop/gone.py", None)),
    );

    let chain = "ordy impact --test '\"//tests/test_b c.py\"'";
    let pulls = "ordy dependents //shop/rates.py --only kind:test";
    assert_eq!(offered(&told(&engine, "impact")), [chain, pulls]);
    assert_eq!(offered(&told(&engine, "impact --base main")), [pulls]);
    assert_eq!(
        offered(&told(&engine, "impact --test tests/test_a.py")),
        [pulls]
    );
    let none: [&str; 0] = [];
    assert_eq!(offered(&told(&engine, "impact --at v2")), none);
    assert_eq!(offered(&told(&engine, "impact pkg")), none);
    assert_eq!(offered(&told(&gone, "impact")), [chain]);
}

/// A refusal offers the change against each branch that the history holds, or each test nearest to the path at which none stands, where the line names no folder and no revision.
///
/// Scenario: a stand-in refuses the current folder's change and `pkg`'s for no default branch, with `origin/main` and `origin/dev` held; and `tests/test_z.py` as no test, against the default branch and against `main`, with two tests near.
///
/// Expected behavior:
/// - the first offers `impact` against each branch, in their order, and `pkg`'s none;
/// - the test not there offers each of the two near, and against `main` none.
#[test]
fn a_refusal_offers_the_change_against_a_branch_or_of_a_test_near() {
    let no_base = || {
        let refusal = Unresolved::NoDefaultBase {
            folder: ".".to_owned(),
            remote: "origin".to_owned(),
            branches: vec!["origin/main".to_owned(), "origin/dev".to_owned()],
        };
        Err(Unimpacted::from(refusal))
    };
    let no_test = || {
        Err(Unimpacted::NoTest {
            selector: "//tests/test_z.py".to_owned(),
            nearest: vec!["tests/test_a.py".to_owned(), "tests/test_b.py".to_owned()],
        })
    };
    let test = Some("tests/test_z.py");
    let engine = InMemory::new()
        .with_impact(".", (None, None, None), no_base())
        .with_impact("pkg", (None, None, None), no_base())
        .with_impact(".", (None, None, test), no_test())
        .with_impact(".", (None, Some("main"), test), no_test());

    let none: [&str; 0] = [];
    assert_eq!(
        offered(&told(&engine, "impact")),
        [
            "ordy impact --base origin/main",
            "ordy impact --base origin/dev"
        ]
    );
    assert_eq!(offered(&told(&engine, "impact pkg")), none);
    assert_eq!(
        offered(&told(&engine, "impact --test tests/test_z.py")),
        [
            "ordy impact --test //tests/test_a.py",
            "ordy impact --test //tests/test_b.py"
        ]
    );
    assert_eq!(
        offered(&told(&engine, "impact --base main --test tests/test_z.py")),
        none
    );
}

/// A test that the policy's suite leaves out is refused `outside_suite`, with the suite, and offers each test of the suite nearest to it, where the line names no revision.
///
/// Scenario: a stand-in refuses `tests/slow/test_b.py` as outside the suite `//tests/unit`, with the two tests of the suite `tests/unit/test_a.py` and `tests/unit/test_b.py` nearest, against the default branch and against `main`.
///
/// Expected behavior:
/// - it is refused `outside_suite`, exiting `6`, with the option `--test`, the test `//tests/slow/test_b.py` and the suite `//tests/unit`;
/// - its next actions ask about each of the two, each described as a test of the suite near the one that it leaves out, then describe the leaf and list the tree;
/// - against `main` it offers none.
#[test]
fn a_test_outside_the_suite_is_refused_with_the_suite_and_offers_the_tests_of_it_near() {
    let outside = || {
        Err(Unimpacted::OutsideSuite {
            selector: "//tests/slow/test_b.py".to_owned(),
            suite: "//tests/unit".to_owned(),
            nearest: vec![
                "tests/unit/test_b.py".to_owned(),
                "tests/unit/test_a.py".to_owned(),
            ],
        })
    };
    let test = Some("tests/slow/test_b.py");
    let engine = InMemory::new()
        .with_impact(".", (None, None, test), outside())
        .with_impact(".", (None, Some("main"), test), outside());

    let refused = told(&engine, "impact --test tests/slow/test_b.py");
    let against = told(&engine, "impact --base main --test tests/slow/test_b.py");

    let Outcome::Refusal { refusal, .. } = refused.output().outcome() else {
        panic!("{:?}", refused.output().outcome());
    };
    let details =
        json!({"option": "--test", "selector": "//tests/slow/test_b.py", "suite": "//tests/unit"});
    assert_eq!(
        (refusal.reason(), Some(refusal.details()), refused.exit()),
        ("outside_suite", details.as_object(), 6)
    );
    assert_eq!(
        offered(&refused),
        [
            "ordy impact --test //tests/unit/test_b.py",
            "ordy impact --test //tests/unit/test_a.py"
        ]
    );
    let next = refused.output().next_actions();
    assert_eq!(
        next.first().map(|next| next.description.as_str()),
        Some(
            "Ask about this test of the suite, among those nearest to the test that it leaves out."
        )
    );
    let none: [&str; 0] = [];
    assert_eq!(offered(&against), none);
}

/// An action that asks `impact` again is not offered where the line gives `--recording`, after a result or a refusal, since one without the recording would ask another question and one with it would carry the caller's word; the tests that can load the file that pulls the most are offered still.
///
/// Scenario: a stand-in answers the current folder's change, whose second test reaches `shop/rates.py`, the file that pulls the most; refuses `tests/test_z.py` as no test, with `tests/test_a.py` near; and refuses `tests/slow/test_b.py` as outside the suite, with `tests/unit/test_a.py` near. Another refuses the current folder's change for no default branch, with `origin/main` held. Each is asked with `--recording run.jsonl`, and the last without it too.
///
/// Expected behavior:
/// - the result offers `ordy dependents //shop/rates.py --only kind:test` alone, and not the chain of its first test;
/// - neither refusal of `--test` nor `no_default_base` offers anything before the leaf's description and the list of the tree;
/// - without the recording, `no_default_base` offers `ordy impact --base origin/main`.
#[test]
fn an_action_that_asks_impact_again_is_not_offered_where_the_line_gives_a_recording() {
    let no_test = Unimpacted::NoTest {
        selector: "//tests/test_z.py".to_owned(),
        nearest: vec!["tests/test_a.py".to_owned()],
    };
    let outside = Unimpacted::OutsideSuite {
        selector: "//tests/slow/test_b.py".to_owned(),
        suite: "//tests/unit".to_owned(),
        nearest: vec!["tests/unit/test_a.py".to_owned()],
    };
    let engine = InMemory::new()
        .with_impact(
            ".",
            (None, None, None),
            Ok(reaching("c2", "shop/rates.py", Some("shop/rates.py"))),
        )
        .with_impact(".", (None, None, Some("tests/test_z.py")), Err(no_test))
        .with_impact(
            ".",
            (None, None, Some("tests/slow/test_b.py")),
            Err(outside),
        );
    let no_base = Unresolved::NoDefaultBase {
        folder: ".".to_owned(),
        remote: "origin".to_owned(),
        branches: vec!["origin/main".to_owned()],
    };
    let unbased = InMemory::new().with_impact(".", (None, None, None), Err(no_base.into()));

    let recorded = |engine: &InMemory, line: &str| -> Vec<String> {
        let answered = told(engine, &format!("{line} --recording run.jsonl"));
        offered(&answered).into_iter().map(str::to_owned).collect()
    };

    assert_eq!(
        recorded(&engine, "impact"),
        ["ordy dependents //shop/rates.py --only kind:test"]
    );
    let none: [&str; 0] = [];
    for line in [
        "impact --test tests/test_z.py",
        "impact --test tests/slow/test_b.py",
    ] {
        assert_eq!(recorded(&engine, line), none, "{line}");
    }
    assert_eq!(recorded(&unbased, "impact"), none);
    assert_eq!(
        offered(&told(&unbased, "impact")),
        ["ordy impact --base origin/main"]
    );
}

/// A recording of a deprecated version is said in one note for standard error, which names the version and the release that removes it, and nowhere in the line; a recording of the format's own version, or none, gives no note.
///
/// Scenario: a stand-in answers the current folder's change, given `--recording run.jsonl`, with the recording `r7` of `c1` read, whose file states version 0, deprecated, which 0.2.0 removes; another answers it with the same recording of no deprecated version; a third gives no recording, asked with no `--recording`.
///
/// Expected behavior:
/// - the first answer holds one note, which says that `r7` is of version 0, `recording.v0`, which is deprecated and which 0.2.0 removes, and to write it at version 1;
/// - its line is the second's, byte for byte, and holds neither `deprecated` nor `0.2.0`;
/// - the second answer and the third hold no note.
#[test]
fn a_recording_of_a_deprecated_version_is_said_in_one_note_and_not_in_the_line() {
    let read = |deprecated: Option<Deprecated>| Impacted {
        recording: Some(RecordingRead {
            name: "r7".to_owned(),
            commit: "c1".to_owned(),
            unmodelled: None,
            deprecated,
        }),
        ..reaching("c2", "shop/rates.py", None)
    };
    let deprecated = Deprecated {
        version: 0,
        removed_in: "0.2.0".to_owned(),
    };
    let given = (None, None, None);
    let old = InMemory::new().with_impact(".", given, Ok(read(Some(deprecated))));
    let own = InMemory::new().with_impact(".", given, Ok(read(None)));
    let none = InMemory::new().with_impact(".", given, Ok(reaching("c2", "shop/rates.py", None)));

    let (of_old, of_own) = (
        told(&old, "impact --recording run.jsonl"),
        told(&own, "impact --recording run.jsonl"),
    );
    let of_none = told(&none, "impact");

    assert_eq!(
        of_old.notes(),
        [
            "note: the recording `r7` is of version 0 of its format, `recording.v0`, which is deprecated and which 0.2.0 removes. Write it at version 1, whose fields are the same."
        ]
    );
    let line = of_old.output().line();
    assert_eq!(line, of_own.output().line());
    assert!(
        !line.contains("deprecated") && !line.contains("0.2.0"),
        "{line}"
    );
    let empty: [String; 0] = [];
    assert_eq!((of_own.notes(), of_none.notes()), (&empty[..], &empty[..]));
}

/// After `no_default_base`, the change asked against a branch asks about the same test as the line, written as the program found it, and is offered on the same terms as any action that asks `impact` again.
///
/// Scenario: a stand-in refuses the current folder's change for no default branch, with `origin/main` held, asked about `./tests/test_app.py`; and refuses it so asked about `tests/test_app.py` at `v2`.
///
/// Expected behavior:
/// - the first offers `ordy impact --base origin/main --test //tests/test_app.py`, the test's canonical form and not the caller's words;
/// - at `v2` none is offered.
#[test]
fn a_change_asked_against_a_branch_asks_about_the_same_test() {
    let no_base = || {
        Err(Unimpacted::from(Unresolved::NoDefaultBase {
            folder: ".".to_owned(),
            remote: "origin".to_owned(),
            branches: vec!["origin/main".to_owned()],
        }))
    };
    let engine = InMemory::new()
        .with_impact(".", (None, None, Some("./tests/test_app.py")), no_base())
        .with_impact(
            ".",
            (Some("v2"), None, Some("tests/test_app.py")),
            no_base(),
        );

    let asked = told(&engine, "impact --test ./tests/test_app.py");
    let at = told(&engine, "impact --at v2 --test tests/test_app.py");

    assert_eq!(
        offered(&asked),
        ["ordy impact --base origin/main --test //tests/test_app.py"]
    );
    let none: [&str; 0] = [];
    assert_eq!(offered(&at), none);
}
