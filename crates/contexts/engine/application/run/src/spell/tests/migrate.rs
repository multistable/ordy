// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling of a migration: what each file declares, counted from its document, the contracts not migrated before the others, each cause by its word, and each refusal by its reason.

use compat::{Cause, Ignores, Left, Migrated as Contract, Migration, State, Written};
use declarations::{Entry, Table, Value};

use super::AT;
use crate::Because;
use crate::check::Unjudged;
use crate::compatible::Unchecked;
use crate::engine::{Asked, InMemory};
use crate::migrated::{How, Migrated, Text, Unmigrated};
use crate::spell::migrate::migrate;

/// Returns a document that lists, under each key of `counts`, as many empty tables as it says, beside the key `format_version`.
fn document(counts: &[(&str, usize)]) -> Table {
    let empty = || {
        Value::Table(Table {
            line: 1,
            entries: Vec::new(),
        })
    };
    let entry = |key: &str, value: Value| Entry {
        key: key.to_owned(),
        line: 1,
        value,
    };
    let lists = counts.iter().map(|(key, count)| {
        let items = (0..*count).map(|_| (1, empty())).collect();
        entry(key, Value::List(items))
    });
    Table {
        line: 1,
        entries: std::iter::once(entry("format_version", Value::Whole(0)))
            .chain(lists)
            .collect(),
    }
}

/// Returns the contract `id`, as it became, its rules in `files`.
fn contract(id: &str, state: State, files: &[&str]) -> Contract {
    Contract {
        id: id.to_owned(),
        kind: "forbidden".to_owned(),
        state,
        rules: Vec::new(),
        files: files.iter().map(|file| (*file).to_owned()).collect(),
        units: Vec::new(),
    }
}

/// Returns the migration of two contracts: a configuration at the top that was followed, which declares two units, one acyclic rule and one exception, and a local file made, of three forbids and two accepts; the contract `one`, migrated into both, and then `two`, not; and one thing left of each cause, the third with its line and the fourth with its module.
fn migrated() -> Migrated {
    let written = |file: &str, counts: &[(&str, usize)]| Written {
        file: file.to_owned(),
        document: document(counts),
    };
    let text = |file: &str, how: How| Text {
        file: file.to_owned(),
        how,
        text: file.to_owned(),
    };
    let causes = [
        Cause::NotMigrated,
        Cause::MasksNoBreach,
        Cause::MatchesNoImport,
        Cause::Expanded,
        Cause::OneKind,
        Cause::OptionalAbsent,
        Cause::ForbidsNothing,
        Cause::UnseenModule,
        Cause::MatchesNoModule,
        Cause::EmptyGeneration,
        Cause::TestsNotJudged,
        Cause::LeftOut,
    ];
    let left = causes.iter().enumerate().map(|(at, cause)| Left {
        cause: *cause,
        contract: "one".to_owned(),
        what: "what".to_owned(),
        module: (at == 3).then(|| "app.a".to_owned()),
        line: (at == 2).then_some(7),
    });
    let texts = vec![
        text(
            "pyproject.toml",
            How::Appended {
                held: String::new(),
            },
        ),
        text("app/ordy.toml", How::Created),
    ];
    Migrated {
        file: ".importlinter".to_owned(),
        migration: Migration {
            files: vec![
                written(
                    "ordy.toml",
                    &[("units", 2), ("acyclic", 1), ("exceptions", 1)],
                ),
                written("app/ordy.toml", &[("forbid", 3), ("accept", 2)]),
            ],
            contracts: vec![
                contract("one", State::Migrated, &["ordy.toml", "app/ordy.toml"]),
                contract("two", State::NotMigrated("why".to_owned()), &[]),
            ],
            left: left.collect(),
            ignores: Ignores::default(),
            universe: "//app".to_owned(),
            when: "loaded".to_owned(),
        },
        texts,
    }
}

/// A migration is spelled with what each file declares, the contracts not migrated first, and each thing left by its cause's word.
///
/// Scenario: an engine answers the current folder with the migration of [`migrated`].
///
/// Expected behavior:
/// - the first file is `appended`, with two units, one rule, one exception and no accept, and the second `created`, with three rules and two accepts;
/// - `two` stands before `one`, though the file has it after, and `one` names both files, the top's as the file that holds the configuration;
/// - the eleven causes are spelled as the schema spells them, in order, each counted once, the line and the module only of the one that has each;
/// - the texts to write are the engine's.
#[test]
fn a_migration_is_spelled_by_what_its_files_declare() {
    let migrated = migrated();
    let texts = migrated.texts.clone();
    let engine = InMemory::new().with_migration(".", None, Ok(migrated));

    let spelled = migrate(&engine, &Asked::here(), None, AT).ok().unwrap();

    let value = spelled.migration.value();
    assert_eq!(value["producer"], "ordy 1.2.3");
    let files = value["written"]["files"].as_array().unwrap();
    let counted = files.iter().map(|file| {
        ["file", "how", "units", "rules", "exceptions", "accepts"]
            .map(|key| file[key].to_string().trim_matches('"').to_owned())
            .join(" ")
    });
    assert_eq!(
        counted.collect::<Vec<_>>(),
        [
            "pyproject.toml appended 2 1 1 0",
            "app/ordy.toml created 0 3 0 2"
        ]
    );
    let contracts = &value["contracts"]["contracts"];
    assert_eq!(
        (&contracts[0]["id"], &contracts[1]["id"]),
        (&"two".into(), &"one".into())
    );
    let files = contracts[1]["files"].as_array().unwrap();
    assert_eq!(files, &["pyproject.toml", "app/ordy.toml"]);
    let left = value["left"]["left"].as_array().unwrap();
    let causes: Vec<_> = left.iter().map(|left| left["cause"].as_str()).collect();
    let words = [
        "not_migrated",
        "masks_no_breach",
        "matches_no_import",
        "expanded",
        "one_kind",
        "optional_absent",
        "forbids_nothing",
        "unseen_module",
        "matches_no_module",
        "empty_generation",
        "tests_not_judged",
        "left_out",
    ];
    assert_eq!(causes, words.map(Some));
    let counts = value["causes"].as_object().unwrap();
    assert!(words.iter().all(|word| counts[*word] == 1), "{counts:?}");
    let given = |key: &str| {
        left.iter()
            .filter_map(|left| left.get(key))
            .collect::<Vec<_>>()
    };
    assert_eq!(given("line"), [7]);
    assert_eq!(given("module"), ["app.a"]);
    assert_eq!(spelled.texts, texts);
}

/// A migration refused is spelled by its reason, with the file that stopped it.
///
/// Scenario: an engine answers the current folder with each refusal of a migration in turn.
///
/// Expected behavior:
/// - each is the reason that the page gives it, and the details of those of a configuration name its file, its line and its key.
#[test]
fn a_migration_refused_is_spelled_by_its_reason() {
    let file = || "ordy.toml".to_owned();
    let refusals = [
        Unmigrated::AlreadyDeclared {
            file: file(),
            line: 3,
            key: "forbid".to_owned(),
        },
        Unmigrated::OutputExists { file: file() },
        Unmigrated::Unread(Unjudged::TwoConfigurations {
            folder: ".".to_owned(),
        }),
        Unmigrated::Unread(Unjudged::InvalidConfiguration {
            file: file(),
            line: Some(2),
            why: Because::words("why"),
        }),
        Unmigrated::Unread(Unjudged::UnknownKey {
            file: file(),
            key: "rules".to_owned(),
            nearest: "decline".to_owned(),
            line: 4,
        }),
        Unmigrated::Unwritten {
            file: file(),
            why: "why".to_owned(),
        },
        Unmigrated::Unchecked(Unchecked::NoFile {
            folder: ".".to_owned(),
            file: ".importlinter".to_owned(),
        }),
    ];

    let spelled = refusals.map(|refusal| {
        let engine = InMemory::new().with_migration(".", None, Err(refusal));
        let refused = migrate(&engine, &Asked::here(), None, AT).err().unwrap();
        let details = refused.refusal.details().values();
        let details: Vec<String> = details.map(ToString::to_string).collect();
        (refused.refusal.reason().to_owned(), details)
    });

    let reasons: Vec<&str> = spelled.iter().map(|(reason, _)| reason.as_str()).collect();
    assert_eq!(
        reasons,
        [
            "already_declared",
            "output_exists",
            "two_configurations",
            "invalid_configuration",
            "unknown_key",
            "unwritable_output",
            "no_contract_file"
        ]
    );
    assert_eq!(spelled[0].1, [r#""ordy.toml""#, r#""3""#, r#""forbid""#]);
    assert_eq!(spelled[5].1, [r#"".""#, r#""ordy.toml: why""#]);
}
