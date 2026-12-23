// SPDX-License-Identifier: MIT OR Apache-2.0
//! A record's `rule_changes`: what a change did to what the base's rule files declare, written, read back in its order and meeting the schema, and each fault of it refused (2.5 and 6.12 of `docs/spec/record.md`).

use serde_json::{Value, json};

use super::example::example;
use super::schema::validator;
use crate::{Altered, Place, Record, RecordError, RuleChange, RuleChanges, Shown};

/// Returns the rule change that says `says` of `code`, its key `name`, at `line` of `ordy.toml`.
fn change(says: Altered, code: &str, name: Option<&str>, line: u64) -> RuleChange {
    RuleChange {
        says,
        code: code.to_owned(),
        name: name.map(str::to_owned),
        place: Place {
            file: "ordy.toml".to_owned(),
            line,
        },
        message: format!("{} at {line}.", says.name()),
    }
}

/// Returns the example record, whose change removed the rule `billing/no-cycles` at line 9, lowered the `mode` of `billing/ledger` at line 3, declined `ordy/no-missing-import` at line 1 and added an `[[accept]]` of `billing/ledger` at line 12.
fn changed() -> Record {
    let mut record = example();
    let changes = vec![
        change(Altered::Added, "billing/ledger", Some("accept"), 12),
        change(Altered::Changed, "billing/ledger", Some("mode"), 3),
        change(Altered::Removed, "billing/no-cycles", None, 9),
        change(Altered::Declined, "ordy/no-missing-import", None, 1),
    ];
    record.rule_changes = Some(RuleChanges {
        unread: false,
        changes: Shown::of(changes),
    });
    record
}

/// A record's rule changes are written with their word, their code, their key where they have one, their place and their message, read back in their order, and meet the committed schema; one whose base did not read is `unread`, and one of none writes no field.
///
/// Scenario: the record of `changed` is written and read back, its four changes given out of their order; then the example record with `rule_changes` `unread` and no change; then the example record.
///
/// Expected behavior:
/// - the first is read back with its changes in the order of their words, `removed`, `declined`, `changed`, then `added`, whatever their codes; it meets `record.v1`, and its `removed` holds no `name`;
/// - the second is read back `unread`, with no change, and meets `record.v1`;
/// - the third holds no `rule_changes`.
#[test]
fn rule_changes_are_written_read_back_and_meet_the_schema() {
    let record = changed();
    let written = record.value();
    let mut unread = example();
    unread.rule_changes = Some(RuleChanges {
        unread: true,
        changes: Shown::of(Vec::new()),
    });
    let unread_written = unread.value();

    let read = Record::read(&written.to_string()).unwrap();

    let order: Vec<(&str, Altered)> = read
        .rule_changes
        .as_ref()
        .unwrap()
        .changes
        .items()
        .iter()
        .map(|change| (change.code.as_str(), change.says))
        .collect();
    assert_eq!(
        order,
        [
            ("billing/no-cycles", Altered::Removed),
            ("ordy/no-missing-import", Altered::Declined),
            ("billing/ledger", Altered::Changed),
            ("billing/ledger", Altered::Added),
        ]
    );
    assert!(validator().is_valid(&written));
    assert_eq!(
        written["rule_changes"]["changes"][2],
        json!({ "says": "removed", "code": "billing/no-cycles", "file": "ordy.toml", "line": 9, "message": "removed at 9." })
    );
    assert_eq!(Record::read(&unread_written.to_string()), Ok(unread));
    assert_eq!(unread_written["rule_changes"]["unread"], json!(true));
    assert!(validator().is_valid(&unread_written));
    assert!(example().value().get("rule_changes").is_none());
}

/// A record whose rule changes do not hold with the page is refused: each field that holds another value at that field, and 6.12 where it stands with no base or counts a change while `unread`.
///
/// Scenario: the record of `changed` is planted with one fault at a time: a `says` that is no word of the four; a change with no `code`, an empty `name`, no `line`, no `message`; an `unread` that is `false`; then with no `base`, nor the counts and the cause that a base gives; and `unread` while it counts its four changes.
///
/// Expected behavior:
/// - each of the first six is refused at its field;
/// - the last two are refused for 6.12.
#[test]
fn rule_changes_that_do_not_hold_are_refused_at_their_field() {
    let read = |plant: &dyn Fn(&mut Value)| {
        let mut record = changed().value();
        plant(&mut record);
        match Record::read(&record.to_string()) {
            Err(RecordError::Field { field, .. }) => field.to_owned(),
            Err(RecordError::Unheld { statement, name }) => format!("{statement} {name}"),
            other => format!("{other:?}"),
        }
    };
    let set = |pointer: &'static str, value: Option<Value>| {
        move |record: &mut Value| {
            let (parent, key) = pointer.rsplit_once('/').unwrap();
            let parent = record.pointer_mut(parent).unwrap().as_object_mut().unwrap();
            match &value {
                Some(value) => drop(parent.insert(key.to_owned(), value.clone())),
                None => drop(parent.remove(key)),
            }
        }
    };

    let baseless = |record: &mut Value| {
        for key in ["base", "owed", "unaccepted", "paid"] {
            record.as_object_mut().unwrap().remove(key);
        }
        for rule in record["rules"]["rules"].as_array_mut().unwrap() {
            for key in ["new", "owed", "paid"] {
                rule.as_object_mut().unwrap().remove(key);
            }
        }
        let finding = record["findings"]["findings"][0].as_object_mut().unwrap();
        finding.remove("cause");
    };

    let refused = [
        read(&set(
            "/rule_changes/changes/0/says",
            Some(json!("loosened")),
        )),
        read(&set("/rule_changes/changes/0/code", None)),
        read(&set("/rule_changes/changes/0/name", Some(json!("")))),
        read(&set("/rule_changes/changes/0/line", None)),
        read(&set("/rule_changes/changes/0/message", None)),
        read(&set("/rule_changes/unread", Some(json!(false)))),
        read(&baseless),
        read(&set("/rule_changes/unread", Some(json!(true)))),
    ];

    assert_eq!(
        refused,
        [
            "rule_changes.changes.says",
            "rule_changes.changes.code",
            "rule_changes.changes.name",
            "rule_changes.changes",
            "rule_changes.changes.message",
            "rule_changes.unread",
            "6.12 rule_changes",
            "6.12 rule_changes.unread",
        ]
    );
}
