// SPDX-License-Identifier: MIT OR Apache-2.0
//! An output judged against the schemas that a release published: its line against the schema of an output, its result against the schema of the format that its leaf names, chosen by the version that the result states, and a format that the release does not publish judged against nothing.

use serde_json::{Value, json};

use crate::{OUTPUT_SCHEMA, Released, released};

/// Returns whether `instance` meets `schema`, and the validator's first reason where it does not.
fn meets(schema: &Value, instance: &Value) -> Result<(), String> {
    let validator = jsonschema::validator_for(schema).map_err(|error| error.to_string())?;
    validator
        .validate(instance)
        .map_err(|error| error.masked().to_string())
}

/// Returns a release's schemas: the committed schema of an output, and a stand-in format, `thing.v0`, whose results require `kept`.
fn release() -> Vec<(String, Value)> {
    vec![
        (
            "output.v1.json".to_owned(),
            serde_json::from_str(OUTPUT_SCHEMA).unwrap(),
        ),
        ("thing.v0.json".to_owned(), thing(0)),
    ]
}

/// Returns the schema of the stand-in format at `version`, whose results require `kept`.
fn thing(version: u64) -> Value {
    json!({
        "$id": format!("thing.v{version}"),
        "type": "object",
        "properties": { "format_version": { "const": version }, "kept": { "type": "string" } },
        "required": ["format_version", "kept"]
    })
}

/// Returns the line of a command `ordy thing` that answered `result`.
fn answered(result: &Value) -> Value {
    json!({
        "format_version": 1,
        "ok": true,
        "command": "ordy thing",
        "args": {},
        "result": result,
        "next_actions": []
    })
}

/// A result that meets the release's schema of its format meets it, and one that leaves it is told with the validator's reason.
///
/// Scenario: two lines of `ordy thing`, whose leaf names `thing.v0`, are judged against the release: one whose result holds `kept`, and one whose result lacks it.
///
/// Expected behavior:
/// - for each, the line meets `output.v1`;
/// - the first result meets `thing.v0`;
/// - the second leaves `thing.v0`, and the reason names the result first, then `kept`.
#[test]
fn a_result_that_leaves_its_format_at_the_release_is_told_and_one_that_meets_it_is_not() {
    let declared = thing(0);
    let meeting = answered(&json!({ "format_version": 0, "kept": "yes" }));
    let leaving = answered(&json!({ "format_version": 0 }));

    let met = released(&meeting, Some(&declared), &release(), &meets);
    let left = released(&leaving, Some(&declared), &release(), &meets);

    let output = || Released::Meets {
        format: "output.v1".to_owned(),
    };
    assert_eq!(
        met,
        [
            output(),
            Released::Meets {
                format: "thing.v0".to_owned()
            }
        ]
    );
    assert_eq!(left[0], output());
    assert!(
        matches!(&left[1], Released::Leaves { format, why } if format == "thing.v0" && why.starts_with("in `result`, ") && why.contains("kept")),
        "{left:?}"
    );
}

/// A result is judged against the format of its own version among those that its leaf names, and a format that the release does not publish is judged against nothing.
///
/// Scenario: the leaf names `thing.v0` or `thing.v1`; a result of version 0 that lacks `kept`, then a result of version 1, are judged against the release, which publishes `thing.v0` alone.
///
/// Expected behavior:
/// - the result of version 0 leaves `thing.v0`;
/// - the result of version 1 is judged against nothing, as `thing.v1`, which the release does not publish.
#[test]
fn a_result_is_judged_by_its_own_version_and_a_format_new_since_the_release_against_nothing() {
    let declared = json!({ "anyOf": [thing(0), thing(1)] });

    let older = released(
        &answered(&json!({ "format_version": 0 })),
        Some(&declared),
        &release(),
        &meets,
    );
    let newer = released(
        &answered(&json!({ "format_version": 1, "kept": "yes" })),
        Some(&declared),
        &release(),
        &meets,
    );

    assert!(matches!(&older[1], Released::Leaves { format, .. } if format == "thing.v0"));
    assert_eq!(
        newer[1],
        Released::Unjudged {
            format: "thing.v1".to_owned()
        }
    );
}

/// A line that leaves the release's schema of an output is told, and a refusal's line is judged as a line alone.
///
/// Scenario: a refusal's line whose `error` lacks its `reason` is judged against the release, with no schema of a result given.
///
/// Expected behavior:
/// - one part is judged, the line, and it leaves `output.v1`.
#[test]
fn a_line_that_leaves_the_schema_of_an_output_is_told_and_a_refusal_is_a_line_alone() {
    let refusal = json!({
        "format_version": 1,
        "ok": false,
        "command": "ordy thing",
        "args": {},
        "error": { "code": "invalid_input", "message": "No.", "details": {} },
        "fix": "Do it otherwise.",
        "next_actions": []
    });

    let judged = released(&refusal, None, &release(), &meets);

    assert_eq!(judged.len(), 1);
    assert!(matches!(&judged[0], Released::Leaves { format, .. } if format == "output.v1"));
}
