// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the comparer reads of a contract about cycles, which compat's own answer says by its type: its verdict alone, its pairs counted on each side; and that no other contract is read so.

use super::{Owed, compat, contract, folded, migrated, record};

/// Returns compat's answer of `no-client`, of the type `acyclic_siblings` in place of `forbidden`, that `verdict` judges: no pair, and one import nominated between each two modules of `cycles`.
fn siblings(verdict: &str, cycles: &[[&str; 2]]) -> String {
    let cycles: Vec<serde_json::Value> = cycles
        .iter()
        .map(|[importer, imported]| {
            serde_json::json!({"package": "app", "importer": importer, "imported": imported, "imports": [[importer, imported]]})
        })
        .collect();
    contract("no-client", verdict, &[])
        .replace(r#""type":"forbidden""#, r#""type":"acyclic_siblings""#)
        .replace(
            r#""cycles":[]"#,
            &format!(r#""cycles":{}"#, serde_json::json!(cycles)),
        )
}

/// The breach of `app/no-client` between two files.
const BREACH: Owed<'static> = (
    "app/no-client",
    "broken",
    false,
    ["app/a/b.py", "app/a/c.py"],
);

/// The verdicts of the two rules of `no-client` where the first is broken.
const BROKEN: [(&str, &str); 2] = [("app/no-client", "broken"), ("app/no-client-of-b", "kept")];

/// The verdicts of the two rules of `no-client` where both are kept.
const KEPT: [(&str, &str); 2] = [("app/no-client", "kept"), ("app/no-client-of-b", "kept")];

/// Returns the records of `no-client` broken by [`BREACH`], its fingerprint the names of the units `members`.
fn broken_between(members: [&str; 2]) -> String {
    let written = record(&BROKEN, &[BREACH], &[]);
    let files = r#""fingerprint":["app/a/b.py","app/a/c.py"]"#;
    assert_eq!(written.matches(files).count(), 1);
    let named = format!(r#""fingerprint":{}"#, serde_json::json!(members));
    written.replace(files, &named)
}

/// A contract about cycles is compared by its verdict alone: its pairs are counted on each side and held against nothing, whatever names the records give them, so none is read as a module.
///
/// Scenario: compat breaks the `acyclic_siblings` contract `no-client` and nominates one import between two siblings; the record breaks its rule by one pair. The members are a pair of units whose names open with `app-2`, which no module's name holds; and a pair of files.
///
/// Expected behavior:
/// - each says how many pairs the records find and how many compat names, 1 and 1;
/// - each is `equal`, with no breach compared, and exits `0`.
#[test]
fn a_contract_about_cycles_is_compared_by_its_verdict_and_its_pairs_are_counted() {
    let members = [
        (
            "units",
            siblings("broken", &[["app.a.b", "app.a.c"]]),
            ["app-2/a/b", "app-2/a/c"],
        ),
        (
            "files",
            siblings("broken", &[["app.web", "app.store"]]),
            ["app/store.py", "app/web.py"],
        ),
    ];

    for (member, answer, pair) in members {
        let ran = folded(&compat(&[answer]), &broken_between(pair), &migrated());

        assert_eq!(
            (ran.out.get(1..), ran.exit),
            (
                Some(
                    &[
                        "cycles of no-client: 1 pairs found by the records and 1 named by the oracle; its verdict alone is compared.".to_owned(),
                        "equal: 1 commits and 1 rules compared, 0 breaches of the oracle against 0 findings of the records; 0 commits of the oracle and 0 of the records stand in one side alone.".to_owned(),
                    ][..]
                ),
                0
            ),
            "{member}: {ran:?}"
        );
    }
}

/// A contract about cycles that one side alone breaks is unexplained, and exits `1`.
///
/// Scenario: the members are compat breaking the `acyclic_siblings` contract `no-client`, every rule of the record kept; and compat keeping it, the record broken by a pair of units.
///
/// Expected behavior:
/// - each counts the one pair on the side that finds it, and names the two verdicts;
/// - each ends `unexplained`, and exits `1`.
#[test]
fn a_contract_about_cycles_that_one_side_alone_breaks_is_unexplained() {
    let members = [
        (
            siblings("broken", &[["app.a.b", "app.a.c"]]),
            record(&KEPT, &[], &[]),
            "cycles of no-client: 0 pairs found by the records and 1 named by the oracle; its verdict alone is compared.",
            "the oracle's verdict is `broken` and the records' `kept`",
        ),
        (
            siblings("kept", &[]),
            broken_between(["app-2/a/b", "app-2/a/c"]),
            "cycles of no-client: 1 pairs found by the records and 0 named by the oracle; its verdict alone is compared.",
            "the oracle's verdict is `kept` and the records' `broken`",
        ),
    ];

    for (answer, records, counted, differs) in members {
        let ran = folded(&compat(&[answer]), &records, &migrated());

        assert!(ran.out.iter().any(|line| line == counted), "{ran:?}");
        assert!(
            ran.out
                .iter()
                .any(|line| line.starts_with("unexplained: c1 no-client: ")
                    && line.contains(differs)),
            "{ran:?}"
        );
        assert_eq!(ran.exit, 1, "{ran:?}");
    }
}

/// Only its type says that a contract is about cycles: a pair of any other is compared, and a name in it that is no module's is refused.
///
/// Scenario: compat breaks `no-client`, a `layers` contract, and the record is broken by a pair of units whose names open with `app-2`. The members are compat naming a pair, and compat naming none, as for a child that is no layer.
///
/// Expected behavior:
/// - each names the unit on standard error, prints nothing on standard output, and exits `2`.
#[test]
fn a_name_that_is_no_module_is_refused_of_a_contract_that_is_not_about_cycles() {
    let layers = |pairs: &[[&str; 2]]| {
        contract("no-client", "broken", pairs)
            .replace(r#""type":"forbidden""#, r#""type":"layers""#)
    };
    let members = [
        ("a pair", layers(&[["app.a.b", "app.a.c"]])),
        ("no pair", layers(&[])),
    ];

    for (member, answer) in members {
        let records = broken_between(["app-2/a/b", "app-2/a/c"]);

        let ran = folded(&compat(&[answer]), &records, &migrated());

        assert_eq!((ran.out.len(), ran.exit), (0, 2), "{member}: {ran:?}");
        assert!(
            ran.err
                .iter()
                .any(|line| line
                    .contains("The record names `app-2/a/b`, which is not read as a module")),
            "{member}: {ran:?}"
        );
    }
}

/// A contract about cycles that compat keeps and names a cycle of is refused by compat's reader, as a kept contract with a pair is.
///
/// Scenario: compat keeps the `acyclic_siblings` contract `no-client`, and nominates an import.
///
/// Expected behavior:
/// - standard error says so of the line, nothing is on standard output, and the exit is `2`.
#[test]
fn a_kept_contract_that_names_a_cycle_is_refused() {
    let answer = siblings("kept", &[["app.a.b", "app.a.c"]]);

    let ran = folded(&compat(&[answer]), &record(&KEPT, &[], &[]), &migrated());

    let expected = vec![
        "error: `compat.jsonl`, line 2: A contract is kept, and its result names a cycle."
            .to_owned(),
    ];
    assert_eq!((ran.out.len(), ran.err, ran.exit), (0, expected, 2));
}
