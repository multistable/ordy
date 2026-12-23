// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two options of a contract that import-linter 2.18 renamed, read under either name by the compatible reading, the migration and the normal form that a frozen file is held to, in both forms of a file; and a contract that gives one option under both its names, refused as 2.18 refuses it (2.9 of `docs/spec/compat.md`).

use std::collections::BTreeMap;

use graph::{Graph, Head, InTurn};
use ordy_compat::{
    Given, Migration, Verdict, check_modules, freeze, migrate_modules, normalized, options,
};
use ports::{Tool, Value};

use super::cases::{Listed, built};
use super::frozen::declared;

/// A contract file in the INI form, under the names of 2.15: a contract that `shop.a` never imports `shop.b`, which ignores that import and one that matches none, about which it says nothing.
const INI: &str = "[importlinter]\nroot_package = shop\n\n[importlinter:contract:no-b]\nname = No b\ntype = forbidden\nsource_modules = shop.a\nforbidden_modules = shop.b\nignore_imports =\n    shop.a -> shop.b\n    shop.b -> shop.a\nunmatched_ignore_imports_alerting = none\n";

/// Returns `text` with each of the two options under the name of 2.18.
fn renamed(text: &str) -> String {
    text.replace("ignore_imports", "ignored_imports")
}

/// Returns the graph of the shop, whose `shop.a` imports `shop.b`.
fn shop() -> Listed {
    Listed {
        modules: vec!["shop".to_owned(), "shop.a".to_owned(), "shop.b".to_owned()],
        externals: Vec::new(),
        imports: vec![("shop.a".to_owned(), "shop.b".to_owned())],
    }
}

/// Returns the contract of [`INI`] as a `pyproject.toml`'s table, its two options under `ignores` and `alerting`.
fn table(ignores: &str, alerting: &str) -> Given {
    let list = |texts: &[&str]| {
        Value::List(
            texts
                .iter()
                .map(|text| Value::Text((*text).to_owned()))
                .collect(),
        )
    };
    let text = |text: &str| Value::Text(text.to_owned());
    let contract = Value::Table(BTreeMap::from([
        ("id".to_owned(), text("no-b")),
        ("name".to_owned(), text("No b")),
        ("type".to_owned(), text("forbidden")),
        ("source_modules".to_owned(), list(&["shop.a"])),
        ("forbidden_modules".to_owned(), list(&["shop.b"])),
        (
            ignores.to_owned(),
            list(&["shop.a -> shop.b", "shop.b -> shop.a"]),
        ),
        (alerting.to_owned(), text("none")),
    ]));
    let tool: Tool = BTreeMap::from([
        ("root_package".to_owned(), text("shop")),
        ("contracts".to_owned(), Value::List(vec![contract])),
    ]);
    Given::Toml(Some(tool))
}

/// Returns the verdict, the count of ignored imports and the warnings of each contract of `given`, checked on the shop.
#[expect(
    clippy::unwrap_used,
    reason = "a file that the test writes and that does not read fails the test, as an assertion does"
)]
fn checked(given: &Given) -> Vec<(Verdict, usize, Vec<String>)> {
    let snapshot = built(&shop());
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let read = options(given).unwrap().unwrap();
    let report = check_modules(&graph, &read, &InTurn).unwrap();
    report
        .contracts
        .into_iter()
        .map(|checked| (checked.verdict, checked.ignored, checked.warnings))
        .collect()
}

/// Returns the migration of `given` on the shop.
#[expect(
    clippy::unwrap_used,
    reason = "a file that the test writes and that does not migrate fails the test, as an assertion does"
)]
fn migrated(given: &Given) -> Migration {
    let snapshot = built(&shop());
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    migrate_modules(&graph, given).unwrap()
}

/// A contract's ignored imports and what is done where one matches none are read under the names of 2.15 and 2.18 alike, in either form of the file.
///
/// Scenario: a contract that `shop.a` never imports `shop.b`, which it does, ignoring that import and one that matches none, about which it says nothing; in the INI form and in a `pyproject.toml`, under the names of 2.15, `ignore_imports` and `unmatched_ignore_imports_alerting`, and under those of 2.18, `ignored_imports` and `unmatched_ignored_imports_alerting`.
///
/// Expected behavior:
/// - each of the four is kept, its ignored import leaving out one import, with no warning, as 2.18 keeps it.
#[test]
fn each_renamed_option_is_read_under_either_name_in_either_form() {
    let files = [
        Given::Ini(INI.to_owned()),
        Given::Ini(renamed(INI)),
        table("ignore_imports", "unmatched_ignore_imports_alerting"),
        table("ignored_imports", "unmatched_ignored_imports_alerting"),
    ];

    let verdicts: Vec<_> = files.iter().map(checked).collect();

    let kept = vec![(Verdict::Kept, 1, Vec::new())];
    assert_eq!(verdicts, [kept.clone(), kept.clone(), kept.clone(), kept]);
}

/// A contract that gives one option under both its names is not judged, with 2.18's error for the first such option alone.
///
/// Scenario: the shop's contract with its ignored imports under both names and an `allow_indirect_imports` that does not read, in the INI form; and with its alert under both names, in a `pyproject.toml`.
///
/// Expected behavior:
/// - the first is not judged for `ignore_imports` given beside `ignored_imports`, with no word of the field that does not read;
/// - the second for `unmatched_ignore_imports_alerting` given beside `unmatched_ignored_imports_alerting`.
#[test]
fn a_contract_that_gives_one_option_under_both_names_is_not_judged() {
    let both = INI.replace(
        "unmatched_ignore_imports_alerting",
        "ignored_imports = shop.a -> shop.b\nallow_indirect_imports = maybe\nunmatched_ignore_imports_alerting",
    );
    let mut given = table("ignore_imports", "unmatched_ignore_imports_alerting");
    if let Given::Toml(Some(tool)) = &mut given
        && let Some(Value::List(contracts)) = tool.get_mut("contracts")
        && let Some(Value::Table(contract)) = contracts.first_mut()
    {
        contract.insert(
            "unmatched_ignored_imports_alerting".to_owned(),
            Value::Text("none".to_owned()),
        );
    }

    let ini = checked(&Given::Ini(both));
    let toml = checked(&given);

    let refused = |option: &str, since: &str| {
        vec![(
            Verdict::NotJudged(format!(
                "its options are invalid: {option}: Deprecated; it cannot be used together with '{since}'."
            )),
            0,
            Vec::new(),
        )]
    };
    assert_eq!(ini, refused("ignore_imports", "ignored_imports"));
    assert_eq!(
        toml,
        refused(
            "unmatched_ignore_imports_alerting",
            "unmatched_ignored_imports_alerting"
        )
    );
}

/// A migration reads an ignored import under either name, in either form, and the label above it under the name of 2.18.
///
/// Scenario: the shop's contract migrated in the INI form and in a `pyproject.toml`, under the names of 2.15 and of 2.18; and in the INI form under the name of 2.18 with `# debt: paid later` above its ignored import.
///
/// Expected behavior:
/// - under either name the migration is the same, its ignored import an exception;
/// - with the label, the ignored import becomes an accept.
#[test]
fn a_migration_reads_an_ignored_import_under_either_name() {
    let labelled = renamed(INI).replace(
        "ignored_imports =\n    shop.a",
        "ignored_imports =\n    # debt: paid later\n    shop.a",
    );

    let ini = migrated(&Given::Ini(INI.to_owned()));
    let pyproject = migrated(&table(
        "ignore_imports",
        "unmatched_ignore_imports_alerting",
    ));
    let debt = migrated(&Given::Ini(labelled));

    assert_eq!(migrated(&Given::Ini(renamed(INI))), ini);
    assert_eq!(
        migrated(&table(
            "ignored_imports",
            "unmatched_ignored_imports_alerting"
        )),
        pyproject
    );
    let counted = |migration: &Migration| (migration.ignores.exceptions, migration.ignores.accepts);
    assert_eq!(
        [counted(&ini), counted(&pyproject), counted(&debt)],
        [(1, 0), (1, 0), (0, 1)]
    );
}

/// A file under the names of 2.18 reads in its normal form as under those of 2.15, and a freezing of its migration writes the names of 2.15, which every version reads.
///
/// Scenario: the shop's contract under the names of 2.18 and under those of 2.15; then with its one ignored import that matches and no alert, under the names of 2.18, migrated, read back and frozen on the shop.
///
/// Expected behavior:
/// - the contract reads in its normal form to the same fields under either names, and so does the frozen one as the one that it was frozen from, whose alert is `error`, its default (8.2 of `docs/spec/migrate.md`);
/// - the frozen file gives the ignored import under `ignore_imports`, and no option under a name of 2.18.
#[test]
fn a_file_under_the_new_names_freezes_back_under_the_old() {
    let old = INI
        .replace("    shop.b -> shop.a\n", "")
        .replace("unmatched_ignore_imports_alerting = none\n", "");
    let new = renamed(&old);
    let snapshot = built(&shop());
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let migration = migrate_modules(&graph, &Given::Ini(new.clone())).unwrap();

    let frozen = freeze(&graph, &declared(&migration));

    let fields = |text: &str| {
        normalized(&Given::Ini(text.to_owned()))
            .unwrap()
            .contracts
            .remove(0)
            .fields
    };
    assert_eq!(fields(&renamed(INI)), fields(INI));
    assert_eq!(fields(&frozen.text), fields(&new));
    assert_eq!(fields(&new), fields(&old));
    assert!(
        frozen.text.contains("\nignore_imports =\n"),
        "{}",
        frozen.text
    );
    assert!(!frozen.text.contains("ignored_imports"), "{}", frozen.text);
}
