// SPDX-License-Identifier: MIT OR Apache-2.0
//! An output judged against the schemas that a release published: its line against the schema of an output, its result against the schema of the format that its leaf names, chosen by the version that the result states, a format that the release does not publish judged against nothing, and each schema read by the rule of what may grow that a change to a schema is held to.

use std::path::Path;

use jsonschema::ValidationError;
use jsonschema::error::ValidationErrorKind;
use serde_json::{Value, json};

use crate::{
    COMPATIBLE_SCHEMA, MIGRATION_SCHEMA, OUTPUT_SCHEMA, Released, SET_SCHEMA, breaks, opened,
    outside, released, schemas,
};

/// Returns whether `instance` meets `schema`, and why not, as the example `released` of the command line's crate says it: the first value outside a closed set, itself or beneath an alternative, in the words of [`outside`], else the validator's first reason.
fn meets(schema: &Value, instance: &Value) -> Result<(), String> {
    let validator = jsonschema::validator_for(schema).map_err(|error| error.to_string())?;
    validator
        .validate(instance)
        .map_err(|error| closed(&error).unwrap_or_else(|| error.masked().to_string()))
}

/// Returns the words of the first value outside a closed set that `error` tells, itself or beneath an alternative, as the example finds it.
fn closed(error: &ValidationError<'_>) -> Option<String> {
    let kind = error.kind();
    if let ValidationErrorKind::Enum { .. } = kind {
        return Some(outside(
            &error.instance_path().to_string(),
            error.instance(),
        ));
    }
    if let ValidationErrorKind::OneOfNotValid { context } | ValidationErrorKind::AnyOf { context } =
        kind
    {
        return context.iter().flatten().find_map(closed);
    }
    None
}

/// Returns the schemas that the crate commits, as a release of today would publish them.
fn committed() -> Vec<(String, Value)> {
    schemas(&Path::new(env!("CARGO_MANIFEST_DIR")).join("schemas")).unwrap()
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

/// A value added to a set that may grow meets the release's schema, as a change to a schema that adds it breaks no reader.
///
/// Scenario: against the schemas that the crate commits, a line of `ordy check` whose contract's `verdict` is `waived`, and a line of `ordy dependents` whose member's `certainty` is `likely`, are judged, each result against the format that its leaf names.
///
/// Expected behavior:
/// - each line meets `output.v1`;
/// - the first result meets `compatible.v0`, and the second `set.v2`.
#[test]
fn a_value_added_to_a_set_that_may_grow_meets_the_release() {
    let check = json!({
        "format_version": 1, "ok": true, "command": "ordy check", "args": {},
        "result": {
            "format_version": 0, "producer": "ordy 1.2.3", "revision": { "working": {} },
            "file": ".importlinter", "files": 7, "dependencies": 9,
            "kept": 1, "broken": 0, "not_judged": 0,
            "contracts": [{
                "id": "alone", "name": "The alone contract", "type": "independence",
                "verdict": "waived", "ignored": 0,
                "warnings": [], "pairs": [], "cycles": [], "undeclared": []
            }],
            "twice": [], "unseen": { "files": 0, "folders": [] }
        },
        "next_actions": []
    });
    let dependents = json!({
        "format_version": 1, "ok": true, "command": "ordy dependents", "args": {},
        "result": {
            "format_version": 2, "producer": "ordy 1.2.3", "revision": { "working": {} },
            "selector": "dependents(//app.py)", "when": "mentioned",
            "files": {
                "count": 1, "total": 1, "certain": 0, "truncated": false,
                "members": [{ "path": "app.py", "certainty": "likely" }]
            },
            "packages": { "count": 0, "total": 0, "certain": 0, "truncated": false, "members": [] }
        },
        "next_actions": []
    });
    let compatible: Value = serde_json::from_str(COMPATIBLE_SCHEMA).unwrap();
    let set: Value = serde_json::from_str(SET_SCHEMA).unwrap();

    let waived = released(&check, Some(&compatible), &committed(), &meets);
    let likely = released(&dependents, Some(&set), &committed(), &meets);

    let met = |format: &str| Released::Meets {
        format: format.to_owned(),
    };
    assert_eq!(waived, [met("output.v1"), met("compatible.v0")]);
    assert_eq!(likely, [met("output.v1"), met("set.v2")]);
}

/// A value added to a set that 3.4 of the page declares closed leaves the release's schema, in the words that a change to a schema adding it breaks with.
///
/// Scenario: against the schemas that the crate commits, a refusal's line whose code is `planted` is judged; and the committed schema of an output, with `planted` added to the codes of a refusal, is judged as a change.
///
/// Expected behavior:
/// - the line leaves `output.v1`: `` `/error/code` admits `"planted"`, outside the closed set that the committed schema lists ``;
/// - the change breaks with the same words, at the schema's place: `` `#/$defs/Error/properties/code` admits `"planted"`, outside the closed set that the committed schema lists ``.
#[test]
fn a_value_added_to_a_closed_set_leaves_the_release_in_the_words_of_a_break() {
    let refusal = json!({
        "format_version": 1, "ok": false, "command": "ordy thing", "args": {},
        "error": {
            "code": "planted", "reason": "thing", "message": "No.",
            "retryable": false, "details": {}
        },
        "fix": "Do it otherwise.",
        "next_actions": []
    });
    let committed_output: Value = serde_json::from_str(OUTPUT_SCHEMA).unwrap();
    let mut grown = committed_output.clone();
    grown["$defs"]["Error"]["properties"]["code"]["enum"]
        .as_array_mut()
        .unwrap()
        .push(json!("planted"));

    let judged = released(&refusal, None, &committed(), &meets);
    let broken = breaks(&committed_output, &grown);

    assert_eq!(
        judged,
        [Released::Leaves {
            format: "output.v1".to_owned(),
            why: "`/error/code` admits `\"planted\"`, outside the closed set that the committed schema lists".to_owned(),
        }]
    );
    assert_eq!(
        broken,
        [
            "`#/$defs/Error/properties/code` admits `\"planted\"`, outside the closed set that the committed schema lists"
        ]
    );
}

/// A schema is read by the rule of what may grow: an `enum` that 3.4 of the page does not declare closed is left out, the place judged by the type of its values, and a closed one stands.
///
/// Scenario: the committed schemas of an output and of a check's result are read as a release's are; a contract's `verdict`, which states no `type`, lists three texts; and that of a migration, whose `causes` lists the names of its keys.
///
/// Expected behavior:
/// - the codes of a refusal keep their `enum`;
/// - a contract's `verdict` holds no `enum`, and is a text, and so is a key of `causes`.
#[test]
fn a_schema_is_read_with_each_open_enum_left_out_and_each_closed_one_kept() {
    let output = opened(&serde_json::from_str(OUTPUT_SCHEMA).unwrap());
    let compatible = opened(&serde_json::from_str(COMPATIBLE_SCHEMA).unwrap());
    let migration = opened(&serde_json::from_str(MIGRATION_SCHEMA).unwrap());

    let code = &output["$defs"]["Error"]["properties"]["code"];
    let verdict = &compatible["$defs"]["Contract"]["properties"]["verdict"];
    let key = &migration["properties"]["causes"]["propertyNames"];

    assert!(code.get("enum").is_some(), "{code}");
    assert_eq!(verdict, &json!({ "type": "string" }));
    assert_eq!(key, &json!({ "type": "string" }));
}
