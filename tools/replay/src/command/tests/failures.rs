// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command end to end on made-up files that give no outcome: a file it cannot read, inputs reversed, a side that compares nothing, a command line it does not take, and an oracle that failed; each a failed comparer, exit `2`.

use super::given::{KEPT, ORACLE, broken, ran, sides};

/// A file that cannot be read, or is not of its format, is a failed comparer: one line on standard error, and exit `2`.
///
/// Scenario: the members are three runs: the records' path names no file; the explanations' file holds a line that is not JSON; the records' file holds a record of version 2.
///
/// Expected behavior:
/// - each prints nothing on standard output, and on standard error the one line beside it, which names the file and, for a file read, the line;
/// - each exits `2`.
#[test]
fn a_file_that_cannot_be_read_or_is_not_of_its_format_is_a_failed_comparer() {
    let good = broken("broken", &[["app.a", "app.client"]]);
    let mut explained = sides(&good);
    explained.push(("why.jsonl", "nope".to_owned()));
    let runs = [
        (
            ran("verdicts oracle.jsonl missing.jsonl", &sides(&good)),
            "error: the file `missing.jsonl` cannot be read: No such file or directory (os error 2)",
        ),
        (
            ran(
                "verdicts oracle.jsonl records.jsonl --explained why.jsonl",
                &explained,
            ),
            "error: `why.jsonl`, line 1: The line is not JSON: expected ident at line 1 column 2.",
        ),
        (
            ran(
                "verdicts oracle.jsonl records.jsonl",
                &sides(&good.replace("\"format_version\":1", "\"format_version\":2")),
            ),
            "error: `records.jsonl`, line 2: The record states `format_version` 2, and this reader reads version 1. Read the record with a reader of its own version.",
        ),
    ];

    for (ran, line) in runs {
        assert_eq!(
            (ran.out.len(), ran.err, ran.exit),
            (0, vec![line.to_owned()], 2),
            "{line}"
        );
    }
}

/// Inputs given the wrong way round are a failed comparer, and never a pass.
///
/// Scenario: `replay verdicts records.jsonl oracle.jsonl`: the records are given where the oracle's file goes, and the oracle's where the records go.
///
/// Expected behavior:
/// - standard error names the records' first line as no header of import-linter's verdicts;
/// - nothing is printed on standard output, and the exit is `2`.
#[test]
fn inputs_given_the_wrong_way_round_are_a_failed_comparer() {
    let ran = ran(
        "verdicts records.jsonl oracle.jsonl",
        &sides(&broken("broken", &[["app.a", "app.client"]])),
    );

    assert_eq!(
        ran.err,
        [
            "error: `records.jsonl`, line 1: The first line is not the header of `import-linter.verdicts` at version 1, so the file is not a file of import-linter's verdicts that this reader reads."
        ]
    );
    assert_eq!((ran.out.len(), ran.exit), (0, 2));
}

/// An empty side, or two sides that share no commit, compare nothing, and are a failed comparer, never a pass.
///
/// Scenario: the members are three runs: the records' file is empty; the oracle's file holds its header alone, which counts no commit and no line; the records answer `c9` alone, with an explanation of the rule at `c2`.
///
/// Expected behavior:
/// - each prints on standard error that the oracle judges no rule at a commit that both sides answer, nothing on standard output, and exits `2`.
#[test]
fn an_empty_side_or_sides_that_share_no_commit_compare_nothing_and_are_a_failed_comparer() {
    let runs = [
        ran(
            "verdicts oracle.jsonl records.jsonl",
            &[
                ("oracle.jsonl", ORACLE.to_owned()),
                ("records.jsonl", String::new()),
            ],
        ),
        ran(
            "verdicts oracle.jsonl records.jsonl",
            &[
                (
                    "oracle.jsonl",
                    r#"{"format": "import-linter.verdicts", "version": 1, "commits": 0, "lines": 0}"#
                        .to_owned(),
                ),
                ("records.jsonl", format!("{KEPT}\n")),
            ],
        ),
        ran(
            "verdicts oracle.jsonl records.jsonl --explained why.jsonl",
            &[
                ("oracle.jsonl", ORACLE.to_owned()),
                (
                    "records.jsonl",
                    format!("{}\n", KEPT.replace("\"c1\"", "\"c9\"")),
                ),
                (
                    "why.jsonl",
                    r#"{"rule": "no-client", "commit": "c2", "reason": "Not run."}"#.to_owned(),
                ),
            ],
        ),
    ];

    for ran in runs {
        assert_eq!(
            ran.err,
            [
                "error: the oracle judges no rule at a commit that both sides answer, so nothing is compared."
            ]
        );
        assert_eq!((ran.out.len(), ran.exit), (0, 2));
    }
}

/// A command line that the comparer does not take is a failed comparer, with its usage.
///
/// Scenario: the members are eleven command lines: none; `verdicts` with one file; another command with two files; `--explained` with no file; another word where `--explained` stands; `--root` with no folder; `--explained` given twice; a word with no option before it; compat's answers with no `--translation`; `--translation` beside import-linter's verdicts; and `--translation` given twice.
///
/// Expected behavior:
/// - each prints on standard error the one line that says so and gives the usage, and exits `2`.
#[test]
fn a_command_line_that_the_comparer_does_not_take_is_a_failed_comparer_with_its_usage() {
    let lines = [
        "",
        "verdicts oracle.jsonl",
        "selections a b",
        "verdicts a b --explained",
        "verdicts a b --other c",
        "verdicts a b --root",
        "verdicts a b --explained c --explained d",
        "verdicts a b c",
        "verdicts --oracle compatible a b",
        "verdicts a b --translation t",
        "verdicts --oracle compatible a b --translation t --translation u",
    ];

    for words in lines {
        let ran = ran(words, &sides(KEPT));
        assert_eq!(
            (ran.err, ran.exit),
            (vec!["error: the command line is not one that the comparer takes; usage: replay verdicts <import-linter's verdicts> <records> [--explained <explanations>] [--root <folder>]... | replay verdicts --oracle compatible <compat's answers> <records> --translation <migrations> [--explained <explanations>] [--root <folder>]... | replay decisions <the oracle's decisions> <records> [--explained <explanations>]".to_owned()], 2),
            "{words}"
        );
    }
}

/// An oracle that failed at a commit makes the comparer fail: its failure on standard error, and exit `2`.
///
/// Scenario: the oracle's file says that the oracle failed at `c3`, beside its two commits that the records answer as it does, and its header counts the three commits and their five lines.
///
/// Expected behavior:
/// - standard error holds one line, which names the oracle's failure at `c3` with what it said, and standard output nothing;
/// - the exit is `2`.
#[test]
fn an_oracle_that_failed_at_a_commit_makes_the_comparer_fail_with_its_line() {
    let failed = format!(
        "{}{}\n",
        ORACLE.replacen(
            r#""commits": 2, "lines": 4"#,
            r#""commits": 3, "lines": 5"#,
            1
        ),
        r#"{"kind": "commit", "commit": "c3", "error": "ImportError: no root"}"#
    );
    let mut files = sides(&broken("broken", &[["app.a", "app.client"]]));
    files[0] = ("oracle.jsonl", failed);

    let ran = ran("verdicts oracle.jsonl records.jsonl", &files);

    assert_eq!(
        ran.err,
        ["error: the oracle failed at c3: ImportError: no root"]
    );
    assert_eq!((ran.out.len(), ran.exit), (0, 2));
}
