// SPDX-License-Identifier: MIT OR Apache-2.0
//! A check's record: every part that a check writes, written and read back, and the parts that do not hold together refused; a finding's ignored path among them.

use serde_json::{Value, json};

use super::example::{edited, example};
use crate::{
    Bounded, Configuration, Cycles, Files, Finding, IgnoredPath, Lines, Listed, Missing, Possible,
    RECORD_SCHEMA, Record, RecordError, RootSource, Shown, Split, State, Undecided, Unresolved,
    UsedRoot,
};

/// Returns the record of a check with every part: the example's, read over a working tree with the `[tool.ordy]` table of `pyproject.toml`, its broken rule owing 21 breaches, its kept rule leaving 3 missing imports undecided, the head's profile in a few lines, and 7 unresolved calls in 1 file left unchecked.
fn checked() -> Record {
    let mut record = example();
    record.working = true;
    record.configuration = Some(Configuration {
        file: "pyproject.toml".to_owned(),
        table: Some("tool.ordy".to_owned()),
        declined: Vec::new(),
    });
    let owed: Vec<Finding> = (0..21)
        .map(|place| {
            let mut finding = record.findings.items()[0].clone();
            finding.state = State::Owed;
            finding.cause = None;
            finding.fingerprint[1] = format!("billing/old{place:02}.py");
            finding
        })
        .collect();
    record.owed = Some(Shown::of(owed));
    record.unaccepted = Some(Split {
        certain: 21,
        possible: 0,
    });
    edited(&mut record.rules, 0, |rule| {
        if let Some(counts) = rule.counts.as_mut() {
            counts.owed = Split {
                certain: 21,
                possible: 0,
            };
        }
    });
    edited(&mut record.rules, 1, |rule| {
        rule.undecided = Some(Undecided {
            total: 3,
            installed: 2,
            caught: 1,
            in_a_module: 0,
            extension_module: 0,
            no_module_name: 1,
            installers: Shown::of(vec!["billing/__init__.py".to_owned()]),
        });
    });
    record.profile = Some(Lines {
        files: Files {
            source: 24,
            test: 3,
            through_links: 0,
        },
        cycles: Cycles {
            count: 1,
            largest: Some(Listed::of(&[
                "billing/a.py".to_owned(),
                "billing/b.py".to_owned(),
            ])),
            possible: Possible {
                count: 0,
                largest: None,
            },
        },
        missing: Missing {
            statements: 3,
            names: 2,
        },
        roots: Bounded::of(vec![UsedRoot {
            folder: "src".to_owned(),
            source: RootSource::Stated {
                file: "pyproject.toml".to_owned(),
            },
        }]),
        not_admitted: Listed::of(&["legacy/old.py".to_owned()]),
        capped: Listed::of(&[]),
        environments: Listed::of(&[".venv".to_owned()]),
    });
    record.unresolved = Some(Unresolved { calls: 7, files: 1 });
    record
}

/// A check's record with every part is written in one line that the reader reads back as the same record, and that meets the committed schema.
///
/// Scenario: the record of a check with every part, its owed part naming 20 of its 21 breaches, is written and read back; its line is given to the validator of `record.v1.json`.
///
/// Expected behavior:
/// - the record read is the record written;
/// - the owed part counts 21, names 20 and says that it is truncated;
/// - the line meets the committed schema.
#[test]
fn a_check_s_record_with_every_part_is_written_and_read_back_as_itself() {
    let record = checked();

    let line = record.value().to_string();

    let value: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(Record::read(&line), Ok(record));
    assert_eq!(
        (
            &value["owed"]["count"],
            &value["owed"]["total"],
            &value["owed"]["truncated"]
        ),
        (&json!(20), &json!(21), &json!(true))
    );
    let schema: Value = serde_json::from_str(RECORD_SCHEMA).unwrap();
    assert!(jsonschema::validator_for(&schema).unwrap().is_valid(&value));
}

/// What plants one fault in the line of a check's record.
type Plant<'a> = &'a dyn Fn(&mut Value);

/// A part of a check that does not hold its form is refused by its path.
///
/// Scenario: the line of the check's record is read with one fault at a time: an owed part that names 19 of its 21 breaches and says that it names 20; a base with no `asked`, with `from` `guessed`, with no commit, and with `shallow` a text; a rule that counts its new and owed breaches and not its paid ones; a profile with no `cycles`; `working` written `false`; and unresolved calls in more files than calls, and in no file.
///
/// Expected behavior:
/// - each of the ten is refused at its field, with what the reader expected there.
#[test]
fn a_part_of_a_check_that_does_not_hold_its_form_is_refused_by_its_path() {
    let line = checked().value();
    let planted = |plant: &dyn Fn(&mut Value)| {
        let mut value = line.clone();
        plant(&mut value);
        Record::read(&value.to_string())
    };
    let field = |field: &'static str| {
        move |read: Result<Record, RecordError>| match read {
            Err(RecordError::Field { field: at, .. }) => at == field,
            Ok(_) | Err(_) => false,
        }
    };

    let faults: [(Plant, &str); 10] = [
        (
            &|value| {
                value["owed"]["findings"].as_array_mut().unwrap().pop();
            },
            "owed",
        ),
        (
            &|value| {
                value["base"].as_object_mut().unwrap().remove("asked");
            },
            "base.asked",
        ),
        (
            &|value| value["base"]["from"] = json!("guessed"),
            "base.from",
        ),
        (
            &|value| value["base"]["commits"] = json!([]),
            "base.commits",
        ),
        (
            &|value| value["base"]["shallow"] = json!("no"),
            "base.shallow",
        ),
        (
            &|value| {
                value["rules"]["rules"][0]
                    .as_object_mut()
                    .unwrap()
                    .remove("paid");
            },
            "rules.new",
        ),
        (
            &|value| {
                value["profile"].as_object_mut().unwrap().remove("cycles");
            },
            "profile",
        ),
        (&|value| value["working"] = json!(false), "working"),
        (
            &|value| value["unresolved"] = json!({ "calls": 1, "files": 2 }),
            "unresolved",
        ),
        (
            &|value| value["unresolved"] = json!({ "calls": 7, "files": 0 }),
            "unresolved",
        ),
    ];

    for (plant, at) in faults {
        assert!(field(at)(planted(plant)), "{at}");
    }
}

/// A finding's ignored path is written and read back, meets the committed schema, and is refused where its line is no line.
///
/// Scenario: the example's finding is given the ignored path `billing/version.py`, ignored by line 2 of `billing/.gitignore`; its record is written and read back, its line given to the validator of `record.v1.json`, and read again with the path's line written `0`.
///
/// Expected behavior:
/// - the record read is the record written, and the line holds the path, the file and the line under `ignored_path`;
/// - the line meets the committed schema;
/// - the line whose path's line is `0` is refused at `findings.ignored_path.line`.
#[test]
fn a_finding_s_ignored_path_is_written_read_back_and_refused_where_its_line_is_no_line() {
    let mut record = example();
    edited(&mut record.findings, 0, |finding| {
        finding.ignored_path = Some(IgnoredPath {
            path: "billing/version.py".to_owned(),
            file: "billing/.gitignore".to_owned(),
            line: 2,
        });
    });

    let line = record.value().to_string();

    let mut value: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(Record::read(&line), Ok(record));
    assert_eq!(
        value["findings"]["findings"][0]["ignored_path"],
        json!({ "path": "billing/version.py", "file": "billing/.gitignore", "line": 2 })
    );
    let schema: Value = serde_json::from_str(RECORD_SCHEMA).unwrap();
    assert!(jsonschema::validator_for(&schema).unwrap().is_valid(&value));
    value["findings"]["findings"][0]["ignored_path"]["line"] = json!(0);
    assert!(matches!(
        Record::read(&value.to_string()),
        Err(RecordError::Field { field, .. }) if field == "findings.ignored_path.line"
    ));
}
