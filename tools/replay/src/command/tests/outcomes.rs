// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command end to end on made-up files, for each outcome: what it prints, and its exit.

use super::given::{KEPT, ORACLE, broken, ran, sides};

/// Records that answer as the oracle does print `equal`, and exit `0`.
///
/// Scenario: `replay verdicts oracle.jsonl records.jsonl`, the records answering `c1` and `c2` as the oracle does.
///
/// Expected behavior:
/// - standard output holds one line: `equal`, 2 commits and 2 rules compared, 1 breach of the oracle against 1 finding of the records, none in one side alone;
/// - standard error holds nothing, and the exit is `0`.
#[test]
fn records_that_answer_as_the_oracle_does_print_equal_and_exit_0() {
    let ran = ran(
        "verdicts oracle.jsonl records.jsonl",
        &sides(&broken("broken", &[["app.a", "app.client"]])),
    );

    assert_eq!(
        ran.out,
        [
            "equal: 2 commits and 2 rules compared, 1 breaches of the oracle against 1 findings of the records; 0 commits of the oracle and 0 of the records stand in one side alone."
        ]
    );
    assert_eq!((ran.err.len(), ran.exit), (0, 0));
}

/// A planted difference is printed on its own line, and the comparison exits `1`.
///
/// Scenario: the records of `c2` drop the oracle's breach and keep the rule.
///
/// Expected behavior:
/// - standard output holds the missing breach, then the verdict that differs, then the outcome `unexplained`;
/// - the exit is `1`.
#[test]
fn a_planted_difference_is_printed_and_the_comparison_exits_1() {
    let ran = ran(
        "verdicts oracle.jsonl records.jsonl",
        &sides(&broken("kept", &[])),
    );

    assert_eq!(
        ran.out,
        [
            r#"unexplained: c2 no-client: the oracle finds the breach ["app.a","app.client"], and the records do not."#,
            "unexplained: c2 no-client: the oracle's verdict is `broken` and the records' `kept`, and no breach that the records add accounts for it.",
            "unexplained: 2 commits and 2 rules compared, 1 breaches of the oracle against 0 findings of the records; 0 commits of the oracle and 0 of the records stand in one side alone.",
        ]
    );
    assert_eq!(ran.exit, 1);
}

/// A breach that the records add is unexplained with no explanation, exit `1`, and an explained superset with one, exit `0`.
///
/// Scenario: the records of `c2` add the pair `app.b` to `app.client`; the command runs once with no explanations, and once with `--explained` and a file that explains the pair.
///
/// Expected behavior:
/// - with none, standard output names the extra breach, then the outcome `unexplained`, and the exit is `1`;
/// - with the file, it names the explained extra with its reason, then the outcome `explained superset`, and the exit is `0`.
#[test]
fn an_added_breach_is_unexplained_alone_and_an_explained_superset_with_its_explanation() {
    let mut files = sides(&broken(
        "broken",
        &[["app.a", "app.client"], ["app.b", "app.client"]],
    ));
    files.push(("why.jsonl", r#"{"rule": "no-client", "fingerprint": ["app.b", "app.client"], "reason": "The engine counts the parent package."}"#.to_owned()));

    let (bare, explained) = (
        ran("verdicts oracle.jsonl records.jsonl", &files),
        ran(
            "verdicts oracle.jsonl records.jsonl --explained why.jsonl",
            &files,
        ),
    );

    assert_eq!(
        (bare.out, bare.exit),
        (
            vec![
                r#"unexplained: c2 no-client: the records find the breach ["app.b","app.client"], and the oracle does not."#.to_owned(),
                "unexplained: 2 commits and 2 rules compared, 1 breaches of the oracle against 2 findings of the records; 0 commits of the oracle and 0 of the records stand in one side alone.".to_owned(),
            ],
            1
        )
    );
    assert_eq!(
        (explained.out, explained.exit),
        (
            vec![
                r#"explained: c2 no-client ["app.b","app.client"]: The engine counts the parent package."#.to_owned(),
                "explained superset: 2 commits and 2 rules compared, 1 breaches of the oracle against 2 findings of the records; 0 commits of the oracle and 0 of the records stand in one side alone.".to_owned(),
            ],
            0
        )
    );
}

/// A breach that the records spell by paths, and an acyclic pair that they give in the other order, compare equal with the oracle's.
///
/// Scenario: the oracle breaks `no-client`, of the type `forbidden`, by `billing.ledger` and `billing.client`, and `cycles`, of the type `acyclic_siblings`, by `app.b` and `app.a`; the record names the first breach `billing/ledger` and `billing/client.py`, and the second `app/a` and `app/b`.
///
/// Expected behavior:
/// - standard output holds one line, `equal`, with 1 commit and 2 rules compared, 2 breaches of the oracle against 2 findings;
/// - the exit is `0`.
#[test]
fn a_breach_spelled_by_paths_and_an_acyclic_pair_in_the_other_order_compare_equal() {
    let oracle = concat!(
        r#"{"format": "import-linter.verdicts", "version": 1, "commits": 1, "lines": 3}"#,
        "\n",
        r#"{"kind": "commit", "commit": "c1", "error": null, "verdicts": {"broken": 2}}"#,
        "\n",
        r#"{"kind": "contract", "commit": "c1", "id": "cycles", "type": "acyclic_siblings", "verdict": "broken", "breaches": [{"importer": "app.b", "imported": "app.a"}]}"#,
        "\n",
        r#"{"kind": "contract", "commit": "c1", "id": "no-client", "type": "forbidden", "verdict": "broken", "breaches": [{"importer": "billing.ledger", "imported": "billing.client"}]}"#,
        "\n",
    );
    let finding = |code: &str, one: &str, two: &str| {
        format!(
            r#"{{"code":"{code}","mode":"hold","verdict":"broken","state":"new","message":"m.","span":{{"file":"a.py","line":1}},"chain":[],"fingerprint":["{one}","{two}"]}}"#
        )
    };
    let record = format!(
        r#"{{"format_version":1,"producer":"ordy 0.1.0","commit":"c1","rules":[{{"id":"cycles","mode":"hold","verdict":"broken"}},{{"id":"no-client","mode":"hold","verdict":"broken"}}],"findings":[{},{}]}}"#,
        finding("cycles", "app/a", "app/b"),
        finding("no-client", "billing/ledger", "billing/client.py")
    );

    let ran = ran(
        "verdicts oracle.jsonl records.jsonl",
        &[
            ("oracle.jsonl", oracle.to_owned()),
            ("records.jsonl", record),
        ],
    );

    assert_eq!(
        ran.out,
        [
            "equal: 1 commits and 2 rules compared, 2 breaches of the oracle against 2 findings of the records; 0 commits of the oracle and 0 of the records stand in one side alone."
        ]
    );
    assert_eq!(ran.exit, 0);
}

/// A commit that the records do not answer is printed as a difference, and the comparison exits `1`.
///
/// Scenario: the records answer `c1` alone of the oracle's two commits.
///
/// Expected behavior:
/// - standard output names `c2` as answered by the oracle alone, then the outcome `unexplained`, with 1 commit compared, no breach and no finding at it, and 1 commit of the oracle's alone;
/// - the exit is `1`.
#[test]
fn a_commit_that_the_records_do_not_answer_is_printed_and_the_comparison_exits_1() {
    let files = [
        ("oracle.jsonl", ORACLE.to_owned()),
        ("records.jsonl", format!("{KEPT}\n")),
    ];

    let ran = ran("verdicts oracle.jsonl records.jsonl", &files);

    assert_eq!(
        ran.out,
        [
            "unexplained: c2: the oracle answers the commit, and the records do not.",
            "unexplained: 1 commits and 1 rules compared, 0 breaches of the oracle against 0 findings of the records; 1 commits of the oracle and 0 of the records stand in one side alone.",
        ]
    );
    assert_eq!(ran.exit, 1);
}

/// An explanation of a rule whose records say less than the oracle is printed as a difference beside the difference it names, and the comparison exits `1`.
///
/// Scenario: the records of `c2` keep `no-client`, which the oracle breaks by one pair, and the explanations explain `no-client` as a whole.
///
/// Expected behavior:
/// - standard output holds the missing breach, the verdict that differs, then the explanation as one that names where the records say less, and the outcome `unexplained`;
/// - the exit is `1`.
#[test]
fn an_explanation_of_records_that_say_less_is_printed_as_a_difference_and_exits_1() {
    let mut files = sides(&broken("kept", &[]));
    files.push((
        "why.jsonl",
        r#"{"rule": "no-client", "reason": "Broad."}"#.to_owned(),
    ));

    let ran = ran(
        "verdicts oracle.jsonl records.jsonl --explained why.jsonl",
        &files,
    );

    assert_eq!(
        ran.out,
        [
            r#"unexplained: c2 no-client: the oracle finds the breach ["app.a","app.client"], and the records do not."#,
            "unexplained: c2 no-client: the oracle's verdict is `broken` and the records' `kept`, and no breach that the records add accounts for it.",
            "unexplained: the explanation of no-client as a whole names where the records say less than the oracle, which no explanation covers.",
            "unexplained: 2 commits and 2 rules compared, 1 breaches of the oracle against 0 findings of the records; 0 commits of the oracle and 0 of the records stand in one side alone.",
        ]
    );
    assert_eq!(ran.exit, 1);
}

/// A file and its stub that the records find as two breaches compare equal with the oracle's one pair of modules, and a commit that the records alone answer is not read for breaches.
///
/// Scenario: the records of `c2` break `no-client` by `app/a.py` to `app/client.py` and by `app/a.py` to `app/client.pyi`, where the oracle breaks it by `app.a` to `app.client`; the records also answer `c9`, which the oracle does not, with the same two findings.
///
/// Expected behavior:
/// - standard output holds one line, `equal`, with 2 commits and 2 rules compared, 1 breach of the oracle against the 1 finding that the two are, and 1 commit of the records alone;
/// - the exit is `0`.
#[test]
fn a_file_and_its_stub_compare_equal_with_one_pair_of_modules() {
    let two = |commit: &str| {
        let finding = |imported: &str| {
            format!(
                r#"{{"code":"no-client","mode":"hold","verdict":"broken","state":"new","message":"m.","span":{{"file":"app/a.py","line":3}},"chain":[],"fingerprint":["app/a.py","{imported}"]}}"#
            )
        };
        format!(
            r#"{{"format_version":1,"producer":"ordy 0.1.0","commit":"{commit}","rules":[{{"id":"no-client","mode":"hold","verdict":"broken"}}],"findings":[{},{}]}}"#,
            finding("app/client.py"),
            finding("app/client.pyi")
        )
    };
    let files = [
        ("oracle.jsonl", ORACLE.to_owned()),
        (
            "records.jsonl",
            format!("{KEPT}\n{}\n{}\n", two("c2"), two("c9")),
        ),
    ];

    let ran = ran("verdicts oracle.jsonl records.jsonl", &files);

    assert_eq!(
        ran.out,
        [
            "equal: 2 commits and 2 rules compared, 1 breaches of the oracle against 1 findings of the records; 0 commits of the oracle and 1 of the records stand in one side alone."
        ]
    );
    assert_eq!(ran.exit, 0);
}

/// An explanation that gives a pair the other way round covers nothing at a commit where the oracle says that the rule is not acyclic, though it says so at another commit.
///
/// Scenario: the oracle keeps `r` at `c1`, of the type `acyclic_siblings`, and at `c2`, of the type `forbidden`; the records keep `r` at `c1` and break it at `c2` by `app/a` to `app/b.py`; the explanation of `c2` gives the pair as `app.b` and `app.a`.
///
/// Expected behavior:
/// - standard output names the extra breach `app.a` to `app.b` at `c2`, then the explanation as one that covers nothing, then the outcome `unexplained`;
/// - the exit is `1`.
#[test]
fn a_pair_explained_the_other_way_round_covers_nothing_where_the_rule_is_not_acyclic() {
    let oracle = concat!(
        r#"{"format": "import-linter.verdicts", "version": 1, "commits": 2, "lines": 4}"#,
        "\n",
        r#"{"kind": "commit", "commit": "c1", "error": null, "verdicts": {"kept": 1}}"#,
        "\n",
        r#"{"kind": "contract", "commit": "c1", "id": "r", "type": "acyclic_siblings", "verdict": "kept", "breaches": []}"#,
        "\n",
        r#"{"kind": "commit", "commit": "c2", "error": null, "verdicts": {"kept": 1}}"#,
        "\n",
        r#"{"kind": "contract", "commit": "c2", "id": "r", "type": "forbidden", "verdict": "kept", "breaches": []}"#,
        "\n",
    );
    let records = concat!(
        r#"{"format_version":1,"producer":"ordy 0.1.0","commit":"c1","rules":[{"id":"r","mode":"hold","verdict":"kept"}],"findings":[]}"#,
        "\n",
        r#"{"format_version":1,"producer":"ordy 0.1.0","commit":"c2","rules":[{"id":"r","mode":"hold","verdict":"broken"}],"findings":[{"code":"r","mode":"hold","verdict":"broken","state":"new","message":"m.","span":{"file":"app/a.py","line":1},"chain":[],"fingerprint":["app/a","app/b.py"]}]}"#,
        "\n",
    );
    let files = [
        ("oracle.jsonl", oracle.to_owned()),
        ("records.jsonl", records.to_owned()),
        ("why.jsonl", r#"{"rule": "r", "fingerprint": ["app.b", "app.a"], "commit": "c2", "reason": "Ordered."}"#.to_owned()),
    ];

    let ran = ran(
        "verdicts oracle.jsonl records.jsonl --explained why.jsonl",
        &files,
    );

    assert_eq!(
        ran.out,
        [
            r#"unexplained: c2 r: the records find the breach ["app.a","app.b"], and the oracle does not."#,
            r#"unexplained: the explanation of r ["app.b","app.a"] at c2 covers nothing that the records find beyond the oracle."#,
            "unexplained: 2 commits and 2 rules compared, 0 breaches of the oracle against 1 findings of the records; 0 commits of the oracle and 0 of the records stand in one side alone.",
        ]
    );
    assert_eq!(ran.exit, 1);
}
