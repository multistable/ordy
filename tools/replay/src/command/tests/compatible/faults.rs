// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the migration's own output must never give, each unexplained, and the inputs that the readers of compat's answers and of the migrations refuse before any comparison.

use super::{BREACH, compat, contract, folded, migrated, migrations, record};

/// A finding of the declarations that the migration's own output gives, other than a child that is no layer, and a record that refuses the change for no finding, are each unexplained, and exit `1`.
///
/// Scenario: the members are compat keeping `no-client` and every rule kept, the record finding an exception of `app/no-client` that matches nothing; compat breaking `no-client` by one pair and the record broken by that pair, with the same finding; and every rule kept, the record refusing the change with no finding.
///
/// Expected behavior:
/// - the first two name, before the outcome, the commit, the rule and the finding, `exception_matches_nothing`;
/// - the third names the commit and the refusal;
/// - each ends `unexplained`, and exits `1`.
#[test]
fn a_finding_of_the_declarations_or_a_refusal_on_the_migration_s_own_output_is_unexplained() {
    let kept = compat(&[contract("no-client", "kept", &[])]);
    let broken = compat(&[contract("no-client", "broken", &[["app.a", "app.client"]])]);
    let all_kept = [("app/no-client", "kept"), ("app/no-client-of-b", "kept")];
    let pair_broken = [("app/no-client", "broken"), ("app/no-client-of-b", "kept")];
    let unmatched = [("exception_matches_nothing", "app/ordy.toml", 1)];
    let silent = record(&all_kept, &[], &[]);
    assert_eq!(silent.matches(r#""refuses":false"#).count(), 1);
    let refusing = silent.replace(r#""refuses":false"#, r#""refuses":true"#);
    let members = [
        (
            "kept",
            folded(&kept, &record(&all_kept, &[], &unmatched), &migrated()),
        ),
        (
            "broken",
            folded(
                &broken,
                &record(&pair_broken, &[BREACH], &unmatched),
                &migrated(),
            ),
        ),
        ("refusing", folded(&kept, &refusing, &migrated())),
    ];
    let found = "unexplained: c1 app/no-client: the records' declarations find `exception_matches_nothing` for `//app/extra`, which the migration's own output never gives.";
    let refused = "unexplained: c1: the record refuses the change, and no finding of its declarations says why.";

    for (member, ran) in members {
        let named = if member == "refusing" { refused } else { found };
        let last = ran
            .out
            .last()
            .is_some_and(|line| line.starts_with("unexplained: 1 commits"));
        assert_eq!(
            (ran.out.iter().any(|line| line == named), last, ran.exit),
            (true, true, 1),
            "{member}: {ran:?}"
        );
    }
}

/// A rule that the migrations list under two contracts at one commit is refused, and exits `2`: its breaches belong to neither alone.
///
/// Scenario: compat keeps `no-client` and breaks `other`; the migration lists `app/no-client` under both.
///
/// Expected behavior:
/// - standard error names the rule and the two contracts, nothing is on standard output, and the exit is `2`.
#[test]
fn a_rule_listed_under_two_contracts_is_refused() {
    let compat = compat(&[
        contract("no-client", "kept", &[]),
        contract("other", "broken", &[["app.a", "app.client"]]),
    ]);
    let twice = migrations(&[
        ("no-client", Some(&["app/no-client"])),
        ("other", Some(&["app/no-client"])),
    ]);
    let rules = [("app/no-client", "broken")];

    let ran = folded(&compat, &record(&rules, &[BREACH], &[]), &twice);

    let named = ran.err.iter().any(|line| {
        line.contains("`app/no-client`") && line.contains("`no-client`") && line.contains("`other`")
    });
    assert_eq!((ran.out.len(), named, ran.exit), (0, true, 2), "{ran:?}");
}

/// An empty file of compat's answers is refused by its own reader, before any comparison, and exits `2`.
///
/// Scenario: compat's answers are an empty file beside whole records and migrations.
///
/// Expected behavior:
/// - standard error names the file and says that it holds no line and so no header; the exit is `2`.
#[test]
fn an_empty_file_of_compat_s_answers_is_refused_by_its_reader() {
    let whole = record(
        &[("app/no-client", "kept"), ("app/no-client-of-b", "kept")],
        &[],
        &[],
    );

    let ran = folded("", &whole, &migrated());

    let expected =
        vec!["error: `compat.jsonl`, line 1: The file holds no line, and so no header.".to_owned()];
    assert_eq!((ran.err, ran.exit), (expected, 2));
}
