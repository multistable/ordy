// SPDX-License-Identifier: MIT OR Apache-2.0
//! A bounded part of a record: what its counts hold of the items that it names (2.2 of `docs/spec/record.md`), and what a record holds together where a part names fewer than it counts (section 6 there).

use serde_json::{Value, json};

use super::example::planted;
use super::expected::PART;
use super::schema::validator;
use crate::{Record, RecordError, Shown};

/// The id of the example's broken rule.
const LEDGER: &str = "billing/ledger-stays-pure";

/// Sets the total of the part `part` of a record's JSON to `total`, and says whether it is truncated.
fn count(value: &mut Value, part: &str, total: u64) {
    value[part]["truncated"] = json!(Some(total) > value[part]["count"].as_u64());
    value[part]["total"] = json!(total);
}

/// Gives a record's JSON one owed breach of the rule `code`, named by its `owed` and counted by its `unaccepted`, of the ledger and `billing/old.py`.
fn owed(value: &mut Value, code: &str) {
    let mut owed = value["findings"]["findings"][0].clone();
    owed.as_object_mut().unwrap().remove("cause");
    owed["state"] = json!("owed");
    owed["code"] = json!(code);
    owed["fingerprint"] = json!(["billing/ledger", "billing/old.py"]);
    value["owed"] = json!({ "count": 1, "total": 1, "truncated": false, "findings": [owed] });
    value["unaccepted"] = json!({ "certain": 1, "possible": 0 });
}

/// Gives a record's JSON the owed breach of `owed`, of the rule `code`, taken on by an accept, so that its `unaccepted` counts none.
fn accepted(value: &mut Value, code: &str) {
    owed(value, code);
    let finding = &mut value["owed"]["findings"][0];
    finding["state"] = json!("accepted");
    finding["accept"] =
        json!({ "file": "ordy.toml", "line": 4, "why": "It moves.", "owner": "billing" });
    value["unaccepted"] = json!({ "certain": 0, "possible": 0 });
}

/// Returns the refusal of statement `statement` of section 6 at `name`.
fn unheld(statement: &'static str, name: &str) -> RecordError {
    RecordError::Unheld {
        statement,
        name: name.to_owned(),
    }
}

/// Each bounded part of a record is refused where its counts do not hold of its items, and how many it names is its writer's choice.
///
/// Scenario: the example record is read with one fault at a time planted in its `rules`, its `findings`, its `owed` and its `paid`: a `count` one more than the items, with the total one more too; a `total` one fewer than the count, or, of `owed`, which names none, a negative one; a `truncated` that is turned; and no `total`. Then it is read with 25 paid breaches, all named, which its rule counts.
///
/// Expected behavior:
/// - each of the sixteen is refused at its part, with the form of a bounded part;
/// - the last is read, meets the committed schema, and names the 25.
#[test]
fn a_bounded_part_holds_its_counts_to_its_items_and_names_as_many_as_its_writer_chose() {
    let faults = ["rules", "findings", "owed", "paid"].map(|part| {
        let count = |value: &Value, key: &str| value[part][key].as_i64().unwrap();
        [
            planted(|value| {
                for key in ["count", "total"] {
                    value[part][key] = json!(count(value, key) + 1);
                }
            }),
            planted(|value| value[part]["total"] = json!(count(value, "count") - 1)),
            planted(|value| value[part]["truncated"] = json!(true)),
            planted(|value| {
                value[part].as_object_mut().unwrap().remove("total");
            }),
        ]
        .map(|line| (part, line))
    });
    let many = planted(|value| {
        let paid = (0..25).map(|place| {
            json!({ "code": LEDGER, "fingerprint": ["billing/ledger", format!("billing/{place}.py")] })
        });
        let paid: Vec<Value> = paid.collect();
        value["paid"] = json!({ "count": 25, "total": 25, "truncated": false, "paid": paid });
        value["rules"]["rules"][0]["paid"]["certain"] = json!(25);
    });

    for (part, line) in faults.into_iter().flatten() {
        let refused = RecordError::Field {
            field: part,
            expected: PART,
        };
        assert_eq!(Record::read(&line), Err(refused), "{line}");
    }
    let read = Record::read(&many).unwrap();
    let named = read
        .paid
        .as_ref()
        .map(|paid| (paid.count(), paid.truncated()));
    assert_eq!(named, Some((25, false)));
    assert!(validator().is_valid(&serde_json::from_str(&many).unwrap()));
}

/// A part that counts more than it names is never given a smaller total than its items, and gives its items back as it was given them.
///
/// Scenario: a part that counts 3 is made of the items 5 and 4; then one that counts 1 is made of the same two.
///
/// Expected behavior:
/// - the first counts 3, names 2 and is truncated;
/// - the second counts the 2 that it names, and is not.
#[test]
fn a_part_counts_no_fewer_than_it_names() {
    let (more, fewer) = (Shown::naming(3, vec![5, 4]), Shown::naming(1, vec![5, 4]));

    let said = [&more, &fewer].map(|part| (part.count(), part.total(), part.truncated()));
    assert_eq!(said, [(2, 3, true), (2, 2, false)]);
    assert_eq!(more.items(), [5, 4]);
}

/// A record whose parts name fewer than they count holds section 6 of what it names and of what it counts.
///
/// Scenario: the example record is read changed in turn. Read: its rule with 40 new breaches, `findings` naming one of them; the same, `findings` naming none; with neither base nor counts, `findings` counting 40 and naming one, and its kept rule broken; its rules counted 30, of which it names two, its totals past their counts; that one with an owed finding of a rule that it does not name; and that one with the finding accepted, as 6.2 excuses every finding of `owed` where `rules` names fewer than it counts, whatever its state.
///
/// Expected behavior:
/// - each of the six is read.
#[test]
fn a_record_that_names_fewer_than_it_counts_is_read() {
    let forty = |value: &mut Value| {
        value["rules"]["rules"][0]["new"]["certain"] = json!(40);
        count(value, "findings", 40);
    };
    let none_named = |value: &mut Value| {
        value["findings"]["findings"] = json!([]);
        value["findings"]["count"] = json!(0);
        forty(value);
    };
    let unbased = |value: &mut Value| {
        for key in ["base", "owed", "unaccepted", "paid"] {
            value.as_object_mut().unwrap().remove(key);
        }
        for at in 0..2 {
            let rule = value["rules"]["rules"][at].as_object_mut().unwrap();
            for key in ["new", "owed", "paid"] {
                rule.remove(key);
            }
        }
        let finding = value["findings"]["findings"][0].as_object_mut().unwrap();
        finding.remove("cause");
        value["rules"]["rules"][1]["verdict"] = json!("broken");
        count(value, "findings", 40);
    };
    let many_rules = |value: &mut Value| {
        count(value, "rules", 30);
        count(value, "findings", 9);
        count(value, "paid", 7);
    };
    let elsewhere = |value: &mut Value| {
        many_rules(value);
        owed(value, "billing/elsewhere");
    };
    let accepted_elsewhere = |value: &mut Value| {
        many_rules(value);
        accepted(value, "billing/elsewhere");
    };

    let lines = [
        planted(forty),
        planted(none_named),
        planted(unbased),
        planted(many_rules),
        planted(elsewhere),
        planted(accepted_elsewhere),
    ];

    for line in lines {
        let read = Record::read(&line);
        assert!(read.is_ok(), "{read:?} of {line}");
    }
}

/// A record whose parts name fewer than they count is refused where what it names refutes what it counts.
///
/// Scenario: the example record is read with one fault at a time: a new finding of a rule that `rules`, truncated, does not name, and an owed one and an accepted one of a rule that `rules`, whole, does not (6.2); a possibly broken rule that counts a certain breach that is not named, a kept rule that counts one, and a broken rule with no breach named or counted while `findings` is truncated (6.3); a rule that counts fewer new breaches than `findings`, truncated, names of it; `findings` that counts more than the rules do, with every rule named; and `findings`, `owed` and `paid` each counting fewer than the named rules do, with `rules` truncated (6.7).
///
/// Expected behavior:
/// - each of the eleven is refused with its statement, and the finding's code, the rule's id or the part's name.
#[test]
fn a_record_whose_named_items_refute_its_counts_is_refused() {
    let (cycles, elsewhere) = ("billing/no-cycles", "billing/elsewhere");
    let lines = [
        (
            planted(|value| {
                count(value, "rules", 30);
                value["findings"]["findings"][0]["code"] = json!(elsewhere);
            }),
            unheld("6.2", elsewhere),
        ),
        (
            planted(|value| owed(value, elsewhere)),
            unheld("6.2", elsewhere),
        ),
        (
            planted(|value| accepted(value, elsewhere)),
            unheld("6.2", elsewhere),
        ),
        (
            planted(|value| {
                count(value, "findings", 2);
                value["rules"]["rules"][1]["verdict"] = json!("possibly_broken");
                value["rules"]["rules"][1]["new"] = json!({ "certain": 1, "possible": 1 });
            }),
            unheld("6.3", cycles),
        ),
        (
            planted(|value| {
                count(value, "findings", 2);
                value["rules"]["rules"][1]["new"]["certain"] = json!(1);
            }),
            unheld("6.3", cycles),
        ),
        (
            planted(|value| {
                count(value, "findings", 2);
                value["rules"]["rules"][1]["verdict"] = json!("broken");
            }),
            unheld("6.3", cycles),
        ),
        (
            planted(|value| {
                count(value, "findings", 2);
                value["rules"]["rules"][0]["new"] = json!({ "certain": 0, "possible": 2 });
            }),
            unheld("6.7", LEDGER),
        ),
        (
            planted(|value| count(value, "findings", 2)),
            unheld("6.7", "findings"),
        ),
        (
            planted(|value| {
                count(value, "rules", 30);
                count(value, "findings", 2);
                value["rules"]["rules"][0]["new"]["certain"] = json!(3);
            }),
            unheld("6.7", "findings"),
        ),
        (
            planted(|value| {
                count(value, "rules", 30);
                owed(value, LEDGER);
                count(value, "owed", 2);
                value["rules"]["rules"][0]["owed"]["certain"] = json!(3);
            }),
            unheld("6.7", "owed"),
        ),
        (
            planted(|value| {
                count(value, "rules", 30);
                value["rules"]["rules"][0]["paid"]["certain"] = json!(2);
            }),
            unheld("6.7", "paid"),
        ),
    ];

    for (line, refused) in lines {
        assert_eq!(Record::read(&line), Err(refused), "{line}");
    }
}

/// A rule that counts more breaches than a part that names every one names of it is refused at the rule, before the part's total is weighed.
///
/// Scenario: the example record, whose `findings` names its one new breach and counts one, is read with its ledger rule counting two new certain breaches.
///
/// Expected behavior:
/// - the record is refused by 6.7 at the ledger rule.
#[test]
fn a_rule_that_counts_more_than_a_whole_part_names_of_it_is_refused_at_the_rule() {
    let line = planted(|value| value["rules"]["rules"][0]["new"]["certain"] = json!(2));

    let read = Record::read(&line);

    assert_eq!(read, Err(unheld("6.7", LEDGER)));
}
