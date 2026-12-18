// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a record holds together (section 6 of `docs/spec/record.md`): each statement planted unheld in the example record, and refused by its number.

use serde_json::{Value, json};

use super::example::{EXAMPLE, example, planted};
use crate::{Record, RecordError};

/// The id of the example's broken rule.
const LEDGER: &str = "billing/ledger-stays-pure";

/// The id of the example's kept rule.
const CYCLES: &str = "billing/no-cycles";

/// Returns the refusal of statement `statement` of section 6 at `name`.
fn unheld(statement: &'static str, name: &str) -> RecordError {
    RecordError::Unheld {
        statement,
        name: name.to_owned(),
    }
}

/// Returns what sets the key `key` of the rule at `at` of a record to `to`.
fn rule(at: usize, key: &'static str, to: Value) -> impl Fn(&mut Value) {
    move |value: &mut Value| value["rules"]["rules"][at][key] = to.clone()
}

/// Returns what sets the key `key` of a record's first finding to `to`.
fn finding(key: &'static str, to: Value) -> impl Fn(&mut Value) {
    move |value: &mut Value| value["findings"]["findings"][0][key] = to.clone()
}

/// Takes the cause of a record's first finding away.
fn uncaused(value: &mut Value) {
    let finding = value["findings"]["findings"][0].as_object_mut();
    finding.unwrap().remove("cause");
}

/// Returns what the reader gives for each of `faults`, beside the refusal that it states.
fn read(faults: Vec<(String, RecordError)>) -> Vec<(Result<Record, RecordError>, RecordError)> {
    faults
        .into_iter()
        .map(|(line, refused)| (Record::read(&line), refused))
        .collect()
}

/// A record whose rules and findings do not hold together is refused, naming the statement and where it fails, and the example holds them all.
///
/// Scenario: the example record is read as it is, and then with one fault planted at a time: a rule listed twice (6.1); a finding whose code is no rule's, and one whose mode is not its rule's (6.2); a kept rule with a finding, a rule not judged with one, a broken rule whose one finding is possible, a possibly broken rule with no finding and one with a broken finding (6.3); a finding given twice (6.4).
///
/// Expected behavior:
/// - the example is read;
/// - each of the nine is refused with its statement and the rule's id or the finding's code.
#[test]
fn a_record_whose_rules_and_findings_do_not_hold_together_is_refused() {
    let twice = |list: &'static str| {
        move |value: &mut Value| {
            let part = &mut value[list];
            let first = part[list][0].clone();
            part[list].as_array_mut().unwrap().push(first);
            for count in ["count", "total"] {
                part[count] = json!(part[count].as_u64().unwrap() + 1);
            }
        }
    };

    let faults = read(vec![
        (planted(twice("rules")), unheld("6.1", LEDGER)),
        (
            planted(finding("code", json!("billing/elsewhere"))),
            unheld("6.2", "billing/elsewhere"),
        ),
        (
            planted(finding("mode", json!("report"))),
            unheld("6.2", LEDGER),
        ),
        (
            planted(rule(0, "verdict", json!("kept"))),
            unheld("6.3", LEDGER),
        ),
        (
            planted(rule(0, "verdict", json!("not_judged"))),
            unheld("6.3", LEDGER),
        ),
        (
            planted(finding("verdict", json!("possibly_broken"))),
            unheld("6.3", LEDGER),
        ),
        (
            planted(rule(1, "verdict", json!("possibly_broken"))),
            unheld("6.3", CYCLES),
        ),
        (
            planted(rule(0, "verdict", json!("possibly_broken"))),
            unheld("6.3", LEDGER),
        ),
        (planted(twice("findings")), unheld("6.4", LEDGER)),
    ]);

    assert_eq!(Record::read(EXAMPLE), Ok(example()));
    for (read, refused) in faults {
        assert_eq!(read, Err(refused.clone()), "{refused}");
    }
}

/// A record whose base, owed and paid parts, causes and counts do not hold together is refused, naming the statement and where it fails.
///
/// Scenario: the example record is read with one fault planted at a time: an owed finding in a record with no base, an owed finding among `findings`, a base with no `paid`, a rule with no counts beside a base, and an owed part whose finding is new (6.5); a new finding with no cause, one whose cause is out of its chain, one whose cause goes back, and one whose cause names a place twice (6.6); a rule that counts no new breach beside its new finding, and a paid part that counts more than the rules do (6.7); a kept rule that says why it was refused (6.8).
///
/// Expected behavior:
/// - each of the twelve is refused with its statement and the rule's id or the finding's code, or the part's name.
#[test]
fn a_record_whose_parts_against_its_base_do_not_hold_together_is_refused() {
    let removed = |key: &'static str| {
        move |value: &mut Value| {
            value.as_object_mut().unwrap().remove(key);
        }
    };
    let caused = |places: Value| (planted(finding("cause", places)), unheld("6.6", LEDGER));

    let faults = read(vec![
        (
            planted(|value| {
                removed("base")(value);
                value["findings"]["findings"][0]["state"] = json!("owed");
            }),
            unheld("6.5", LEDGER),
        ),
        (
            planted(finding("state", json!("owed"))),
            unheld("6.5", LEDGER),
        ),
        (planted(removed("paid")), unheld("6.5", "base")),
        (
            planted(|value| {
                for key in ["new", "owed", "paid"] {
                    value["rules"]["rules"][1]
                        .as_object_mut()
                        .unwrap()
                        .remove(key);
                }
            }),
            unheld("6.5", CYCLES),
        ),
        (
            planted(|value| {
                let mut finding = value["findings"]["findings"][0].clone();
                finding["fingerprint"] = json!(["billing/ledger", "billing/old.py"]);
                value["owed"] =
                    json!({ "count": 1, "total": 1, "truncated": false, "findings": [finding] });
                value["rules"]["rules"][0]["owed"]["certain"] = json!(1);
            }),
            unheld("6.5", LEDGER),
        ),
        (planted(uncaused), unheld("6.6", LEDGER)),
        caused(json!([1])),
        (
            planted(|value| {
                let hop = value["findings"]["findings"][0]["chain"][0].clone();
                value["findings"]["findings"][0]["chain"]
                    .as_array_mut()
                    .unwrap()
                    .push(hop);
                value["findings"]["findings"][0]["cause"] = json!([1, 0]);
            }),
            unheld("6.6", LEDGER),
        ),
        caused(json!([0, 0])),
        (
            planted(|value| value["rules"]["rules"][0]["new"]["certain"] = json!(0)),
            unheld("6.7", LEDGER),
        ),
        (
            planted(|value| value["rules"]["rules"][0]["paid"]["certain"] = json!(0)),
            unheld("6.7", "paid"),
        ),
        (
            planted(rule(
                1,
                "refused",
                json!("Missing names stand in its subject."),
            )),
            unheld("6.8", CYCLES),
        ),
    ]);

    for (read, refused) in faults {
        assert_eq!(read, Err(refused.clone()), "{refused}");
    }
}

/// An accepted finding stands in `owed` alone, and in no record with no base: one among `findings` is refused.
///
/// Scenario: the example record is read with its new finding made `accepted`, with an accept, in a record with no base, and then beside its base.
///
/// Expected behavior:
/// - each is refused for 6.5, naming the finding's code.
#[test]
fn an_accepted_finding_outside_owed_is_refused() {
    let accepted = |value: &mut Value| {
        let found = &mut value["findings"]["findings"][0];
        found["state"] = json!("accepted");
        found["accept"] =
            json!({"file": "ordy.toml", "line": 4, "why": "It moves.", "owner": "billing"});
    };
    let unbased = |value: &mut Value| {
        value.as_object_mut().unwrap().remove("base");
        accepted(value);
    };

    let faults = read(vec![
        (planted(unbased), unheld("6.5", LEDGER)),
        (planted(accepted), unheld("6.5", LEDGER)),
    ]);

    for (read, refused) in faults {
        assert_eq!(read, Err(refused.clone()), "{refused}");
    }
}
