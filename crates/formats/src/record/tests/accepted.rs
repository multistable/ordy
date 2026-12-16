// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a record says of exceptions and accepts: a rule's imports masked and its owed breaches accepted, an accepted finding with its accept, the findings of what sets nothing aside where they are written, and what does not hold together refused (sections 3, 4, 6.5, 6.7, 6.9 and 6.10 of `docs/spec/record.md`).

use serde_json::{Value, json};

use super::example::{edited, example};
use super::schema::validator;
use crate::{
    Accept, Configuration, DeclarationFinding, EXCEPTION_MATCHES_NOTHING, Place, Record,
    RecordError, Shown, Split, State,
};

/// Returns the example record whose first rule, declared at line 9 of `ordy.toml`, owes one breach that an accept at line 4 takes on and masks three imports; and an exception at line 2, above the rule, that masks none.
fn accepted() -> Record {
    let mut record = example();
    record.configuration = Some(Configuration {
        file: "ordy.toml".to_owned(),
        table: None,
        declined: Vec::new(),
    });
    let place = |line| Place {
        file: "ordy.toml".to_owned(),
        line,
    };
    let mut owed = record.findings.items()[0].clone();
    owed.state = State::Accepted;
    owed.cause = None;
    owed.declared = Some(place(9));
    owed.fingerprint[1] = "billing/http.py".to_owned();
    owed.accept = Some(Accept {
        file: "ordy.toml".to_owned(),
        line: 4,
        why: "It moves.".to_owned(),
        owner: "billing".to_owned(),
    });
    record.owed = Some(Shown::of(vec![owed]));
    edited(&mut record.findings, 0, |found| {
        found.declared = Some(place(9));
    });
    edited(&mut record.rules, 0, |rule| {
        rule.declared = Some(place(9));
        if let Some(counts) = rule.counts.as_mut() {
            counts.owed = Split {
                certain: 1,
                possible: 0,
            };
        }
        rule.accepted = Some(Split {
            certain: 1,
            possible: 0,
        });
        rule.masked = Some(3);
    });
    record.declarations = vec![DeclarationFinding {
        code: "billing/ledger-stays-pure".to_owned(),
        says: EXCEPTION_MATCHES_NOTHING.to_owned(),
        name: None,
        declared: place(2),
        message: "The exception masks no import.".to_owned(),
        fix: "Take it out.".to_owned(),
        refuses: true,
        related: Vec::new(),
    }];
    record
}

/// A record of accepted breaches and masked imports is written, read back as itself and meets the committed schema; and one that does not hold them together is refused for the statement that it breaks.
///
/// Scenario: the record of `accepted`, whose exception's finding stands above its rule in the configuration's file, is written and read back; then read again with one fault at a time: the accepted finding with no `accept`, an owed finding with one, a rule that accepts two of its one owed breach, the owed part naming its accepted finding as `owed`, and the record's `owed` holding an accepted finding with a cause.
///
/// Expected behavior:
/// - the first is read back as it was and meets `record.v1`, its rule's `accepted` and `masked` and its finding's `accept` written;
/// - the faults are refused for 6.10, 6.10, 6.10, 6.7 and 6.5, in that order.
#[test]
fn accepted_breaches_and_masked_imports_are_written_read_back_and_held_together() {
    let record = accepted();
    let line = record.value().to_string();
    let value: Value = serde_json::from_str(&line).unwrap();
    let refused = |plant: &dyn Fn(&mut Value)| {
        let mut value = value.clone();
        plant(&mut value);
        match Record::read(&value.to_string()) {
            Err(RecordError::Unheld { statement, .. }) => statement,
            other => panic!("{other:?}"),
        }
    };

    assert_eq!(Record::read(&line), Ok(record));
    assert!(validator().is_valid(&value));
    let rule = &value["rules"]["rules"][0];
    assert_eq!(
        (&rule["accepted"], &rule["masked"]),
        (&json!({"certain": 1, "possible": 0}), &json!(3))
    );
    assert_eq!(
        value["owed"]["findings"][0]["accept"],
        json!({"file": "ordy.toml", "line": 4, "why": "It moves.", "owner": "billing"})
    );
    let said = [
        refused(&|value| {
            value["owed"]["findings"][0]
                .as_object_mut()
                .unwrap()
                .remove("accept");
        }),
        refused(&|value| value["owed"]["findings"][0]["state"] = json!("owed")),
        refused(&|value| value["rules"]["rules"][0]["accepted"]["certain"] = json!(2)),
        refused(&|value| {
            value["owed"]["findings"][0]["state"] = json!("owed");
            value["owed"]["findings"][0]
                .as_object_mut()
                .unwrap()
                .remove("accept");
            value["rules"]["rules"][0]["owed"]["certain"] = json!(2);
        }),
        refused(&|value| value["owed"]["findings"][0]["cause"] = json!([0])),
    ];
    assert_eq!(said, ["6.10", "6.10", "6.10", "6.7", "6.5"]);
}

/// A rule's `masked` is read as one whole number that is not negative: an object of marks, a negative number and a text are refused at its field.
///
/// Scenario: the record of `accepted` is read with its rule's `masked` made, one at a time, `{"design": 2, "debt": 1}`, `-1` and `"3"`.
///
/// Expected behavior:
/// - each is refused at the field `rules.masked`.
#[test]
fn a_rule_s_masked_that_is_no_whole_number_is_refused_at_its_field() {
    let value: Value = serde_json::from_str(&accepted().value().to_string()).unwrap();
    let refused = |masked: Value| {
        let mut value = value.clone();
        value["rules"]["rules"][0]["masked"] = masked;
        match Record::read(&value.to_string()) {
            Err(RecordError::Field { field, .. }) => field,
            other => panic!("{other:?}"),
        }
    };

    let said = [
        refused(json!({"design": 2, "debt": 1})),
        refused(json!(-1)),
        refused(json!("3")),
    ];

    assert_eq!(said, ["rules.masked", "rules.masked", "rules.masked"]);
}
