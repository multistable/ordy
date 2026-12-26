// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of a record: the file against what the code states, the page's tables and example against the schema.

use serde_json::{Value, json};

use super::example::{EXAMPLE, example, planted};
use crate::{RECORD_SCHEMA, RECORD_VERSION, Record, RecordError, generated, record_schema};

/// The page that states the record, as the tree holds it.
const PAGE: &str = include_str!("../../../../../docs/spec/record.md");

/// Returns the validator of the committed schema of a record.
pub(super) fn validator() -> jsonschema::Validator {
    let schema: Value = serde_json::from_str(RECORD_SCHEMA).unwrap();
    jsonschema::validator_for(&schema).unwrap()
}

/// The committed schema of a record is what the code states, and carries version 1 in its name and its format.
///
/// Scenario: the record's file is looked for among the files that the crate generates, by its path, and compared with the committed text.
///
/// Expected behavior:
/// - the record's version is `1`;
/// - the crate generates `schemas/record.v1.json`, whose schema is the one the code states, and whose text is byte for byte the committed one;
/// - the schema names the dialect of 2020-12, states `record.v1` as its `$id`, and holds `format_version` to the constant `1`.
#[test]
fn the_committed_schema_of_a_record_is_what_the_code_states_and_carries_version_1() {
    let files = generated();

    let file = files
        .iter()
        .find(|file| file.path == "schemas/record.v1.json")
        .unwrap();
    let schema: Value = serde_json::from_str(RECORD_SCHEMA).unwrap();
    assert_eq!(RECORD_VERSION, 1);
    assert_eq!(file.schema, Some(record_schema()));
    assert_eq!(file.text, RECORD_SCHEMA);
    assert_eq!(
        (
            &schema["$schema"],
            &schema["$id"],
            &schema["properties"]["format_version"]
        ),
        (
            &json!("https://json-schema.org/draft/2020-12/schema"),
            &json!("record.v1"),
            &json!({ "const": 1 })
        )
    );
}

/// The example record of the page is read by the reader and meets the committed schema.
///
/// Scenario: the page is read for the line under `A record:`, in its `json` block; the line is compared with the example that the tests write out, read, and given to the validator.
///
/// Expected behavior:
/// - the page's line is exactly the example;
/// - the reader reads it as the example's record;
/// - it meets the committed schema.
#[test]
fn the_example_record_of_the_page_is_read_and_meets_the_schema() {
    let line = PAGE
        .split("A record:\n\n```json\n")
        .nth(1)
        .and_then(|rest| rest.lines().next())
        .unwrap_or_default();

    assert_eq!(line, EXAMPLE);
    assert_eq!(Record::read(line), Ok(example()));
    assert!(validator().is_valid(&serde_json::from_str(line).unwrap()));
}

/// Each table of the page, by its place in the schema: its fields, in the page's order, and those always present.
const TABLES: [(&str, &[&str], &[&str]); 9] = [
    (
        "",
        &[
            "format_version",
            "producer",
            "commit",
            "working",
            "refuses",
            "base",
            "configuration",
            "declarations",
            "rule_changes",
            "rules",
            "findings",
            "owed",
            "unaccepted",
            "paid",
            "profile",
            "unresolved",
        ],
        &[
            "format_version",
            "producer",
            "commit",
            "refuses",
            "rules",
            "findings",
        ],
    ),
    (
        "/properties/rule_changes/properties/changes/items",
        &["says", "code", "name", "file", "line", "message"],
        &["says", "code", "file", "line", "message"],
    ),
    (
        "/$defs/Rule",
        &[
            "id",
            "mode",
            "possible",
            "declared",
            "verdict",
            "new",
            "owed",
            "paid",
            "undecided",
            "refused",
            "accepted",
            "masked",
        ],
        &["id", "mode", "verdict"],
    ),
    ("/$defs/Place", &["file", "line"], &["file", "line"]),
    (
        "/$defs/Declaration",
        &[
            "code", "says", "name", "file", "line", "message", "fix", "refuses", "related",
        ],
        &["code", "says", "file", "line", "message", "fix", "refuses"],
    ),
    (
        "/$defs/Base",
        &["asked", "from", "commits", "shallow"],
        &["asked", "from", "commits", "shallow"],
    ),
    (
        "/$defs/Finding",
        &[
            "code",
            "mode",
            "declared",
            "verdict",
            "state",
            "message",
            "span",
            "chain",
            "cause",
            "why",
            "fix",
            "fingerprint",
            "ignored_path",
            "accept",
        ],
        &[
            "code",
            "mode",
            "verdict",
            "state",
            "message",
            "span",
            "chain",
            "fingerprint",
        ],
    ),
    ("/$defs/Span", &["file", "line"], &["file"]),
    (
        "/$defs/Hop",
        &["file", "line", "imports", "edge", "when", "mechanism"],
        &["file", "imports", "edge", "when", "mechanism"],
    ),
];

/// The schema gives each table of the page its fields, and lists as required those that the page gives as always present.
///
/// Scenario: the committed schema is read for the names of the properties and the required names of a record, a rule change, a rule's record, where a rule is declared, a finding of the declarations, a base, a finding's, a span and a hop.
///
/// Expected behavior:
/// - a record's fields are those of section 2, all required but `working`, `base`, `configuration`, `declarations`, `rule_changes`, `owed`, `unaccepted`, `paid`, `profile` and `unresolved`;
/// - a rule change holds the fields of 2.5, all required but `name`;
/// - a rule's record holds the fields of section 3, `id`, `mode` and `verdict` required;
/// - where a rule is declared, and a finding of the declarations, hold the fields of 2.4, all required but the finding's `name` and `related`;
/// - a base holds `asked`, `from`, `commits` and `shallow`, all required;
/// - a finding's fields are those of section 4, all required but `declared`, `cause`, `why`, `fix`, `ignored_path` and `accept`;
/// - a span holds `file` and `line`, and a hop `file`, `line`, `imports`, `edge`, `when` and `mechanism`, all required;
/// - the line of a span and of a hop is a whole number from 1;
/// - each bounded part, `rules`, `findings`, `owed`, `paid` and `rule_changes`, and a rule's `installers`, requires its `count`, its `total`, its `truncated` and its items, and bounds neither `count` nor the items by a number.
#[test]
fn the_schema_gives_each_table_of_the_page_its_fields_and_requires_those_always_present() {
    let schema: Value = serde_json::from_str(RECORD_SCHEMA).unwrap();
    let table = |at: &str| {
        let object = schema.pointer(at).unwrap();
        let names: Vec<&String> = object["properties"].as_object().unwrap().keys().collect();
        json!([names, object["required"]])
    };
    let line = json!({ "type": "integer", "minimum": 1 });

    for (at, fields, required) in TABLES {
        assert_eq!(table(at), json!([fields, required]), "{at}");
    }
    assert_eq!(schema["$defs"]["Span"]["properties"]["line"], line);
    assert_eq!(schema["$defs"]["Hop"]["properties"]["line"], line);
    let installers = "/$defs/Rule/properties/undecided/properties/installers";
    for (at, items) in [
        ("/properties/rules", "rules"),
        ("/properties/findings", "findings"),
        ("/properties/owed", "findings"),
        ("/properties/paid", "paid"),
        ("/properties/rule_changes", "changes"),
        (installers, "files"),
    ] {
        let part = schema.pointer(at).unwrap();
        let required = json!(["count", "total", "truncated", items]);
        assert_eq!(part["required"], required, "{at}");
        let count = json!({ "type": "integer", "minimum": 0 });
        assert_eq!(part["properties"]["count"], count, "{at}");
        assert_eq!(part["properties"][items]["maxItems"], Value::Null, "{at}");
    }
}

/// The schema gives each field whose values the page lists exactly those values.
///
/// Scenario: the committed schema is read for the `enum` of a rule's mode and verdict, of a finding's mode, verdict and state, of a hop's edge, and of what a rule change says.
///
/// Expected behavior:
/// - the modes are `report` and `hold`, for a rule and for a finding;
/// - a rule's verdicts are `kept`, `possibly_broken`, `broken` and `not_judged`, and a finding's `broken` and `possibly_broken`;
/// - the states are `new`, `owed`, `accepted` and `design`;
/// - an edge is `certain` or `possible`;
/// - a rule change says `removed`, `declined`, `changed` or `added`.
#[test]
fn the_schema_gives_each_field_whose_values_the_page_lists_exactly_those_values() {
    let schema: Value = serde_json::from_str(RECORD_SCHEMA).unwrap();
    let values = |at: &str| schema.pointer(at).unwrap()["enum"].clone();

    let modes = json!(["report", "hold"]);
    assert_eq!(values("/$defs/Rule/properties/mode"), modes);
    assert_eq!(values("/$defs/Finding/properties/mode"), modes);
    assert_eq!(
        values("/$defs/Rule/properties/verdict"),
        json!(["kept", "possibly_broken", "broken", "not_judged"])
    );
    assert_eq!(
        values("/$defs/Finding/properties/verdict"),
        json!(["broken", "possibly_broken"])
    );
    assert_eq!(
        values("/$defs/Finding/properties/state"),
        json!(["new", "owed", "accepted", "design"])
    );
    assert_eq!(
        values("/$defs/Hop/properties/edge"),
        json!(["certain", "possible"])
    );
    assert_eq!(
        values("/properties/rule_changes/properties/changes/items/properties/says"),
        json!(["removed", "declined", "changed", "added"])
    );
}

/// No object of a record is closed in the schema, so that a record with a field added still meets it.
///
/// Scenario: every object of the committed schema is searched for `additionalProperties` and `unevaluatedProperties`; the example record, with a field added to each of its objects, is given to the validator.
///
/// Expected behavior:
/// - no object of the schema states either keyword;
/// - the grown record meets the schema.
#[test]
fn no_object_of_a_record_is_closed_in_the_schema() {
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
    let grown = planted(|value| {
        for pointer in [
            "",
            "/rules/rules/0",
            "/findings/findings/0",
            "/findings/findings/0/span",
            "/findings/findings/0/chain/0",
        ] {
            let object = value.pointer_mut(pointer).unwrap().as_object_mut().unwrap();
            object.insert("planted".to_owned(), json!(true));
        }
    });

    let schema: Value = serde_json::from_str(RECORD_SCHEMA).unwrap();
    assert!(!closes(&schema));
    assert!(validator().is_valid(&serde_json::from_str(&grown).unwrap()));
}

/// A record that the reader refuses for a version of another value, a missing field or a value outside its set fails the schema too.
///
/// Scenario: the example record is given to the validator with `format_version` `0`, with no `producer`, with a rule's mode `loud`, and with a finding's verdict `kept`.
///
/// Expected behavior:
/// - none of the four meets the committed schema.
#[test]
fn a_record_that_the_reader_refuses_for_its_version_a_field_or_a_value_fails_the_schema() {
    let refused = [
        planted(|value| value["format_version"] = json!(0)),
        planted(|value| {
            value.as_object_mut().unwrap().remove("producer");
        }),
        planted(|value| value["rules"]["rules"][0]["mode"] = json!("loud")),
        planted(|value| value["findings"]["findings"][0]["verdict"] = json!("kept")),
    ];

    let validator = validator();
    for line in refused {
        assert!(
            !validator.is_valid(&serde_json::from_str(&line).unwrap()),
            "{line}"
        );
    }
}

/// A record that writes its version `1.0` meets the committed schema, and the reader refuses it: the schema states the version by its value, and the plain spelling is the reader's rule alone.
///
/// Scenario: the example record, which writes its version `1`, is given to the validator; then the same record with its version written into the line as `1.0`, `10e-1` and `1e0`, each given to the validator and to the reader.
///
/// Expected behavior:
/// - the example meets the schema;
/// - each of the three other spellings meets the schema too;
/// - the reader refuses each of the three as an unknown version, holding the number as the parser reads it, `1.0`.
#[test]
fn a_record_that_writes_its_version_1_0_meets_the_schema_and_the_reader_refuses_it() {
    let validator = validator();
    let spelt = |spelling: &str| {
        EXAMPLE.replacen(
            "\"format_version\":1",
            &format!("\"format_version\":{spelling}"),
            1,
        )
    };
    let spellings = [("1.0", "1.0"), ("10e-1", "1.0"), ("1e0", "1.0")];

    let meets = |line: &str| validator.is_valid(&serde_json::from_str(line).unwrap());

    assert!(meets(EXAMPLE));
    for (spelling, shown) in spellings {
        assert!(meets(&spelt(spelling)), "{spelling}");
        assert_eq!(
            Record::read(&spelt(spelling)),
            Err(RecordError::UnknownVersion(shown.to_owned())),
            "{spelling}"
        );
    }
}
