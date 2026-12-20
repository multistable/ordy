// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a comparison of decisions reads, and what it does not: the store against itself, the fields and orders that 10.7 of the page leaves uncompared, each equal, exit `0`, and a report that no order of the files changes.

use serde_json::json;

use super::given::{base, changed, compared, equal, oracle, outcome, records, store};
use crate::command::Ran;

/// The store compared with itself is equal, and a decision that the records alone make changes no outcome.
///
/// Scenario: the members are two runs: the store on both sides; the store on the oracle's side, and the store with a decision of `b9 c9` beside it on the records'.
///
/// Expected behavior:
/// - the first prints that 4 decisions were compared, each equal, with 3 of the oracle's tests compared;
/// - the second prints the same, with 1 of the records' decisions standing alone;
/// - each exits `0`.
#[test]
fn the_store_against_itself_is_equal_and_a_decision_of_the_records_alone_changes_nothing() {
    let mut more = store();
    more.push(json!({"format_version": 1, "producer": "ordy 0.1.0", "base": base("b9"), "commit": "c9", "changed": [], "decision": "narrowed", "tests": []}));

    let itself = compared(&oracle(&store()), &records(&store()), None);
    let beside = compared(&oracle(&store()), &records(&more), None);

    assert_eq!((itself.out, itself.exit), (vec![equal()], 0));
    assert_eq!(
        (beside.out, beside.exit),
        (vec![outcome("equal", 4, [4, 0, 0], [0, 1], 3)], 0)
    );
}

/// What a comparison does not read changes no outcome: a producer, a test's or a ground's words, a suite, and an order.
///
/// Scenario: the members are four runs, each against the store: the records' `b2 c2` is written by another producer and owes its two tests by `stage`, each saying other words; the records' `b1 c1` decides everything on the ground `unrecorded`, in other words; the records' `b2 c2` lists its changed paths and its tests in the other order; the records' `b2 c2` states a suite of three tests, which the oracle's states none of.
///
/// Expected behavior:
/// - each prints that 4 decisions were compared, each equal;
/// - each exits `0`.
#[test]
fn what_a_comparison_does_not_read_changes_no_outcome() {
    let words = changed(1, |decision| {
        decision["producer"] = json!("ordy 0.1.0");
        for test in decision["tests"].as_array_mut().unwrap() {
            test["by"] = json!("stage");
            test["says"] = json!("Other words.");
        }
    });
    let grounds = changed(0, |decision| {
        decision["grounds"] = json!([{"by": "unrecorded", "says": "No recording was given."}]);
    });
    let order = changed(1, |decision| {
        decision["changed"].as_array_mut().unwrap().reverse();
        decision["tests"].as_array_mut().unwrap().reverse();
    });
    let suite = changed(1, |decision| {
        decision["suite"] = json!(["tests/test_a.py", "tests/test_b.py", "tests/test_c.py"]);
    });

    for (member, records) in [words, grounds, order, suite].iter().enumerate() {
        let ran = compared(&oracle(&store()), &self::records(records), None);
        assert_eq!((ran.out, ran.exit), (vec![equal()], 0), "member {member}");
    }
}

/// The report is the same, line for line, whatever order the oracle's lines come in, and lists a decision's tests in the order of their paths.
///
/// Scenario: both sides are the store whose `b3 c3` also names `tests/test_a.py` among its changed paths; the records' `b2 c2` owes no test, so it lacks `tests/test_a.py` and `tests/test_b.py`, and their `b3 c3` owes both beside `tests/test_c.py`, each explained at `b3 c3`. The run is made with the oracle's lines in the store's order, where `tests/test_b.py` is named before `tests/test_a.py`, then in the reverse order, where `tests/test_a.py` is named first.
///
/// Expected behavior:
/// - the two runs print the same lines, byte for byte, and exit alike;
/// - each says that the oracle owes `tests/test_a.py` and then `tests/test_b.py` at `b2 c2` and the records do not, then that both are explained at `b3 c3`, in the same order, then that 2 decisions are equal, 1 an explained superset and 1 unexplained;
/// - each exits `1`.
#[test]
fn the_report_is_the_same_whatever_the_order_of_the_oracle_s_lines() {
    let mut both = changed(2, |decision| {
        decision["changed"]
            .as_array_mut()
            .unwrap()
            .push(json!("tests/test_a.py"));
    });
    let mut planted = both.clone();
    planted[1]["tests"] = json!([]);
    for path in ["tests/test_b.py", "tests/test_a.py"] {
        planted[2]["tests"]
            .as_array_mut()
            .unwrap()
            .push(json!({"path": path, "by": "stage", "says": "A stage adds it."}));
    }
    let explained = [
        json!({"base": "b3", "commit": "c3", "test": "tests/test_b.py", "reason": "Two."}),
        json!({"base": "b3", "commit": "c3", "test": "tests/test_a.py", "reason": "One."}),
    ];

    let in_order = compared(&oracle(&both), &records(&planted), Some(&explained));
    both.reverse();
    let reversed = compared(&oracle(&both), &records(&planted), Some(&explained));

    let said = |ran: &Ran| (ran.out.join("\n"), ran.err.join("\n"), ran.exit);
    assert_eq!(said(&in_order), said(&reversed));
    assert_eq!(
        (in_order.out, in_order.exit),
        (
            vec![
                "unexplained: b2 c2: the oracle owes the test `tests/test_a.py`, and the records do not.".to_owned(),
                "unexplained: b2 c2: the oracle owes the test `tests/test_b.py`, and the records do not.".to_owned(),
                "explained: b3 c3 `tests/test_a.py`: One.".to_owned(),
                "explained: b3 c3 `tests/test_b.py`: Two.".to_owned(),
                outcome("unexplained", 4, [2, 1, 1], [0, 0], 3),
            ],
            1
        )
    );
}
