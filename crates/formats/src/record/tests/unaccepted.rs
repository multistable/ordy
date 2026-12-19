// SPDX-License-Identifier: MIT OR Apache-2.0
//! A record's `unaccepted`: the owed breaches that no accept takes on, counted past the rules that the record names, read where it stands and refused where it does not hold with what the record names and counts (section 2 and 6.11 of `docs/spec/record.md`).

use serde_json::{Value, json};

use super::example::planted;
use super::schema::validator;
use crate::{Record, RecordError, Split};

/// Gives a record's JSON three owed breaches of its broken rule, all named, the first of which an accept takes on, and so two that none takes on.
fn owing(value: &mut Value) {
    let first = value["findings"]["findings"][0].clone();
    let named = |state: &str, file: &str| {
        let mut owed = first.clone();
        owed.as_object_mut().unwrap().remove("cause");
        owed["state"] = json!(state);
        owed["fingerprint"] = json!(["billing/ledger", file]);
        owed
    };
    let mut accepted = named("accepted", "billing/old0.py");
    accepted["accept"] =
        json!({"file": "ordy.toml", "line": 4, "why": "It moves.", "owner": "billing"});
    let findings = [
        accepted,
        named("owed", "billing/old1.py"),
        named("owed", "billing/old2.py"),
    ];
    value["owed"] = json!({"count": 3, "total": 3, "truncated": false, "findings": findings});
    value["rules"]["rules"][0]["owed"] = json!({"certain": 3, "possible": 0});
    value["rules"]["rules"][0]["accepted"] = json!({"certain": 1, "possible": 0});
    value["unaccepted"] = json!({"certain": 2, "possible": 0});
}

/// Says that a record's `rules` counts 30 rules, of which it names its two.
fn more_rules(value: &mut Value) {
    value["rules"]["total"] = json!(30);
    value["rules"]["truncated"] = json!(true);
}

/// Says that a record's `owed` counts `total` breaches, of which it names its first `named`.
fn owed_of(value: &mut Value, named: usize, total: u64) {
    let part = &mut value["owed"];
    part["findings"].as_array_mut().unwrap().truncate(named);
    part["count"] = json!(named);
    part["total"] = json!(total);
    part["truncated"] = json!(true);
}

/// Returns what sets a record's `unaccepted` to `certain` and `possible`.
fn unaccepted(certain: u64, possible: u64) -> impl Fn(&mut Value) {
    move |value: &mut Value| {
        value["unaccepted"] = json!({"certain": certain, "possible": possible});
    }
}

/// Gives a record's JSON, before its named owed breaches, one of a rule that it does not name, and says that `owed` counts 5 of which it names those 4.
fn elsewhere(value: &mut Value) {
    let mut owed = value["owed"]["findings"][1].clone();
    owed["code"] = json!("billing/elsewhere");
    value["owed"]["findings"]
        .as_array_mut()
        .unwrap()
        .insert(0, owed);
    owed_of(value, 4, 5);
}

/// Returns the record of `owing`, changed by `plant`, written as one line.
fn owing_and(plant: impl FnOnce(&mut Value)) -> String {
    planted(|value| {
        owing(value);
        plant(value);
    })
}

/// A record's count of the owed breaches that no accept takes on is read where it holds, meets the committed schema, and may count more than the rules that the record names.
///
/// Scenario: the record of `owing`, whose rule owes three breaches, one accepted, is read; then the same with no `unaccepted`, as a writer before it wrote; then with 30 rules counted, of which it names two, and `owed` counting 6 breaches and naming its 3, with `unaccepted` counting 4.
///
/// Expected behavior:
/// - the first is read with `unaccepted` of 2 certain breaches and meets `record.v1`;
/// - the second is read with no `unaccepted`;
/// - the third is read with `unaccepted` of 4 certain breaches.
#[test]
fn the_owed_breaches_that_no_accept_takes_on_are_read_where_they_hold() {
    let line = owing_and(|_| ());
    let value: Value = serde_json::from_str(&line).unwrap();
    let unwritten = owing_and(|value| {
        value.as_object_mut().unwrap().remove("unaccepted");
    });
    let past = owing_and(|value| {
        more_rules(value);
        owed_of(value, 3, 6);
        value["unaccepted"] = json!({"certain": 4, "possible": 0});
    });
    let unaccepted = |line: &str| Record::read(line).map(|record| record.unaccepted);

    assert_eq!(
        [unaccepted(&line), unaccepted(&unwritten), unaccepted(&past)],
        [
            Ok(Some(Split {
                certain: 2,
                possible: 0
            })),
            Ok(None),
            Ok(Some(Split {
                certain: 4,
                possible: 0
            }))
        ]
    );
    assert!(validator().is_valid(&value));
}

/// A record whose count of the owed breaches that no accept takes on does not hold with what it names and counts is refused for 6.11, and one that is no pair of whole numbers at its field.
///
/// Scenario: the record of `owing` is read with one fault planted at a time:
/// - its `unaccepted` kept with no base, owed or paid part and no counts;
/// - with every rule named and `owed` naming 2 of its 3 breaches, `unaccepted` counting 1, fewer than the rule's owed breaches less its accepted one;
/// - the same naming only the accepted breach, `unaccepted` counting 3, more than those;
/// - with 30 rules counted and `owed` naming every breach, `unaccepted` counting 3, more than its findings whose state is `owed`;
/// - with 30 rules counted and an owed breach of a rule that it does not name, `owed` counting 5 of which it names 4, `unaccepted` counting 2, fewer than its findings whose state is `owed`;
/// - with 30 rules counted and `owed` counting 3 of which it names only the accepted breach, `unaccepted` counting 1, fewer than the named rule's owed breaches less its accepted one, though no fewer than the findings named whose state is `owed`;
/// - with 30 rules counted and `owed` counting 4 of which it names 3, `unaccepted` counting 5, more than `owed` counts;
/// - `unaccepted` counting 1 certain and 1 possible breach, where both are certain;
/// - and `unaccepted` written `2`, then with no `possible`.
///
/// Expected behavior:
/// - each of the first eight is refused for 6.11 at `unaccepted`;
/// - the last two are refused at the field `unaccepted`.
#[test]
fn an_unaccepted_count_that_does_not_hold_with_what_the_record_counts_is_refused() {
    let unheld = |plant: &dyn Fn(&mut Value)| match Record::read(&owing_and(plant)) {
        Err(RecordError::Unheld { statement, name }) => format!("{statement} {name}"),
        other => format!("{other:?}"),
    };
    let field = |plant: &dyn Fn(&mut Value)| match Record::read(&owing_and(plant)) {
        Err(RecordError::Field { field, .. }) => field.to_owned(),
        other => format!("{other:?}"),
    };

    let said = [
        unheld(&|value| {
            for key in ["base", "owed", "paid"] {
                value.as_object_mut().unwrap().remove(key);
            }
            for rule in value["rules"]["rules"].as_array_mut().unwrap() {
                for key in ["new", "owed", "paid", "accepted"] {
                    rule.as_object_mut().unwrap().remove(key);
                }
            }
            value["findings"]["findings"][0]
                .as_object_mut()
                .unwrap()
                .remove("cause");
        }),
        unheld(&|value| {
            owed_of(value, 2, 3);
            unaccepted(1, 0)(value);
        }),
        unheld(&|value| {
            owed_of(value, 1, 3);
            unaccepted(3, 0)(value);
        }),
        unheld(&|value| {
            more_rules(value);
            unaccepted(3, 0)(value);
        }),
        unheld(&|value| {
            more_rules(value);
            elsewhere(value);
        }),
        unheld(&|value| {
            more_rules(value);
            owed_of(value, 1, 3);
            unaccepted(1, 0)(value);
        }),
        unheld(&|value| {
            more_rules(value);
            owed_of(value, 3, 4);
            unaccepted(3, 2)(value);
        }),
        unheld(&unaccepted(1, 1)),
        field(&|value| value["unaccepted"] = json!(2)),
        field(&|value| {
            value["unaccepted"]
                .as_object_mut()
                .unwrap()
                .remove("possible");
        }),
    ];

    assert_eq!(
        said,
        [
            "6.11 unaccepted",
            "6.11 unaccepted",
            "6.11 unaccepted",
            "6.11 unaccepted",
            "6.11 unaccepted",
            "6.11 unaccepted",
            "6.11 unaccepted",
            "6.11 unaccepted",
            "unaccepted",
            "unaccepted"
        ]
    );
}
