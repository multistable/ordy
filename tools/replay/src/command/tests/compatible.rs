// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command end to end with compat's own answers for its oracle, the records folded by a migration's provenance: each outcome's exit, what the fold reads otherwise than as it stands, and each input that must not read as a pass; in `faults.rs`, what the migration's own output must never give, and the inputs that its readers refuse; and in `cycles.rs`, a contract about cycles.

use super::given::ran;
use crate::command::Ran;

mod cycles;
mod faults;

/// A made-up contract of compat's answers: `no-client`, a `forbidden` contract that `verdict` judges, broken by `pairs`, each with its one direct import.
fn contract(id: &str, verdict: &str, pairs: &[[&str; 2]]) -> String {
    let pairs: Vec<String> = pairs
        .iter()
        .map(|[importer, imported]| {
            format!(
                r#"{{"importer":"{importer}","imported":"{imported}","chains":[["{importer}","{imported}"]]}}"#
            )
        })
        .collect();
    format!(
        r#"{{"id":"{id}","name":"{id}","type":"forbidden","verdict":"{verdict}","ignored":0,"warnings":[],"pairs":[{}],"cycles":[],"undeclared":[]}}"#,
        pairs.join(",")
    )
}

/// Returns compat's answers at `c1`: the header that counts one commit, then the result that holds `contracts`.
fn compat(contracts: &[String]) -> String {
    format!(
        "{{\"commits\":1}}\n{{\"commit\":\"c1\",\"compatible\":{{\"format_version\":0,\"producer\":\"ordy 0.1.0\",\"revision\":{{\"fixed\":{{\"id\":\"c1\"}}}},\"file\":\".importlinter\",\"files\":3,\"dependencies\":2,\"kept\":0,\"broken\":0,\"not_judged\":0,\"contracts\":[{}],\"twice\":[]}}}}\n",
        contracts.join(",")
    )
}

/// Returns the migrations of `c1`: each of `contracts`, its id with the ids of the rules that it was migrated to, or none where it was not.
fn migrations(contracts: &[(&str, Option<&[&str]>)]) -> String {
    let listed: Vec<String> = contracts
        .iter()
        .map(|(id, rules)| match rules {
            Some(rules) => format!(
                r#"{{"id":"{id}","type":"forbidden","state":"migrated","rules":{}}}"#,
                serde_json::json!(rules)
            ),
            None => format!(
                r#"{{"id":"{id}","type":"custom","state":"not_migrated","why":"a custom type"}}"#
            ),
        })
        .collect();
    format!(
        "{{\"commit\":\"c1\",\"migration\":{{\"format_version\":0,\"contracts\":{{\"count\":{n},\"total\":{n},\"truncated\":false,\"contracts\":[{}]}}}}}}\n",
        listed.join(","),
        n = listed.len()
    )
}

/// Returns where the record's rules are declared, but for the default rules, which are declared nowhere: the one table of `app/ordy.toml` that makes them.
fn declared() -> serde_json::Value {
    serde_json::json!({"file": "app/ordy.toml", "line": 1})
}

/// A breach that a record owes: its rule, its verdict, whether an accept takes it on, and its two files.
type Owed<'a> = (&'a str, &'a str, bool, [&'a str; 2]);

/// A finding of the declarations: its word, and the file and line where it is declared.
type Found<'a> = (&'a str, &'a str, u64);

/// Returns the record of `c1` against itself as its base: each of `rules` by its id with its verdict, each of `owed` an owed breach, and each of `found` a finding of the declarations, which refuses the change: `not_exhaustive` of the unit `//app`, any other word of the rule `app/no-client`.
fn record(rules: &[(&str, &str)], owed: &[Owed<'_>], found: &[Found<'_>]) -> String {
    let split = |rule: &str, accepted: bool| {
        let of = |verdict: &str| {
            let of_rule = owed.iter().filter(|(code, said, taken, _)| {
                *code == rule && *said == verdict && (!accepted || *taken)
            });
            of_rule.count()
        };
        serde_json::json!({"certain": of("broken"), "possible": of("possibly_broken")})
    };
    let rules: Vec<serde_json::Value> = rules
        .iter()
        .map(|(id, verdict)| {
            let mut rule = serde_json::json!({
                "id": id, "mode": "hold", "verdict": verdict, "new": {"certain": 0, "possible": 0},
                "owed": split(id, false), "paid": {"certain": 0, "possible": 0},
            });
            if !id.starts_with("ordy/") {
                rule["declared"] = declared();
            }
            if owed.iter().any(|(code, _, taken, _)| code == id && *taken) {
                rule["accepted"] = split(id, true);
            }
            rule
        })
        .collect();
    let owed: Vec<serde_json::Value> = owed
        .iter()
        .map(|(code, verdict, taken, [file, reached])| {
            let mut finding = serde_json::json!({
                "code": code, "mode": "hold", "verdict": verdict,
                "state": if *taken { "accepted" } else { "owed" },
                "message": "A file loads the client.", "span": {"file": file, "line": 1},
                "chain": [{"file": file, "line": 1, "imports": reached, "edge": "certain", "when": "at import", "mechanism": "import statement"}],
                "fingerprint": [file, reached],
            });
            if !code.starts_with("ordy/") {
                finding["declared"] = declared();
            }
            if *taken {
                finding["accept"] = serde_json::json!({"file": "app/ordy.toml", "line": 4, "why": "Debt.", "owner": "shop"});
            }
            finding
        })
        .collect();
    let findings: Vec<serde_json::Value> = found
        .iter()
        .map(|(says, file, line)| {
            let code = if *says == "not_exhaustive" {
                "//app"
            } else {
                "app/no-client"
            };
            serde_json::json!({
                "code": code, "says": says, "name": "//app/extra",
                "file": file, "line": line, "message": "A child is no layer.",
                "fix": "Declare it.", "refuses": true,
            })
        })
        .collect();
    let bounded = |key: &str, items: &[serde_json::Value]| serde_json::json!({"count": items.len(), "total": items.len(), "truncated": false, key: items});
    let mut record = serde_json::json!({
        "format_version": 1, "producer": "ordy 0.1.0", "commit": "c1",
        "refuses": !findings.is_empty(),
        "base": {"asked": "c1", "from": "option", "commits": ["c1"], "shallow": false},
        "configuration": {"file": "ordy.toml"},
        "rules": bounded("rules", &rules), "findings": bounded("findings", &[]),
        "owed": bounded("findings", &owed), "paid": bounded("paid", &[]),
    });
    record["declarations"] = serde_json::json!({
        "files": [{"file": "app/ordy.toml", "rules": ["app/no-client", "app/no-client-of-b"], "grants": 0}],
    });
    if !findings.is_empty() {
        record["declarations"]["findings"] = serde_json::Value::from(findings);
    }
    format!("{record}\n")
}

/// Returns what the command gives for compat's answers `compat`, the records `records` and the migrations `migrations`.
fn folded(compat: &str, records: &str, migrations: &str) -> Ran {
    let files = vec![
        ("compat.jsonl", compat.to_owned()),
        ("folded.jsonl", records.to_owned()),
        ("migrations.jsonl", migrations.to_owned()),
    ];
    ran(
        "verdicts --oracle compatible compat.jsonl folded.jsonl --translation migrations.jsonl",
        &files,
    )
}

/// The migration of `no-client` to two rules, and of `custom` to none.
fn migrated() -> String {
    migrations(&[
        ("no-client", Some(&["app/no-client", "app/no-client-of-b"])),
        ("custom", None),
    ])
}

/// The breach of `app/no-client` that compat finds too.
const BREACH: Owed<'static> = (
    "app/no-client",
    "broken",
    false,
    ["app/a.py", "app/client.py"],
);

/// Records that answer as compat does, folded by the migration, print what the fold counted and `equal`, and exit `0`.
///
/// Scenario: compat breaks `no-client` by one pair and leaves `custom` not judged; the migration writes `no-client` as two rules, one broken by that pair and one kept, and leaves `custom` unmigrated; the record names the two rules and a default rule, broken.
///
/// Expected behavior:
/// - the first line counts 1 rule folded, 1 contract left unmigrated, 1 rule of the records in none;
/// - the second lists `custom` at `c1`, unmigrated, with the oracle's verdict, `not_judged`;
/// - the third is `equal`, 1 rule compared and 1 breach on each side, and the exit is `0`.
#[test]
fn records_folded_that_answer_as_compat_does_print_the_fold_and_equal_and_exit_0() {
    let compat = compat(&[
        contract("no-client", "broken", &[["app.a", "app.client"]]),
        contract("custom", "not_judged", &[]),
    ]);
    let rules = [
        ("app/no-client", "broken"),
        ("app/no-client-of-b", "kept"),
        ("ordy/no-cycle-at-import", "broken"),
    ];
    let owed = [
        BREACH,
        (
            "ordy/no-cycle-at-import",
            "broken",
            false,
            ["app/x.py", "app/y.py"],
        ),
    ];

    let ran = folded(&compat, &record(&rules, &owed, &[]), &migrated());

    assert_eq!(
        ran.out,
        [
            "folded: 1 rules folded from the migration's; 1 left unmigrated, out of the oracle; 1 rules of the records in none, out of the records; 0 possible breaches read as broken; 0 accepted and 0 design breaches read as ignored; 0 rules broken by a child that is no layer.",
            "not migrated: c1 custom: the oracle's verdict is `not_judged`, and it is not compared.",
            "equal: 1 commits and 1 rules compared, 1 breaches of the oracle against 1 findings of the records; 0 commits of the oracle and 0 of the records stand in one side alone.",
        ],
        "{:?}",
        ran.err
    );
    assert_eq!((ran.err.len(), ran.exit), (0, 0));
}

/// A planted difference, a breach that the records lack, is unexplained, and exits `1`.
///
/// Scenario: compat breaks `no-client` by one pair; the records of its two rules are both kept.
///
/// Expected behavior:
/// - standard output names the missing breach, its direct import that no finding proves, and the verdict that differs, then the outcome `unexplained`;
/// - the exit is `1`.
#[test]
fn a_breach_that_the_folded_records_lack_is_unexplained_and_exits_1() {
    let compat = compat(&[contract("no-client", "broken", &[["app.a", "app.client"]])]);
    let rules = [("app/no-client", "kept"), ("app/no-client-of-b", "kept")];

    let ran = folded(&compat, &record(&rules, &[], &[]), &migrated());

    assert_eq!(
        ran.out.get(1..),
        Some(
            &[
                r#"unexplained: c1 no-client: the oracle finds the breach ["app.a","app.client"], and the records do not."#.to_owned(),
                r#"unexplained: c1 no-client: the oracle proves the breach ["app.a","app.client"] by the import ["app.a","app.client"], and no finding of the records has that one import as its chain."#.to_owned(),
                "unexplained: c1 no-client: the oracle's verdict is `broken` and the records' `kept`, and no breach that the records add accounts for it.".to_owned(),
                "unexplained: 1 commits and 1 rules compared, 1 breaches of the oracle against 0 findings of the records; 0 commits of the oracle and 0 of the records stand in one side alone.".to_owned(),
            ][..]
        )
    );
    assert_eq!(ran.exit, 1);
}

/// A contract's verdict is the worst of its rules', and a possible breach is read as broken and counted.
///
/// Scenario: compat breaks `no-client` by one pair; of its two rules, the first is kept and the second possibly broken by that pair.
///
/// Expected behavior:
/// - the fold counts 1 possible breach read as broken;
/// - the comparison is `equal`, and the exit is `0`.
#[test]
fn a_contract_is_as_broken_as_its_worst_rule_and_a_possible_breach_counts_as_broken() {
    let compat = compat(&[contract("no-client", "broken", &[["app.a", "app.client"]])]);
    let rules = [
        ("app/no-client", "kept"),
        ("app/no-client-of-b", "possibly_broken"),
    ];
    let owed = [(
        "app/no-client-of-b",
        "possibly_broken",
        false,
        ["app/a.py", "app/client.py"],
    )];

    let ran = folded(&compat, &record(&rules, &owed, &[]), &migrated());

    assert!(
        ran.out[0].contains("; 1 possible breaches read as broken;"),
        "{:?}",
        ran.out
    );
    assert!(ran.out[1].starts_with("equal: "), "{:?}", ran.out);
    assert_eq!(ran.exit, 0);
}

/// A breach that an accept takes on is read as compat reads an ignored import, counted, and reported with the contract's masks beside the imports that compat's ignored imports leave out.
///
/// Scenario: compat keeps `no-client`, one import left out by its ignored imports; the record's rule is broken by that breach, owed and accepted.
///
/// Expected behavior:
/// - the fold counts 1 accepted breach read as ignored;
/// - the next line reports `no-client`'s masks: 0 imports masked, 1 breach accepted, and 1 import left out by compat;
/// - the comparison is `equal`, 0 findings of the records, and the exit is `0`.
#[test]
fn an_accepted_breach_is_read_as_an_ignored_import_and_counted() {
    let ignoring = contract("no-client", "kept", &[]).replace(r#""ignored":0"#, r#""ignored":1"#);
    let compat = compat(&[ignoring]);
    let rules = [("app/no-client", "broken"), ("app/no-client-of-b", "kept")];
    let owed = [(
        "app/no-client",
        "broken",
        true,
        ["app/a.py", "app/client.py"],
    )];

    let ran = folded(&compat, &record(&rules, &owed, &[]), &migrated());

    assert!(
        ran.out[0].contains("; 1 accepted and 0 design breaches read as ignored;"),
        "{:?}",
        ran.out
    );
    assert_eq!(
        ran.out[1],
        "masks of no-client: 0 imports masked and 1 breaches accepted by the records; 1 imports left out by the oracle's ignored imports."
    );
    assert!(
        ran.out[2].starts_with(
            "equal: 1 commits and 1 rules compared, 0 breaches of the oracle against 0 findings"
        ),
        "{:?}",
        ran.out
    );
    assert_eq!(ran.exit, 0);
}

/// A forbid of an external package compares: its name, `ext:` and a dotted name, is read as that name's first part, as compat names the package (8.10 of the record page).
///
/// Scenario: compat breaks `no-client` by the pair `app.a` and `kubernetes`, with its direct import; the record owes the breach of `app/no-client` whose one hop imports `ext:kubernetes.client`, its fingerprint naming `kubernetes`.
///
/// Expected behavior:
/// - the comparison is `equal`, 1 breach on each side, and the exit is `0`.
#[test]
fn a_forbidden_external_package_is_read_as_its_first_part_and_compares() {
    let compat = compat(&[contract("no-client", "broken", &[["app.a", "kubernetes"]])]);
    let rules = [("app/no-client", "broken"), ("app/no-client-of-b", "kept")];
    let owed = [(
        "app/no-client",
        "broken",
        false,
        ["app/a.py", "ext:kubernetes.client"],
    )];
    let written = record(&rules, &owed, &[]);
    let fingerprint = r#""fingerprint":["app/a.py","ext:kubernetes.client"]"#;
    assert_eq!(written.matches(fingerprint).count(), 1);
    let records = written.replace(fingerprint, r#""fingerprint":["app/a.py","kubernetes"]"#);

    let ran = folded(&compat, &records, &migrated());

    assert_eq!(
        (ran.out.get(1).map(String::as_str), ran.exit),
        (
            Some(
                "equal: 1 commits and 1 rules compared, 1 breaches of the oracle against 1 findings of the records; 0 commits of the oracle and 0 of the records stand in one side alone."
            ),
            0
        ),
        "{:?}",
        ran.err
    );
}

/// A child of an exhaustive unit that is no layer breaks the contract whose rules the unit declares, and a breach unaccepted beside an accepted one keeps it broken.
///
/// Scenario: compat breaks `no-client` with no pair, for a child that no layer declares; the declarations of the record find that child where both rules are declared, and every rule is kept.
///
/// Expected behavior:
/// - the fold counts 1 rule broken by a child that is no layer;
/// - the comparison is `equal`, and the exit is `0`; with the finding left out, it is unexplained, and the exit is `1`.
#[test]
fn a_child_that_is_no_layer_breaks_the_contract_that_its_unit_declares() {
    let compat = compat(&[contract("no-client", "broken", &[])]);
    let rules = [("app/no-client", "kept"), ("app/no-client-of-b", "kept")];

    let found = folded(
        &compat,
        &record(&rules, &[], &[("not_exhaustive", "app/ordy.toml", 1)]),
        &migrated(),
    );
    let lacking = folded(&compat, &record(&rules, &[], &[]), &migrated());

    let counted = found
        .out
        .first()
        .is_some_and(|line| line.ends_with("; 1 rules broken by a child that is no layer."));
    let equal = found
        .out
        .get(1)
        .is_some_and(|line| line.starts_with("equal: "));
    assert_eq!((counted, equal, found.exit), (true, true, 0), "{found:?}");
    assert_eq!(lacking.exit, 1, "{:?}", lacking.out);
}

/// No empty, reversed or cut input reads as a pass: each is a failed comparer, and exits `2`.
///
/// Scenario: the members are compat's answers empty; the records given for compat's answers and compat's for the records; the migrations given for the records; a header that counts two commits beside one; and records that name every rule but one that the migration writes.
///
/// Expected behavior:
/// - each prints one line or more on standard error, nothing on standard output, and exits `2`.
#[test]
fn no_empty_reversed_or_cut_input_reads_as_a_pass() {
    let compat = compat(&[contract("no-client", "kept", &[])]);
    let whole = record(
        &[("app/no-client", "kept"), ("app/no-client-of-b", "kept")],
        &[],
        &[],
    );
    let short = record(&[("app/no-client", "kept")], &[], &[]);
    let members = [
        ("empty", folded("", &whole, &migrated())),
        ("reversed", folded(&whole, &compat, &migrated())),
        (
            "migrations for records",
            folded(&compat, &migrated(), &migrated()),
        ),
        (
            "cut",
            folded(
                &compat.replacen("\"commits\":1", "\"commits\":2", 1),
                &whole,
                &migrated(),
            ),
        ),
        ("rule unnamed", folded(&compat, &short, &migrated())),
    ];

    for (member, ran) in members {
        assert_eq!(
            (ran.out.len(), ran.err.is_empty(), ran.exit),
            (0, false, 2),
            "{member}: {ran:?}"
        );
    }
}

/// A side that crashed at a commit is a failed comparer, and exits `2`: compat refused, the migration refused, or no record of the migration's rules.
///
/// Scenario: the members are compat's answers refused at `c1`; the migration refused at `c1`; and no record at `c1` beside its migration.
///
/// Expected behavior:
/// - each prints on standard error a line that names the side's failure at `c1`, nothing on standard output, and exits `2`.
#[test]
fn a_side_that_crashed_at_a_commit_is_a_failed_comparer() {
    let compat_ok = compat(&[contract("no-client", "kept", &[])]);
    let refused = "{\"commits\":1}\n{\"commit\":\"c1\",\"refused\":\"invalid_contract_file\"}\n";
    let whole = record(
        &[("app/no-client", "kept"), ("app/no-client-of-b", "kept")],
        &[],
        &[],
    );
    let members = [
        (
            "compat",
            folded(refused, &whole, &migrated()),
            "compat refused the check: invalid_contract_file",
        ),
        (
            "migration",
            folded(
                &compat_ok,
                "",
                "{\"commit\":\"c1\",\"refused\":\"invalid_contract_file\"}\n",
            ),
            "the migration was refused: invalid_contract_file",
        ),
        (
            "record",
            folded(&compat_ok, "", &migrated()),
            "the records hold no record of the migration's rules",
        ),
    ];

    for (member, ran, said) in members {
        assert_eq!((ran.out.len(), ran.exit), (0, 2), "{member}: {ran:?}");
        assert!(
            ran.err.iter().any(|line| line.contains(said)),
            "{member}: {ran:?}"
        );
    }
}
