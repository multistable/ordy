// SPDX-License-Identifier: MIT OR Apache-2.0
//! A decision's `digests`, each changed path at which a working tree's answer read bytes with the SHA-256 of those bytes: written as 64 hexadecimal digits in small letters, read back the same, refused in another spelling, on a path outside `changed` and on a record that is not `working`, and the order in which 9.4 refuses them.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::example::{EXAMPLE, example, planted};
use crate::{DECISION_SCHEMA, Decision, DecisionError};

/// Returns whether `line` meets the committed schema.
fn meets(line: &str) -> bool {
    let schema: Value = serde_json::from_str(DECISION_SCHEMA).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    validator.is_valid(&serde_json::from_str(line).unwrap())
}

/// Returns the example, made of the working tree, with `digests` given as `digests`.
fn working(digests: &Value) -> String {
    planted(EXAMPLE, |value| {
        value["working"] = json!(true);
        value["digests"] = digests.clone();
    })
}

/// Returns the refusal of 9.4 at `name`, where the statement asks `expected`.
fn unheld(name: &str, expected: &'static str) -> DecisionError {
    DecisionError::Unheld {
        name: name.to_owned(),
        expected,
    }
}

/// Digests are written as 64 hexadecimal digits in small letters, read back the same, and meet the schema; a changed path that they leave out, as a removed file, is read.
///
/// Scenario: the example, made of the working tree, holds the digest of `shop/rates.py`, the 32 bytes `0xab`, and none of `uv.lock`; it is written, and the line read back.
///
/// Expected behavior:
/// - the line holds `digests`, which maps `shop/rates.py` to `ab` 32 times and nothing else;
/// - it reads back as the decision, and meets the schema.
#[test]
fn digests_are_written_in_hexadecimal_and_read_back_the_same() {
    let mut decision = example();
    decision.working = true;
    decision.digests = Some(BTreeMap::from([("shop/rates.py".to_owned(), [0xab; 32])]));

    let line = decision.line();

    let written: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(
        written["digests"],
        json!({ "shop/rates.py": "ab".repeat(32) })
    );
    assert_eq!(Decision::read(&line), Ok(decision));
    assert!(meets(&line));
}

/// A digest of another length or spelling, and digests that are no object, are refused at `digests`, as the schema refuses them.
///
/// Scenario: the working example's digest of `shop/rates.py` is given as 63 digits, as 65, as 64 in capital letters, as 64 with a `g` among them, and as a number; then `digests` is given as a list.
///
/// Expected behavior:
/// - each is refused at `digests`, where the reader expects an object that maps paths, each to a SHA-256 as 64 hexadecimal digits in small letters;
/// - none meets the schema.
#[test]
fn a_digest_of_another_length_or_spelling_is_refused() {
    let at = |digest: Value| working(&json!({ "shop/rates.py": digest }));
    let lines = [
        at(json!("a".repeat(63))),
        at(json!("a".repeat(65))),
        at(json!("AB".repeat(32))),
        at(json!(format!("g{}", "a".repeat(63)))),
        at(json!(7)),
        working(&json!(["shop/rates.py"])),
    ];
    let refused = DecisionError::Field {
        field: "digests",
        expected: "an object that maps paths, each to a SHA-256 as 64 hexadecimal digits in small letters",
    };

    for line in lines {
        assert_eq!(Decision::read(&line), Err(refused.clone()), "{line}");
        assert!(!meets(&line), "{line}");
    }
}

/// Digests of a path that `changed` does not hold, and digests on a record that is not `working`, are refused.
///
/// Scenario: the working example is given the digest of `shop/other.py` beside that of `shop/rates.py`; then the example, made of a commit, is given the digest of `shop/rates.py`.
///
/// Expected behavior:
/// - the first is refused at `shop/other.py`, where each path of `digests` is a path of `changed`;
/// - the second at `digests`, where a record that holds `digests` is `working`.
#[test]
fn digests_outside_changed_or_of_a_head_that_is_not_working_are_refused() {
    let digest = "ab".repeat(32);
    let outside = working(&json!({ "shop/rates.py": digest, "shop/other.py": digest }));
    let of_commit = planted(EXAMPLE, |value| {
        value["digests"] = json!({ "shop/rates.py": digest });
    });

    let read = (Decision::read(&outside), Decision::read(&of_commit));

    assert_eq!(
        read,
        (
            Err(unheld(
                "shop/other.py",
                "each path of `digests` is a path of `changed`"
            )),
            Err(unheld(
                "digests",
                "a record that holds `digests` is `working`"
            ))
        )
    );
}

/// What does not hold together is refused in the order of the doc: `changed`, then `digests`, then `suite`, then the tests.
///
/// Scenario: the working example, its test a `conftest.py` in each member, is given: a path twice in `changed`, a digest of a path outside it and a suite of `a//b.py`; then the digest and the suite alone; then the suite alone.
///
/// Expected behavior:
/// - the first is refused at `uv.lock`, where no path stands twice in `changed`;
/// - the second at `shop/other.py`, where each path of `digests` is a path of `changed`;
/// - the third at `a//b.py`, where each path of `suite` names a file.
#[test]
fn what_does_not_hold_together_is_refused_changed_then_digests_then_suite_then_tests() {
    let given = |changed: &[&str], digested: &str| {
        let digests = json!({ digested: "ab".repeat(32) });
        planted(&working(&digests), |value| {
            value["changed"] = json!(changed);
            value["suite"] = json!(["a//b.py"]);
            value["tests"][0]["path"] = json!("conftest.py");
        })
    };
    let both = ["shop/rates.py", "uv.lock"];

    let read = [
        given(&["shop/rates.py", "uv.lock", "uv.lock"], "shop/other.py"),
        given(&both, "shop/other.py"),
        given(&both, "shop/rates.py"),
    ]
    .map(|line| Decision::read(&line));

    assert_eq!(
        read,
        [
            Err(unheld("uv.lock", "no path stands twice in `changed`")),
            Err(unheld(
                "shop/other.py",
                "each path of `digests` is a path of `changed`"
            )),
            Err(unheld("a//b.py", "each path of `suite` names a file")),
        ]
    );
}
