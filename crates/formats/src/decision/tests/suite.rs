// SPDX-License-Identifier: MIT OR Apache-2.0
//! A decision's `suite`, the test files that it chose among: absent from a record written before it, written whole, read in the order of its paths, and held as a test's path is.

use serde_json::{Value, json};

use super::example::{EVERYTHING, EXAMPLE, everything, example, planted};
use crate::{DECISION_SCHEMA, Decision, DecisionError};

/// Returns whether `line` meets the committed schema.
fn meets(line: &str) -> bool {
    let schema: Value = serde_json::from_str(DECISION_SCHEMA).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    validator.is_valid(&serde_json::from_str(line).unwrap())
}

/// Returns the example with `suite` given as `suite`.
fn with_suite(suite: &Value) -> String {
    planted(EXAMPLE, |value| value["suite"] = suite.clone())
}

/// A record that holds neither `suite` nor `digests`, as one written before them, is read, each field absent.
///
/// Scenario: the page's example and the made-up decision of everything, neither of which holds `suite` or `digests`, are read.
///
/// Expected behavior:
/// - each is read as its decision, whose `suite` and `digests` are absent.
#[test]
fn a_record_without_suite_or_digests_is_read() {
    let read = [EXAMPLE, EVERYTHING].map(Decision::read);

    assert_eq!(read, [Ok(example()), Ok(everything())]);
    for decision in read.into_iter().flatten() {
        assert_eq!((decision.suite, decision.digests), (None, None));
    }
}

/// A suite is written whole, read in the order of its paths whatever order the record gives, and meets the schema; an empty one is read as empty.
///
/// Scenario: the example is given the suite `tests/test_rates.py`, `tests/api/test_b.py` and `tests/test_alone.py`, in that order, read, written again and read back; then the suite `[]`.
///
/// Expected behavior:
/// - the first is read with the three paths in the order of the paths, and its written line holds them so, reads back the same and meets the schema;
/// - the second is read with an empty suite, and meets the schema.
#[test]
fn a_suite_is_written_whole_and_read_in_the_order_of_its_paths() {
    let given = json!([
        "tests/test_rates.py",
        "tests/api/test_b.py",
        "tests/test_alone.py"
    ]);
    let ordered = [
        "tests/api/test_b.py",
        "tests/test_alone.py",
        "tests/test_rates.py",
    ];
    let mut expected = example();
    expected.suite = Some(ordered.map(str::to_owned).to_vec());
    let mut empty = example();
    empty.suite = Some(Vec::new());

    let read = Decision::read(&with_suite(&given));
    let line = expected.line();

    assert_eq!(read, Ok(expected.clone()));
    let written: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(written["suite"], json!(ordered));
    assert_eq!(Decision::read(&line), Ok(expected));
    assert!(meets(&line));
    assert_eq!(Decision::read(&with_suite(&json!([]))), Ok(empty));
    assert!(meets(&with_suite(&json!([]))));
}

/// A suite that is no list of texts is refused at `suite`, as the schema refuses it; one whose paths do not hold as a test's path does is refused at the path.
///
/// Scenario: the example is given as its suite the text `tests`, a list that holds an empty text, a list that holds a number; then lists that hold `tests//test_a.py`, `tests/conftest.py`, `conftest.py`, and `tests/test_a.py` twice.
///
/// Expected behavior:
/// - each of the first three is refused at `suite`, where the reader expects a list of texts that are not empty, and none meets the schema;
/// - `tests//test_a.py` is refused where each path of `suite` names a file, each `conftest.py` where no path of `suite` is one, and the path twice where none stands twice.
#[test]
fn a_suite_that_does_not_hold_as_test_paths_is_refused() {
    let unread = [json!("tests"), json!(["tests/test_a.py", ""]), json!([1])];
    let unheld = [
        ("tests//test_a.py", "each path of `suite` names a file"),
        ("tests/conftest.py", "no path of `suite` is a `conftest.py`"),
        ("conftest.py", "no path of `suite` is a `conftest.py`"),
        ("tests/test_a.py", "no path stands twice in `suite`"),
    ];
    let refused = DecisionError::Field {
        field: "suite",
        expected: "a list of texts that are not empty",
    };

    for suite in unread {
        let line = with_suite(&suite);
        assert_eq!(Decision::read(&line), Err(refused.clone()), "{line}");
        assert!(!meets(&line), "{line}");
    }
    for (path, expected) in unheld {
        let line = with_suite(&json!(["tests/test_a.py", path]));
        let refused = DecisionError::Unheld {
            name: path.to_owned(),
            expected,
        };
        assert_eq!(Decision::read(&line), Err(refused), "{line}");
    }
}
