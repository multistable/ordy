// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command end to end on what it says of itself and of a file: the usage, each line on one line, an oracle's file cut short, and an oracle's own refusal of a rule.

use super::given::{KEPT, ORACLE, broken, ran, sides};

/// `--help` and `-h` print the usage on standard output and exit `0`, wherever they stand on the command line.
///
/// Scenario: the members are four command lines: `--help`; `-h`; `verdicts --help`; and `verdicts oracle.jsonl records.jsonl -h`, whose two files compare equal.
///
/// Expected behavior:
/// - each prints the one line of the usage on standard output, nothing on standard error, and exits `0`.
#[test]
fn help_prints_the_usage_on_standard_output_and_exits_0() {
    let lines = [
        "--help",
        "-h",
        "verdicts --help",
        "verdicts oracle.jsonl records.jsonl -h",
    ];

    for words in lines {
        let ran = ran(words, &sides(&broken("broken", &[["app.a", "app.client"]])));
        assert_eq!(
            (ran.out, ran.err.len(), ran.exit),
            (
                vec!["usage: replay verdicts <import-linter's verdicts> <records> [--explained <explanations>] [--root <folder>]... | replay verdicts --oracle compatible <compat's answers> <records> --translation <migrations> [--explained <explanations>] [--root <folder>]... | replay decisions <the oracle's decisions> <records> [--explained <explanations>]".to_owned()],
                0,
                0
            ),
            "{words}"
        );
    }
}

/// What a side or a file said is printed on one line, though it holds a line feed, a line separator, a paragraph separator or a control that turns the text's direction.
///
/// Scenario: the oracle's file says that the oracle failed at `c3` with an error that holds a line feed, U+2028, U+2029 and U+202E; then, with a whole oracle, the records add a breach whose explanation's reason holds a line feed.
///
/// Expected behavior:
/// - the failure is one line on standard error, with the four characters written `\u000a`, `\u2028`, `\u2029` and `\u202e`, and the exit is `2`;
/// - the explained extra is one line on standard output, with the line feed written `\u000a`, before the outcome's line, and the exit is `0`.
#[test]
fn what_a_side_or_a_file_said_is_printed_on_one_line_whatever_ends_a_line_or_turns_it() {
    let failed = format!(
        "{}{}\n",
        ORACLE.replacen(
            r#""commits": 2, "lines": 4"#,
            r#""commits": 3, "lines": 5"#,
            1
        ),
        r#"{"kind": "commit", "commit": "c3", "error": "ImportError: no root\n  in a second\u2028a third\u2029and a fourth\u202e"}"#
    );
    let mut files = sides(&broken("broken", &[["app.a", "app.client"]]));
    files[0] = ("oracle.jsonl", failed);
    let mut explained = sides(&broken(
        "broken",
        &[["app.a", "app.client"], ["app.b", "app.client"]],
    ));
    explained.push(("why.jsonl", r#"{"rule": "no-client", "fingerprint": ["app.b", "app.client"], "reason": "One line.\nAnother."}"#.to_owned()));

    let (one, two) = (
        ran("verdicts oracle.jsonl records.jsonl", &files),
        ran(
            "verdicts oracle.jsonl records.jsonl --explained why.jsonl",
            &explained,
        ),
    );

    assert_eq!(
        (one.err, one.exit),
        (
            vec![
                r"error: the oracle failed at c3: ImportError: no root\u000a  in a second\u2028a third\u2029and a fourth\u202e"
                    .to_owned()
            ],
            2
        )
    );
    assert_eq!(
        (two.out, two.exit),
        (
            vec![
                r#"explained: c2 no-client ["app.b","app.client"]: One line.\u000aAnother."#.to_owned(),
                "explained superset: 2 commits and 2 rules compared, 1 breaches of the oracle against 2 findings of the records; 0 commits of the oracle and 0 of the records stand in one side alone.".to_owned(),
            ],
            0
        )
    );
}

/// An oracle's file cut at a commit's end gives no outcome, though the records answer every commit that it still holds.
///
/// Scenario: the oracle's file, whose header counts 2 commits and 4 lines, loses its second commit's two lines; the records answer `c1` as the oracle does.
///
/// Expected behavior:
/// - standard error holds one line, which says at the header that the file holds 1 commit and 2 lines where 2 and 4 are counted, and standard output nothing;
/// - the exit is `2`.
#[test]
fn an_oracle_s_file_cut_at_a_commit_s_end_gives_no_outcome() {
    let cut: Vec<&str> = ORACLE.lines().take(3).collect();
    let files = [
        ("oracle.jsonl", format!("{}\n", cut.join("\n"))),
        ("records.jsonl", format!("{KEPT}\n")),
    ];

    let ran = ran("verdicts oracle.jsonl records.jsonl", &files);

    assert_eq!(
        ran.err,
        [
            "error: `oracle.jsonl`, line 1: The header counts 2 commits and 4 lines after it, and the file holds 1 commits and 2 lines after it, so the file is not whole."
        ]
    );
    assert_eq!((ran.out.len(), ran.exit), (0, 2));
}

/// An oracle's own refusal of a rule, `invalid`, is a rule that it did not judge and no failure: a record that does not judge it either compares equal.
///
/// Scenario: the oracle keeps `no-client` at `c1` and says `invalid` of `gone`, with its message; the record keeps the first and answers the second `not_judged`; then the oracle's line says `error` in place of `invalid`.
///
/// Expected behavior:
/// - with `invalid`, standard output holds one line, `equal`, with 1 commit and 2 rules compared, and the exit is `0`;
/// - with `error`, standard error names the oracle's failure on `gone` at `c1`, and the exit is `2`.
#[test]
fn an_oracle_s_own_refusal_of_a_rule_is_not_judged_and_no_failure() {
    let oracle = concat!(
        r#"{"format": "import-linter.verdicts", "version": 1, "commits": 1, "lines": 3}"#,
        "\n",
        r#"{"kind": "commit", "commit": "c1", "error": null, "verdicts": {"kept": 1, "invalid": 1}}"#,
        "\n",
        r#"{"kind": "contract", "commit": "c1", "id": "no-client", "type": "forbidden", "verdict": "kept", "breaches": []}"#,
        "\n",
        r#"{"kind": "contract", "commit": "c1", "id": "gone", "type": "forbidden", "verdict": "invalid", "message": "Module 'app.gone' does not exist.", "breaches": []}"#,
        "\n",
    );
    let record = r#"{"format_version":1,"producer":"ordy 0.1.0","commit":"c1","rules":[{"id":"no-client","mode":"hold","verdict":"kept"},{"id":"gone","mode":"hold","verdict":"not_judged"}],"findings":[]}"#;
    let files = |oracle: String| {
        [
            ("oracle.jsonl", oracle),
            ("records.jsonl", format!("{record}\n")),
        ]
    };

    let (refused, failed) = (
        ran(
            "verdicts oracle.jsonl records.jsonl",
            &files(oracle.to_owned()),
        ),
        ran(
            "verdicts oracle.jsonl records.jsonl",
            &files(oracle.replace(r#""verdict": "invalid""#, r#""verdict": "error""#)),
        ),
    );

    assert_eq!(
        (refused.out, refused.exit),
        (
            vec!["equal: 1 commits and 2 rules compared, 0 breaches of the oracle against 0 findings of the records; 0 commits of the oracle and 0 of the records stand in one side alone.".to_owned()],
            0
        )
    );
    assert_eq!(
        (failed.err, failed.exit),
        (
            vec!["error: the oracle failed at c1 on gone: import-linter failed on the contract: Module 'app.gone' does not exist.".to_owned()],
            2
        )
    );
}
