// SPDX-License-Identifier: MIT OR Apache-2.0
//! The explanations of decisions as read: the three places an explanation names, and each line that the reader refuses, a failed comparer, exit `2`; and the command line of a comparison of decisions.

use super::given::{oracle, ran, records, store};
use crate::decisions::explained::{Explanation, read};
use crate::decisions::read::Change;

/// An explanation names a test at a decision, a test at every decision, or a decision as a whole.
///
/// Scenario: a file of three lines, each a JSON object: a test at `b2 c2`; a test with no decision; the decision `b3 c3` with no test; each with its reason.
///
/// Expected behavior:
/// - the three explanations read are exactly those, in the order given.
#[test]
fn an_explanation_names_a_test_at_a_decision_a_test_or_a_decision() {
    let text = concat!(
        r#"{"base": "b2", "commit": "c2", "test": "tests/test_d.py", "reason": "One."}"#,
        "\n",
        r#"{"test": "tests/test_d.py", "reason": "Two."}"#,
        "\n",
        r#"{"base": "b3", "commit": "c3", "reason": "Three."}"#,
        "\n",
    );
    let change = |base: &str, commit: &str| Change {
        base: base.to_owned(),
        commit: commit.to_owned(),
    };

    let read = read(text);

    assert_eq!(
        read,
        Ok(vec![
            Explanation {
                change: Some(change("b2", "c2")),
                test: Some("tests/test_d.py".to_owned()),
                reason: "One.".to_owned(),
            },
            Explanation {
                change: None,
                test: Some("tests/test_d.py".to_owned()),
                reason: "Two.".to_owned(),
            },
            Explanation {
                change: Some(change("b3", "c3")),
                test: None,
                reason: "Three.".to_owned(),
            },
        ])
    );
}

/// A line that the explanations' reader refuses is a failed comparer, at its line.
///
/// Scenario: the members are nine files of explanations, each beside the store on both sides: a field `stage` that no explanation has; a commit with no base; a reason alone, naming nothing; one place explained twice, for two reasons; the field `test` given twice in one line; a test `a/../b.py`; no reason; a reason that is a number; a line that is not JSON.
///
/// Expected behavior:
/// - each prints nothing on standard output, and on standard error the one line beside it in the body, which names `why.jsonl`, the line and why;
/// - each exits `2`.
#[test]
fn a_line_that_the_explanations_reader_refuses_is_a_failed_comparer() {
    let line = |number: usize, said: &str| format!("error: `why.jsonl`, line {number}: {said}");
    let test = r#"{"base": "b2", "commit": "c2", "test": "tests/test_d.py", "reason": "x"}"#;
    let again = r#"{"base": "b2", "commit": "c2", "test": "tests/test_d.py", "reason": "y"}"#;
    let runs = [
        (
            vec![
                r#"{"base": "b2", "commit": "c2", "test": "tests/test_d.py", "reason": "x", "stage": "y"}"#,
            ],
            line(
                1,
                "The line holds the field `stage`, which no explanation of a decision has: an explanation widens what passes, so a field that the reader does not know is refused.",
            ),
        ),
        (
            vec![r#"{"commit": "c2", "test": "tests/test_d.py", "reason": "x"}"#],
            line(
                1,
                "The line names a base without a commit, or a commit without a base: a decision is named by both.",
            ),
        ),
        (
            vec![r#"{"reason": "x"}"#],
            line(
                1,
                "The line names neither a decision nor a test, and so explains nothing.",
            ),
        ),
        (
            vec![test, again],
            line(2, "The line explains what a line above already explains."),
        ),
        (
            vec![r#"{"test": "tests/test_d.py", "test": "tests/test_e.py", "reason": "x"}"#],
            line(
                1,
                "The line gives the field `test` twice, and the reader takes neither value.",
            ),
        ),
        (
            vec![r#"{"test": "a/../b.py", "reason": "x"}"#],
            line(
                1,
                "`test` is `a/../b.py`, which names no file: a part of it is empty, `.` or `..`.",
            ),
        ),
        (
            vec![r#"{"test": "tests/test_d.py"}"#],
            line(1, "`reason` is not a text that is not empty."),
        ),
        (
            vec![r#"{"test": "tests/test_d.py", "reason": 1}"#],
            line(1, "`reason` is not a text that is not empty."),
        ),
        (
            vec!["nope"],
            line(
                1,
                "The line is not JSON: expected ident at line 1 column 2.",
            ),
        ),
    ];

    for (lines, refused) in runs {
        let ran = ran(
            "decisions oracle.jsonl records.jsonl --explained why.jsonl",
            &[
                ("oracle.jsonl", oracle(&store())),
                ("records.jsonl", records(&store())),
                ("why.jsonl", format!("{}\n", lines.join("\n"))),
            ],
        );
        assert_eq!(
            (ran.out.len(), ran.err, ran.exit),
            (0, vec![refused.clone()], 2),
            "{refused}"
        );
    }
}

/// A command line of a comparison of decisions that the comparer does not take is a failed comparer, and `--help` gives the usage of both comparisons.
///
/// Scenario: the members are three command lines: `--explained` given twice; `--root .` given to a comparison of decisions; `decisions` with one file; then `decisions --help`.
///
/// Expected behavior:
/// - each of the three prints nothing on standard output, on standard error that the command line is not one that the comparer takes, with the usage of both comparisons, and exits `2`;
/// - `--help` prints the usage on standard output and exits `0`.
#[test]
fn a_command_line_of_decisions_that_the_comparer_does_not_take_is_a_failed_comparer() {
    let usage = "usage: replay verdicts <import-linter's verdicts> <records> [--explained <explanations>] [--root <folder>]... | replay verdicts --oracle compatible <compat's answers> <records> --translation <migrations> [--explained <explanations>] [--root <folder>]... | replay decisions <the oracle's decisions> <records> [--explained <explanations>]";
    let files = [
        ("oracle.jsonl", oracle(&store())),
        ("records.jsonl", records(&store())),
        ("why.jsonl", String::new()),
    ];
    let lines = [
        "decisions oracle.jsonl records.jsonl --explained why.jsonl --explained why.jsonl",
        "decisions oracle.jsonl records.jsonl --root .",
        "decisions oracle.jsonl",
    ];

    for words in lines {
        let ran = ran(words, &files);
        assert_eq!(
            (ran.out.len(), ran.err, ran.exit),
            (
                0,
                vec![format!(
                    "error: the command line is not one that the comparer takes; {usage}"
                )],
                2
            ),
            "{words}"
        );
    }
    let help = ran("decisions --help", &files);
    assert_eq!((help.out, help.exit), (vec![usage.to_owned()], 0));
}
