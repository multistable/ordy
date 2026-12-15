// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command end to end on made-up files whose oracle names packages and whose records name files: a finding under each pair and each finding under a pair, with each edge of standing under; an acyclic pair compared exactly; and the fields of a record that a comparison does not read.

use super::given::{Finding, compared, oracle, outcome, record};

/// A comparison of one finding: the oracle's pairs, the finding's two names, the lines that standard output holds, and the exit.
type Member<'a> = (&'a [&'a str], [&'a str; 2], Vec<String>, u8);

/// The reason that each explanation of these tests gives.
const WHY: &str = "The engine follows one more kind of edge.";

/// Returns a file that explains the breach `fingerprint` of `no-clients`, as a JSON list of two names, with [`WHY`].
fn explains(fingerprint: &str) -> String {
    format!(r#"{{"rule": "no-clients", "fingerprint": {fingerprint}, "reason": "{WHY}"}}"#)
}

/// Findings that name files beneath a pair's two packages answer the pair, however many they are.
///
/// Scenario: the oracle breaks `no-clients` by the pair of the packages `shop.domain` and `shop.clients`, and lists no proof; the record breaks it by two findings, each a file of `shop/domain` that reaches a file of `shop/clients`.
///
/// Expected behavior:
/// - standard output holds one line, `equal`, with 1 breach of the oracle against 2 findings of the records;
/// - the exit is `0`.
#[test]
fn findings_that_name_files_beneath_a_pair_s_two_packages_answer_the_pair() {
    let said = oracle(
        "forbidden",
        &[r#"{"importer": "shop.domain", "imported": "shop.clients"}"#],
    );
    let found = record(&[
        (["shop/domain/orders.py", "shop/clients/http.py"], &[]),
        (["shop/domain/prices.py", "shop/clients/soap.py"], &[]),
    ]);

    let ran = compared(&said, &found, None);

    assert_eq!(ran.out, [outcome("equal", 1, 2)]);
    assert_eq!(ran.exit, 0);
}

/// A finding stands under a pair by dots and after each name is read as its module: at the pair's own modules, beneath them, under two pairs at once, and never by letters alone.
///
/// Scenario: the members are six comparisons, each of one finding with no chain against pairs that list no proof: a finding of a file three packages down against the two pairs `shop.domain` to `shop.clients` and `shop.domain.orders` to `shop.clients`; a finding of two files of `shop/core` against the pair of `shop.core` and `shop.core`; a finding of the two packages' own `__init__.py` against `shop.domain` to `shop.clients`; a finding of two stubs, `shop/domain/orders.pyi` and `shop/clients.pyi`, against the same pair; a finding that reaches `shop/clients2/http.py` against it; and a finding of `shop/domain2/orders.py` against it.
///
/// Expected behavior:
/// - the first four are `equal`, exit `0`: the first with 2 breaches of the oracle against 1 finding, the others with 1 against 1;
/// - the last two are `unexplained`, exit `1`, each by the oracle's pair, which the records lack, and by the finding, which the oracle lacks: `shop.clients2` is not beneath `shop.clients`, nor `shop.domain2` beneath `shop.domain`.
#[test]
fn a_finding_stands_under_a_pair_by_dots_once_each_name_is_read_as_its_module() {
    let pair = r#"{"importer": "shop.domain", "imported": "shop.clients"}"#;
    let nested = r#"{"importer": "shop.domain.orders", "imported": "shop.clients"}"#;
    let same = r#"{"importer": "shop.core", "imported": "shop.core"}"#;
    let lacked = r#"unexplained: c1 no-clients: the oracle finds the breach ["shop.domain","shop.clients"], and the records do not."#;
    let apart = |finding: &str| {
        vec![
            lacked.to_owned(),
            format!(
                "unexplained: c1 no-clients: the records find the breach {finding}, and the oracle does not."
            ),
            outcome("unexplained", 1, 1),
        ]
    };
    let members: [Member<'_>; 6] = [
        (
            &[pair, nested],
            ["shop/domain/orders/model.py", "shop/clients/http.py"],
            vec![outcome("equal", 2, 1)],
            0,
        ),
        (
            &[same],
            ["shop/core/a.py", "shop/core/b.py"],
            vec![outcome("equal", 1, 1)],
            0,
        ),
        (
            &[pair],
            ["shop/domain/__init__.py", "shop/clients/__init__.py"],
            vec![outcome("equal", 1, 1)],
            0,
        ),
        (
            &[pair],
            ["shop/domain/orders.pyi", "shop/clients.pyi"],
            vec![outcome("equal", 1, 1)],
            0,
        ),
        (
            &[pair],
            ["shop/domain/orders.py", "shop/clients2/http.py"],
            apart(r#"["shop.domain.orders","shop.clients2.http"]"#),
            1,
        ),
        (
            &[pair],
            ["shop/domain2/orders.py", "shop/clients/http.py"],
            apart(r#"["shop.domain2.orders","shop.clients.http"]"#),
            1,
        ),
    ];

    for (pairs, names, lines, exit) in members {
        let ran = compared(&oracle("forbidden", pairs), &record(&[(names, &[])]), None);
        assert_eq!((ran.out, ran.exit), (lines, exit), "{names:?}");
    }
}

/// A pair of the oracle's with no finding under it is a breach that the records lack, which no explanation covers.
///
/// Scenario: the oracle breaks `no-clients` by `shop.domain` to `shop.clients` and by `shop.web` to `shop.clients`; the record's one finding stands under the first pair; the command runs with no explanation, and with an explanation of the second pair.
///
/// Expected behavior:
/// - with none, standard output holds the pair of `shop.web` and `shop.clients` as a breach that the records do not find, then `unexplained` with 2 breaches against 1 finding, and the exit is `1`;
/// - with the explanation, it holds the same breach, then the explanation as one that names where the records say less, then `unexplained`, and the exit is `1`.
#[test]
fn a_pair_with_no_finding_under_it_is_a_breach_that_the_records_lack_whatever_is_explained() {
    let said = oracle(
        "forbidden",
        &[
            r#"{"importer": "shop.domain", "imported": "shop.clients"}"#,
            r#"{"importer": "shop.web", "imported": "shop.clients"}"#,
        ],
    );
    let found = record(&[(["shop/domain/orders.py", "shop/clients/http.py"], &[])]);

    let (bare, explained) = (
        compared(&said, &found, None),
        compared(
            &said,
            &found,
            Some(&explains(r#"["shop.web", "shop.clients"]"#)),
        ),
    );

    let lacked = r#"unexplained: c1 no-clients: the oracle finds the breach ["shop.web","shop.clients"], and the records do not."#;
    assert_eq!(
        (bare.out, bare.exit),
        (vec![lacked.to_owned(), outcome("unexplained", 2, 1)], 1)
    );
    assert_eq!(
        (explained.out, explained.exit),
        (
            vec![
                lacked.to_owned(),
                r#"unexplained: the explanation of no-clients ["shop.web","shop.clients"] names where the records say less than the oracle, which no explanation covers."#.to_owned(),
                outcome("unexplained", 2, 1),
            ],
            1
        )
    );
}

/// A finding that stands under no pair of the oracle's is an extra, unexplained alone and an explained superset with its explanation.
///
/// Scenario: the oracle breaks `no-clients` by `shop.domain` to `shop.clients`; the record finds a file of `shop/domain` that reaches the clients, and a file of `shop/web` that does; the command runs with no explanation, and with an explanation of the second finding by its two modules.
///
/// Expected behavior:
/// - with none, standard output holds the finding of `shop.web.views` and `shop.clients.http` as a breach that the oracle does not find, then `unexplained` with 1 breach against 2 findings, and the exit is `1`;
/// - with the explanation, it holds the explained extra with its reason, then `explained superset`, and the exit is `0`.
#[test]
fn a_finding_under_no_pair_is_an_extra_that_its_explanation_covers() {
    let said = oracle(
        "forbidden",
        &[r#"{"importer": "shop.domain", "imported": "shop.clients"}"#],
    );
    let found = record(&[
        (["shop/domain/orders.py", "shop/clients/http.py"], &[]),
        (["shop/web/views.py", "shop/clients/http.py"], &[]),
    ]);

    let (bare, explained) = (
        compared(&said, &found, None),
        compared(
            &said,
            &found,
            Some(&explains(r#"["shop.web.views", "shop.clients.http"]"#)),
        ),
    );

    assert_eq!(
        (bare.out, bare.exit),
        (
            vec![
                r#"unexplained: c1 no-clients: the records find the breach ["shop.web.views","shop.clients.http"], and the oracle does not."#.to_owned(),
                outcome("unexplained", 1, 2),
            ],
            1
        )
    );
    assert_eq!(
        (explained.out, explained.exit),
        (
            vec![
                format!(
                    r#"explained: c1 no-clients ["shop.web.views","shop.clients.http"]: {WHY}"#
                ),
                outcome("explained superset", 1, 2),
            ],
            0
        )
    );
}

/// An acyclic rule's pair is compared by its two members exactly, and no proof of it is read on either side.
///
/// Scenario: the oracle breaks `no-clients`, of the type `acyclic_siblings`, by `shop.b` and `shop.a`, and lists a direct import between two of their files; the record finds the pair of the units `shop/a` and `shop/b` with a chain whose hops do not join; then, in its place, the record finds two files beneath them, `shop/a/x.py` and `shop/b/y.py`.
///
/// Expected behavior:
/// - the units' pair is `equal`, exit `0`, with 1 breach against 1 finding: neither the oracle's import nor the record's chain is read;
/// - the files' pair is `unexplained`, exit `1`: the oracle's pair is one that the records lack, and the finding one that the oracle lacks.
#[test]
fn an_acyclic_rule_s_pair_is_compared_exactly_and_no_proof_of_it_is_read() {
    let said = oracle(
        "acyclic_siblings",
        &[
            r#"{"importer": "shop.b", "imported": "shop.a", "direct": [["shop.b.y", "shop.a.x", []]], "chains": []}"#,
        ],
    );
    let unjoined: &[[&str; 2]] = &[
        ["shop/a/x.py", "shop/util.py"],
        ["shop/wire.py", "shop/b/y.py"],
    ];
    let units: Finding<'_> = (["shop/a", "shop/b"], unjoined);

    let (exact, beneath) = (
        compared(&said, &record(&[units]), None),
        compared(
            &said,
            &record(&[(["shop/a/x.py", "shop/b/y.py"], &[])]),
            None,
        ),
    );

    assert_eq!((exact.out, exact.exit), (vec![outcome("equal", 1, 1)], 0));
    assert_eq!(
        (beneath.out, beneath.exit),
        (
            vec![
                r#"unexplained: c1 no-clients: the oracle finds the breach ["shop.a","shop.b"], and the records do not."#.to_owned(),
                r#"unexplained: c1 no-clients: the records find the breach ["shop.a.x","shop.b.y"], and the oracle does not."#.to_owned(),
                outcome("unexplained", 1, 1),
            ],
            1
        )
    );
}

/// A rule that the oracle says is acyclic at one commit is acyclic at a commit where the oracle does not answer it: the chain of its finding there is a cycle's, and is not held to a forbid's.
///
/// Scenario: at `c1` the oracle breaks `cycles`, of the type `acyclic_siblings`, by `shop.b` and `shop.a`; at `c2` it keeps `other` and has no line for `cycles`. The records break `cycles` at both commits by the units `shop/a` and `shop/b`, with the chain from `shop/a/x.py` to `shop/b/y.py`, and keep `other` at `c2`. The command runs with no explanation, and with an explanation of `cycles` as a whole at `c2`.
///
/// Expected behavior:
/// - with none, standard output holds `cycles` at `c2` as a rule that the records alone answer, and nothing of its chain, then `unexplained`, and the exit is `1`;
/// - with the explanation, it holds the explained extra, then `explained superset`, and the exit is `0`.
#[test]
fn a_rule_that_is_acyclic_at_one_commit_is_acyclic_where_the_oracle_does_not_answer_it() {
    let said = concat!(
        r#"{"format": "import-linter.verdicts", "version": 1, "commits": 2, "lines": 4}"#,
        "\n",
        r#"{"kind": "commit", "commit": "c1", "error": null, "verdicts": {"broken": 1}}"#,
        "\n",
        r#"{"kind": "contract", "commit": "c1", "id": "cycles", "type": "acyclic_siblings", "verdict": "broken", "breaches": [{"importer": "shop.b", "imported": "shop.a"}]}"#,
        "\n",
        r#"{"kind": "commit", "commit": "c2", "error": null, "verdicts": {"kept": 1}}"#,
        "\n",
        r#"{"kind": "contract", "commit": "c2", "id": "other", "type": "forbidden", "verdict": "kept", "breaches": []}"#,
        "\n",
    );
    let cycle = r#"{"code":"cycles","mode":"hold","verdict":"broken","state":"new","message":"m.","span":{"file":"shop/a/x.py","line":1},"chain":[{"file":"shop/a/x.py","line":1,"imports":"shop/b/y.py","edge":"certain","when":"at import","mechanism":"import statement"}],"fingerprint":["shop/a","shop/b"]}"#;
    let found = format!(
        concat!(
            r#"{{"format_version":1,"producer":"ordy 0.1.0","commit":"c1","rules":[{{"id":"cycles","mode":"hold","verdict":"broken"}}],"findings":[{cycle}]}}"#,
            "\n",
            r#"{{"format_version":1,"producer":"ordy 0.1.0","commit":"c2","rules":[{{"id":"cycles","mode":"hold","verdict":"broken"}},{{"id":"other","mode":"hold","verdict":"kept"}}],"findings":[{cycle}]}}"#,
        ),
        cycle = cycle
    );
    let counted = "2 commits and 3 rules compared, 1 breaches of the oracle against 2 findings of the records; 0 commits of the oracle and 0 of the records stand in one side alone.";

    let (bare, explained) = (
        compared(said, &found, None),
        compared(
            said,
            &found,
            Some(
                r#"{"rule": "cycles", "commit": "c2", "reason": "The rule is the engine's alone there."}"#,
            ),
        ),
    );

    assert_eq!(
        (bare.out, bare.exit),
        (
            vec![
                "unexplained: c2 cycles: the records answer the rule, and the oracle does not."
                    .to_owned(),
                format!("unexplained: {counted}"),
            ],
            1
        )
    );
    assert_eq!(
        (explained.out, explained.exit),
        (
            vec![
                "explained: c2 cycles as a whole: The rule is the engine's alone there.".to_owned(),
                format!("explained superset: {counted}"),
            ],
            0
        )
    );
}

/// A comparison reads no field of a record beyond its commit, its rules' ids and verdicts, and its findings' codes, fingerprints and hops' two files.
///
/// Scenario: the oracle breaks `no-clients` by `shop.domain` to `shop.clients`, proved by one direct import; a first record answers it with two findings, each proved by one hop; a second record names the same commit, rule, verdict, fingerprints and hops, and gives another `producer`, a `base` with the rule's counts, each finding's `cause` and the parts `owed` and `paid`, the mode `report`, the second finding as `possibly_broken`, other messages, other spans, another line and `possible` in a hop, and a `why` and a `fix`.
///
/// Expected behavior:
/// - each record prints the one line `unexplained` with the same difference, the second finding's import that the oracle does not list, and exits `1`: the two runs print the same lines.
#[test]
fn a_comparison_reads_no_other_field_of_a_record() {
    let said = oracle(
        "forbidden",
        &[
            r#"{"importer": "shop.domain", "imported": "shop.clients", "direct": [["shop.domain.orders", "shop.clients.http", [3]]]}"#,
        ],
    );
    let plain = record(&[
        (
            ["shop/domain/orders.py", "shop/clients/http.py"],
            &[["shop/domain/orders.py", "shop/clients/http.py"]],
        ),
        (
            ["shop/domain/prices.py", "shop/clients/soap.py"],
            &[["shop/domain/prices.py", "shop/clients/soap.py"]],
        ),
    ]);
    let other = concat!(
        r#"{"format_version":1,"producer":"another 9.9.9","commit":"c1","base":{"asked":"c0","from":"option","commits":["c0"],"shallow":false},"rules":[{"id":"no-clients","mode":"report","verdict":"broken","new":{"certain":1,"possible":1},"owed":{"certain":0,"possible":0},"paid":{"certain":0,"possible":0}}],"findings":["#,
        r#"{"code":"no-clients","mode":"report","verdict":"broken","state":"new","message":"Another message.","span":{"file":"elsewhere.py","line":99},"chain":[{"file":"shop/domain/orders.py","line":41,"imports":"shop/clients/http.py","edge":"certain","when":"at import","mechanism":"import statement"}],"cause":[0],"why":"A reason.","fix":"A fix.","fingerprint":["shop/domain/orders.py","shop/clients/http.py"]},"#,
        r#"{"code":"no-clients","mode":"report","verdict":"possibly_broken","state":"new","message":"Yet another.","span":{"file":"elsewhere.py","line":7},"chain":[{"file":"shop/domain/prices.py","line":12,"imports":"shop/clients/soap.py","edge":"possible","when":"at import","mechanism":"import statement"}],"cause":[0],"fingerprint":["shop/domain/prices.py","shop/clients/soap.py"]}],"#,
        r#""owed":{"count":0,"total":0,"truncated":false,"findings":[]},"paid":{"count":0,"total":0,"truncated":false,"paid":[]}}"#,
    );

    let (first, second) = (compared(&said, &plain, None), compared(&said, other, None));

    let lines = vec![
        r#"unexplained: c1 no-clients: the records' finding ["shop.domain.prices","shop.clients.soap"] is proved by the one import ["shop.domain.prices","shop.clients.soap"], which the oracle does not list."#.to_owned(),
        outcome("unexplained", 1, 2),
    ];
    assert_eq!((first.out, first.exit), (lines.clone(), 1));
    assert_eq!((second.out, second.exit), (lines, 1));
}
