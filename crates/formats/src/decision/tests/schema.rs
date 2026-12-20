// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of a decision's record: the file against what the code states, the page's tables and example against the schema.

use serde_json::{Value, json};

use super::example::{EVERYTHING, EXAMPLE, example, planted};
use crate::{
    DECISION_SCHEMA, DECISION_VERSION, Decision, DecisionError, decision_schema, generated,
};

/// The page that states a decision's record, as the tree holds it.
const PAGE: &str = include_str!("../../../../../docs/spec/record.md");

/// Returns the validator of the committed schema of a decision's record.
fn validator() -> jsonschema::Validator {
    let schema: Value = serde_json::from_str(DECISION_SCHEMA).unwrap();
    jsonschema::validator_for(&schema).unwrap()
}

/// Returns whether `line` meets the committed schema.
fn meets(line: &str) -> bool {
    validator().is_valid(&serde_json::from_str(line).unwrap())
}

/// The committed schema of a decision's record is what the code states, and carries version 1 in its name and its format.
///
/// Scenario: the decision's file is looked for among the files that the crate generates, by its path, and compared with the committed text.
///
/// Expected behavior:
/// - the version of a decision's record is `1`;
/// - the crate generates `schemas/decision.v1.json`, whose schema is the one the code states, and whose text is byte for byte the committed one;
/// - the schema names the dialect of 2020-12, states `decision.v1` as its `$id`, and holds `format_version` to the constant `1`.
#[test]
fn the_committed_schema_of_a_decision_is_what_the_code_states_and_carries_version_1() {
    let files = generated();

    let file = files
        .iter()
        .find(|file| file.path == "schemas/decision.v1.json")
        .unwrap();
    let schema: Value = serde_json::from_str(DECISION_SCHEMA).unwrap();
    assert_eq!(DECISION_VERSION, 1);
    assert_eq!(file.schema, Some(decision_schema()));
    assert_eq!(file.text, DECISION_SCHEMA);
    assert_eq!(
        (
            &schema["$schema"],
            &schema["$id"],
            &schema["properties"]["format_version"]
        ),
        (
            &json!("https://json-schema.org/draft/2020-12/schema"),
            &json!("decision.v1"),
            &json!({ "const": 1 })
        )
    );
}

/// The example decision of the page is read by the reader and meets the committed schema.
///
/// Scenario: the page is read for the line under `A decision's record:`, in its `json` block; the line is compared with the example that the tests write out, read, and given to the validator; the made-up decision of everything is given to the validator too.
///
/// Expected behavior:
/// - the page's line is exactly the example;
/// - the reader reads it as the example's decision;
/// - it meets the committed schema, and so does the decision of everything.
#[test]
fn the_example_decision_of_the_page_is_read_and_meets_the_schema() {
    let line = PAGE
        .split("A decision's record:\n\n```json\n")
        .nth(1)
        .and_then(|rest| rest.lines().next())
        .unwrap_or_default();

    assert_eq!(line, EXAMPLE);
    assert_eq!(Decision::read(line), Ok(example()));
    assert!(meets(line));
    assert!(meets(EVERYTHING));
}

/// The schema gives each table of the page its fields, requires those always present, and lists the words of each set.
///
/// Scenario: the committed schema is read for the names of the properties and the required names of a decision's record, a test's record and a ground, and for the `enum` of `decision` and of each `by`.
///
/// Expected behavior:
/// - a decision's record's fields are those of section 9's table, all required but `working`, `digests`, `recording`, `suite`, `tests`, `grounds` and `at_least`;
/// - `base` holds `asked`, `from`, `commits` and `shallow`, each required, as a run's record's base does, `recording` `name` and `commit`, each required, and `working` is `true` alone;
/// - a test's record holds `path`, `by`, `says` and `chain`, and a ground `by`, `says` and `paths`, all required but `chain` and `paths`;
/// - `decision` is `narrowed` or `everything`;
/// - a test's `by` is one of the five words of its table, and a ground's one of the eight of its table, each in the page's order.
#[test]
fn the_schema_gives_each_table_of_the_page_its_fields_and_words() {
    let schema: Value = serde_json::from_str(DECISION_SCHEMA).unwrap();
    let table = |at: &str| {
        let object = schema.pointer(at).unwrap();
        let names: Vec<&String> = object["properties"].as_object().unwrap().keys().collect();
        json!([names, object["required"]])
    };
    let values = |at: &str| schema.pointer(at).unwrap()["enum"].clone();

    assert_eq!(
        table(""),
        json!([
            [
                "format_version",
                "producer",
                "base",
                "commit",
                "working",
                "changed",
                "digests",
                "recording",
                "decision",
                "suite",
                "tests",
                "grounds",
                "at_least"
            ],
            [
                "format_version",
                "producer",
                "base",
                "commit",
                "changed",
                "decision"
            ]
        ])
    );
    assert_eq!(
        (table("/properties/base"), table("/properties/recording")),
        (
            json!([
                ["asked", "from", "commits", "shallow"],
                ["asked", "from", "commits", "shallow"]
            ]),
            json!([["name", "commit"], ["name", "commit"]])
        )
    );
    assert_eq!(schema["properties"]["working"]["const"], json!(true));
    assert_eq!(
        table("/$defs/Test"),
        json!([["path", "by", "says", "chain"], ["path", "by", "says"]])
    );
    assert_eq!(
        table("/$defs/Ground"),
        json!([["by", "says", "paths"], ["by", "says"]])
    );
    assert_eq!(
        values("/properties/decision"),
        json!(["narrowed", "everything"])
    );
    assert_eq!(
        values("/$defs/Test/properties/by"),
        json!(["changed", "reached", "recorded", "unrecorded", "stage"])
    );
    assert_eq!(
        values("/$defs/Ground/properties/by"),
        json!([
            "input",
            "unparsed",
            "unread",
            "recorded",
            "stage",
            "ceiling",
            "unrecorded",
            "asked"
        ])
    );
}

/// No object of a decision's record is closed in the schema, so that a record with a field added still meets it.
///
/// Scenario: every object of the committed schema is searched for `additionalProperties` and `unevaluatedProperties`; the example, with a field added to the record and to its test, and the decision of everything, with one added to its ground, are given to the validator.
///
/// Expected behavior:
/// - no object of the schema states either keyword;
/// - both grown records meet the schema.
#[test]
fn no_object_of_a_decision_is_closed_in_the_schema() {
    fn closes(value: &Value) -> bool {
        match value {
            Value::Object(map) => {
                map.contains_key("additionalProperties")
                    || map.contains_key("unevaluatedProperties")
                    || map.values().any(closes)
            }
            Value::Array(items) => items.iter().any(closes),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => false,
        }
    }
    let narrowed = planted(EXAMPLE, |value| {
        value["planted"] = json!(true);
        value["tests"][0]["planted"] = json!(true);
    });
    let whole = planted(EVERYTHING, |value| {
        value["grounds"][0]["planted"] = json!(true);
    });

    let schema: Value = serde_json::from_str(DECISION_SCHEMA).unwrap();
    assert!(!closes(&schema));
    assert!(meets(&narrowed));
    assert!(meets(&whole));
}

/// A decision's record that the reader refuses for its version, a missing field, a field in the shape that version 0 gave it, or a word outside its set fails the schema too.
///
/// Scenario: the example is given to the validator with `format_version` `0`, with no `base`, with `base` the text `c1` and `recording` the text `r7`, as version 0 wrote them, with the decision `partial`, and with its test's `by` `graph`; the decision of everything with its ground's `by` `full`.
///
/// Expected behavior:
/// - none of the seven meets the committed schema.
#[test]
fn a_decision_that_the_reader_refuses_for_its_version_a_field_or_a_word_fails_the_schema() {
    let refused = [
        planted(EXAMPLE, |value| value["format_version"] = json!(0)),
        planted(EXAMPLE, |value| {
            value.as_object_mut().unwrap().remove("base");
        }),
        planted(EXAMPLE, |value| value["base"] = json!("c1")),
        planted(EXAMPLE, |value| value["recording"] = json!("r7")),
        planted(EXAMPLE, |value| value["decision"] = json!("partial")),
        planted(EXAMPLE, |value| value["tests"][0]["by"] = json!("graph")),
        planted(EVERYTHING, |value| {
            value["grounds"][0]["by"] = json!("full");
        }),
    ];

    for line in refused {
        assert!(!meets(&line), "{line}");
    }
}

/// A decision's record that writes its version `1.0` meets the committed schema, and the reader refuses it.
///
/// Scenario: the example, with its version written into the line as `1.0`, is given to the validator and to the reader.
///
/// Expected behavior:
/// - it meets the schema, which states the version by its value;
/// - the reader refuses it as an unknown version, `1.0`.
#[test]
fn a_decision_that_writes_its_version_1_0_meets_the_schema_and_the_reader_refuses_it() {
    let line = EXAMPLE.replacen("\"format_version\":1", "\"format_version\":1.0", 1);

    assert!(meets(&line));
    assert_eq!(
        Decision::read(&line),
        Err(DecisionError::UnknownVersion("1.0".to_owned()))
    );
}
