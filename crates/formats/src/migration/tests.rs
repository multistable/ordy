// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `rules migrate` returns, as a reader sees it: the files written and how, why only where a contract is not migrated, a line only where the contract file has one, how much was left for each cause, and every result valid against its committed schema.

use serde_json::{Value, json};

use crate::{
    Became, IgnoredImports, MIGRATION_SCHEMA, MigratedContract, Migration, NotWritten,
    NotWrittenCause, Shown, WrittenFile,
};

/// Returns whether `value` meets the committed schema of the result.
fn valid(value: &Value) -> bool {
    let schema: Value = serde_json::from_str(MIGRATION_SCHEMA).unwrap();
    jsonschema::validator_for(&schema).unwrap().is_valid(value)
}

/// Returns a migration that made the configuration at the top and followed a local file, migrated one contract and not another, wrote one exception and two accepts of three ignored imports, and left one module of a pattern written by itself and one ignored import, at a line, that matches nothing.
fn migration() -> Migration {
    Migration {
        producer: "ordy 0.1.0".to_owned(),
        file: ".importlinter".to_owned(),
        universe: "//app".to_owned(),
        when: "mentioned".to_owned(),
        written: Shown::of(vec![
            WrittenFile {
                file: "ordy.toml".to_owned(),
                appended: false,
                units: 1,
                rules: 0,
                exceptions: 0,
                accepts: 0,
            },
            WrittenFile {
                file: "app/ordy.toml".to_owned(),
                appended: true,
                units: 0,
                rules: 1,
                exceptions: 1,
                accepts: 2,
            },
        ]),
        contracts: Shown::of(vec![
            MigratedContract {
                id: "odd".to_owned(),
                kind: "custom".to_owned(),
                became: Became::NotMigrated("no rule reads it".to_owned()),
                rules: Vec::new(),
                files: Vec::new(),
            },
            MigratedContract {
                id: "apart".to_owned(),
                kind: "forbidden".to_owned(),
                became: Became::Migrated,
                rules: vec!["apart".to_owned()],
                files: vec!["ordy.toml".to_owned(), "app/ordy.toml".to_owned()],
            },
        ]),
        ignores: IgnoredImports {
            total: 3,
            exceptions: 1,
            accepts: 2,
            dropped: 1,
            in_root: 0,
        },
        causes: vec![
            (NotWrittenCause::MatchesNoImport, 1),
            (NotWrittenCause::Expanded, 1),
        ],
        left: Shown::of(vec![
            NotWritten {
                cause: NotWrittenCause::Expanded,
                contract: "apart".to_owned(),
                what: "app.*".to_owned(),
                module: Some("app.a".to_owned()),
                line: None,
            },
            NotWritten {
                cause: NotWrittenCause::MatchesNoImport,
                contract: "apart".to_owned(),
                what: "app.x -> app.y".to_owned(),
                module: None,
                line: Some(12),
            },
        ]),
    }
}

/// A result names each file with how it was written, says why only where a contract is not migrated and which line only where one says it, and meets its schema.
///
/// Scenario: the migration of [`migration`].
///
/// Expected behavior:
/// - the first file is `created` and the second `appended`;
/// - only the contract not migrated says why, and it names no file, where the migrated one names each of its two;
/// - only the ignored import that was left has a line, and only the pattern's module is named;
/// - the causes count one of each, under its name;
/// - the result is valid against the committed schema, and a result whose file is `kept` is not.
#[test]
fn a_migration_names_what_it_wrote_and_what_it_left() {
    let value = migration().value();

    let hows: Vec<&Value> = value["written"]["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| &file["how"])
        .collect();
    assert_eq!(hows, [&json!("created"), &json!("appended")]);
    let contracts = value["contracts"]["contracts"].as_array().unwrap();
    let says: Vec<(bool, usize)> = contracts
        .iter()
        .map(|contract| {
            (
                contract.get("why").is_some(),
                contract["files"].as_array().map_or(0, Vec::len),
            )
        })
        .collect();
    assert_eq!(says, [(true, 0), (false, 2)]);
    let lines: Vec<(Option<&Value>, Option<&Value>)> = value["left"]["left"]
        .as_array()
        .unwrap()
        .iter()
        .map(|left| (left.get("module"), left.get("line")))
        .collect();
    assert_eq!(
        lines,
        [(Some(&json!("app.a")), None), (None, Some(&json!(12)))]
    );
    assert_eq!(
        value["causes"],
        json!({ "matches_no_import": 1, "expanded": 1 })
    );
    assert!(valid(&value), "{value:#}");
    let mut kept = value;
    kept["written"]["files"][0]["how"] = json!("kept");
    assert!(!valid(&kept));
}
