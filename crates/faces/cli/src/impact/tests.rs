// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `impact`: its folder, its revisions and the test that it asks about reaching the engine whole, each option given once, and the next actions offered and not (1.1, 1.3, 3.5 and 4.3 of `docs/spec/impact.md`).

use std::sync::Arc;

use ::run::impacted::{
    BaseAsked, Cause, Deprecated, Deprecation, End, Ground, Impacted, Impacting, Owed, Owing,
    Unimpacted, Unrecorded, Unresolved,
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
        untouched: false,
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
        widened: None,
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

/// After a result the next actions are the chain of a test that a chain joins and the tests that can load the file that pulls the most, each only where a line can ask it with no word of the caller's.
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

/// The chain that a next action asks for is that of the nearest test that the change surely reaches by one, and where it surely reaches none so, of the first listed that a chain joins.
///
/// Scenario: a change touches `test_a.py`; reaches `test_b.py` by a load alone, `test_c.py` surely by two hops, and `test_d.py` surely by one; then the same change with no more than the first two.
///
/// Expected behavior:
/// - the first offers the chain of `test_d.py`, and the second that of `test_b.py`.
#[test]
fn the_chain_offered_is_of_the_nearest_test_surely_reached() {
    let by = |path: &str, sure: Sure, end: End, hops: usize| Owed {
        path: path.to_owned(),
        why: Owing::Reached { sure, end, hops },
        chain: None,
    };
    let rates = || End::Touched("shop/rates.py".to_owned());
    let mut whole = reaching("c2", "shop/rates.py", None);
    whole.tests.truncate(1);
    let any = End::LoadsAny("shop/any.py".to_owned());
    whole.tests.push(by("test_b.py", Sure::Possible, any, 1));
    let few = whole.clone();
    whole.tests.push(by("test_c.py", Sure::Certain, rates(), 2));
    whole.tests.push(by("test_d.py", Sure::Certain, rates(), 1));
    let offers = |impacted: Impacted| {
        let engine = InMemory::new().with_impact(".", (None, None, None), Ok(impacted));
        offered(&told(&engine, "impact")).join(" ")
    };

    assert_eq!(offers(whole), "ordy impact --test //test_d.py");
    assert_eq!(offers(few), "ordy impact --test //test_b.py");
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

/// A recording of a deprecated version is said in one note for standard error, whatever the outcome, which names the version and the release that removes it, and nowhere in the line; a run that read none of a deprecated version gives no note.
///
/// Scenario: a stand-in answers the current folder's change, given `--recording run.jsonl`, with the recording `r7` read, whose file states version 0, deprecated, which 0.2.0 removes; another gives the same answer and no deprecation; a third refuses `--test tests/test_z.py` as no test, beside the same deprecation; a fourth refuses it so beside none; and a fifth answers beside the deprecation of a recording whose name holds a line feed and a terminal's escape sequence.
///
/// Expected behavior:
/// - the first answer holds one note, which says that `"r7"` is of version 0, `recording.v0`, which is deprecated and which 0.2.0 removes, and to write it at version 1;
/// - its line is the second's, byte for byte, and holds neither `deprecated` nor `0.2.0`;
/// - the first refusal holds the same note, and its line is the second refusal's, byte for byte;
/// - the second answer and the second refusal hold no note;
/// - the fifth note is one line, the name quoted as the line writes a text, with no line feed or escape character raw.
#[test]
fn a_recording_of_a_deprecated_version_is_said_in_one_note_whatever_the_outcome() {
    let deprecation = |name: &str| Deprecation {
        recording: name.to_owned(),
        version: Deprecated {
            version: 0,
            removed_in: "0.2.0".to_owned(),
        },
    };
    let no_test = Unimpacted::NoTest {
        selector: "//tests/test_z.py".to_owned(),
        nearest: vec!["tests/test_a.py".to_owned()],
    };
    let ran = |outcome: Result<Impacted, Unimpacted>, name: Option<&str>| {
        let test = outcome.is_err().then_some("tests/test_z.py");
        let impacting = Impacting {
            outcome,
            deprecation: name.map(deprecation),
        };
        let engine = InMemory::new().with_impacting(".", (None, None, test), impacting);
        let words = test.map_or(String::new(), |test| format!(" --test {test}"));
        told(&engine, &format!("impact --recording run.jsonl{words}"))
    };
    let answered = || Ok(reaching("c2", "shop/rates.py", None));

    let (old, own) = (ran(answered(), Some("r7")), ran(answered(), None));
    let (old_refused, own_refused) = (
        ran(Err(no_test.clone()), Some("r7")),
        ran(Err(no_test), None),
    );
    let crafted = ran(answered(), Some("a\nb \u{1b}[31mRED\u{1b}[0m"));

    let note = "note: the recording \"r7\" is of version 0 of its format, `recording.v0`, which is deprecated and which 0.2.0 removes. Write it at version 1, whose fields are the same.";
    assert_eq!(
        (old.notes(), old_refused.notes()),
        (&[note.to_owned()][..], &[note.to_owned()][..])
    );
    let line = old.output().line();
    assert_eq!(line, own.output().line());
    assert!(
        !line.contains("deprecated") && !line.contains("0.2.0"),
        "{line}"
    );
    assert_eq!(old_refused.output().line(), own_refused.output().line());
    let empty: [String; 0] = [];
    assert_eq!((own.notes(), own_refused.notes()), (&empty[..], &empty[..]));
    let [crafted] = crafted.notes() else {
        panic!("{:?}", crafted.notes());
    };
    assert!(
        crafted.starts_with(r#"note: the recording "a\nb \u001b[31mRED\u001b[0m" is of"#),
        "{crafted}"
    );
    assert!(!crafted.contains(['\n', '\u{1b}']), "{crafted}");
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
