// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed schema of a line of a recording: the file against what the code states, the page's table and example against the schema.

use serde_json::{Value, json};

use super::example::{EXAMPLE, planted};
use crate::{
    DEPRECATED_RECORDING_SCHEMA, DEPRECATED_RECORDING_VERSION, RECORDING_SCHEMA, RECORDING_VERSION,
    Recording, RecordingError, deprecated_recording_schema, generated, recording_schema,
};

/// The page that states a recording, as the tree holds it.
const PAGE: &str = include_str!("../../../../../docs/spec/impact.md");

/// Returns whether `line` meets the committed schema of version 1.
fn meets(line: &str) -> bool {
    meets_schema(RECORDING_SCHEMA, line)
}

/// Returns whether `line` meets the committed schema `schema`.
fn meets_schema(schema: &str, line: &str) -> bool {
    let schema: Value = serde_json::from_str(schema).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    validator.is_valid(&serde_json::from_str(line).unwrap())
}

/// The committed schemas of a line of a recording are what the code states: version 1, and version 0, deprecated, which differs in its version alone.
///
/// Scenario: the recording's two files are looked for among the files that the crate generates, by their paths, and compared with the committed texts; version 0's schema is compared with version 1's, field by field.
///
/// Expected behavior:
/// - the version of a recording is `1`, and the version that its reader reads too is `0`;
/// - the crate generates `schemas/recording.v1.json` and `schemas/recording.v0.json`, whose schemas are the ones the code states, and whose texts are byte for byte the committed ones;
/// - version 1's schema names the dialect of 2020-12, states `recording.v1` as its `$id`, and holds the first line's `format_version` to the constant `1`;
/// - version 0's schema is version 1's with `recording.v0` as its `$id`, `Version 0.` closing its description, and the constant `0`.
#[test]
fn the_committed_schemas_of_a_recording_are_what_the_code_states_version_1_and_version_0() {
    let files = generated();
    let text = |path: &str| {
        files
            .iter()
            .find(|file| file.path == path)
            .map(|file| (file.text.clone(), file.schema.clone()))
    };

    let schema: Value = serde_json::from_str(RECORDING_SCHEMA).unwrap();
    let mut older: Value = serde_json::from_str(DEPRECATED_RECORDING_SCHEMA).unwrap();
    assert_eq!((RECORDING_VERSION, DEPRECATED_RECORDING_VERSION), (1, 0));
    assert_eq!(
        text("schemas/recording.v1.json"),
        Some((RECORDING_SCHEMA.to_owned(), Some(recording_schema())))
    );
    assert_eq!(
        text("schemas/recording.v0.json"),
        Some((
            DEPRECATED_RECORDING_SCHEMA.to_owned(),
            Some(deprecated_recording_schema())
        ))
    );
    assert_eq!(
        (
            &schema["$schema"],
            &schema["$id"],
            &schema["$defs"]["Head"]["properties"]["format_version"]
        ),
        (
            &json!("https://json-schema.org/draft/2020-12/schema"),
            &json!("recording.v1"),
            &json!({ "const": 1 })
        )
    );
    assert_eq!(
        (
            &older["$id"],
            &older["$defs"]["Head"]["properties"]["format_version"]
        ),
        (&json!("recording.v0"), &json!({ "const": 0 }))
    );
    older["$id"] = json!("recording.v1");
    older["description"] = json!(
        older["description"]
            .as_str()
            .unwrap_or_default()
            .replace("Version 0.", "Version 1.")
    );
    older["$defs"]["Head"]["properties"]["format_version"] = json!({ "const": 1 });
    assert_eq!(older, schema);
}

/// The page's example is the one the tests read, and each of its lines meets the committed schema.
///
/// Scenario: the page is read for the lines of the `json` block of 6.5, each without its indent, and each line is given to the validator.
///
/// Expected behavior:
/// - the page's lines, each ended by a line feed, are exactly the example;
/// - each of the five lines meets the committed schema.
#[test]
fn the_page_s_example_is_the_tests_and_each_line_meets_the_schema() {
    let block = PAGE
        .split("listed the whole tree:\n\n   ```json\n")
        .nth(1)
        .and_then(|rest| rest.split("   ```").next())
        .unwrap_or_default();
    let lines: String = block
        .lines()
        .flat_map(|line| [line.trim_start(), "\n"])
        .collect();

    assert_eq!(lines, EXAMPLE);
    assert_eq!(EXAMPLE.lines().filter(|line| meets(line)).count(), 5);
}

/// The schema gives the first line the fields of the page's table, an actor its four keys, and a path's line its path and the four uses.
///
/// Scenario: the page's table of 6.2 is read for its fields, in their order, and compared with the first line's required fields; the actor's alternatives and the path line's properties are read.
///
/// Expected behavior:
/// - the table's fields and the first line's required fields are `format_version`, `producer`, `name`, `commit`, `whole` and `actors`;
/// - an actor holds one of the keys `test`, `folder`, `file` and `run`;
/// - a path's line has the properties `path`, `opened`, `loaded`, `listed` and `checked`, and requires `path` alone.
#[test]
fn the_schema_gives_each_line_the_fields_of_the_page() {
    let schema = recording_schema();
    let section = PAGE.split("## 6. A recording").nth(1).unwrap_or_default();
    let section = section.split("\n## ").next().unwrap_or_default();
    let fields: Vec<String> = section
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("| `"))
        .filter_map(|rest| rest.split('`').next())
        .map(str::to_owned)
        .collect();
    let keys: Vec<&Value> = schema["$defs"]["Actor"]["anyOf"]
        .as_array()
        .unwrap()
        .iter()
        .map(|actor| &actor["required"][0])
        .collect();
    let mut properties: Vec<&String> = schema["$defs"]["Path"]["properties"]
        .as_object()
        .unwrap()
        .keys()
        .collect();
    properties.sort();

    let head = [
        "format_version",
        "producer",
        "name",
        "commit",
        "whole",
        "actors",
    ];
    assert_eq!(fields, head);
    assert_eq!(schema["$defs"]["Head"]["required"], json!(head));
    assert_eq!(
        keys,
        [
            &json!("test"),
            &json!("folder"),
            &json!("file"),
            &json!("run")
        ]
    );
    assert_eq!(
        properties,
        ["checked", "listed", "loaded", "opened", "path"]
    );
    assert_eq!(schema["$defs"]["Path"]["required"], json!(["path"]));
}

/// No object of a recording is closed in the schema, so a field that a reader does not know meets it.
///
/// Scenario: every object of the schema is looked through for `additionalProperties` and `unevaluatedProperties`; the example's first line and its second, each with a field `seen` added, are given to the validator.
///
/// Expected behavior:
/// - no object of the schema closes itself;
/// - both lines meet the schema.
#[test]
fn no_object_of_a_recording_is_closed_in_the_schema() {
    let text = recording_schema().to_string();
    let first = planted(1, |value| value["seen"] = json!(1));
    let second = planted(2, |value| value["seen"] = json!(1));

    assert!(!text.contains("additionalProperties") && !text.contains("unevaluatedProperties"));
    assert!(meets(first.lines().next().unwrap_or_default()));
    assert!(meets(second.lines().nth(1).unwrap_or_default()));
}

/// A line that the reader refuses for its version or a field fails the schema, a line of version 0 meets its own schema alone, and one that writes its version `1.0` meets the schema while the reader refuses it.
///
/// Scenario: the first line is given with `format_version` 2, with `whole` as `"yes"`, with `format_version` 0, and with `format_version` written `1.0`; the second line with `opened` as `[-1]`.
///
/// Expected behavior:
/// - the version 2, `whole` and `opened` lines each fail the schema;
/// - the line of version 0 fails the schema of version 1, and meets the schema of version 0;
/// - the line that writes `1.0` meets the schema, and the reader refuses it for its version, `1.0`.
#[test]
fn a_line_refused_for_its_version_or_a_field_fails_the_schema_but_1_0_meets_it() {
    let line = |text: &str, at: usize| text.lines().nth(at).unwrap_or_default().to_owned();
    let version = line(&planted(1, |value| value["format_version"] = json!(2)), 0);
    let whole = line(&planted(1, |value| value["whole"] = json!("yes")), 0);
    let opened = line(&planted(2, |value| value["opened"] = json!([-1])), 1);
    let older = line(&planted(1, |value| value["format_version"] = json!(0)), 0);
    let spelled = EXAMPLE.replacen("\"format_version\":1", "\"format_version\":1.0", 1);

    assert!(!meets(&version) && !meets(&whole) && !meets(&opened));
    assert!(!meets(&older) && meets_schema(DEPRECATED_RECORDING_SCHEMA, &older));
    assert!(meets(&line(&spelled, 0)));
    assert_eq!(
        Recording::read(spelled.as_bytes()).err(),
        Some(RecordingError::UnknownVersion("1.0".to_owned()))
    );
}

/// A path that 6.3 does not write fails the schema and is refused by the reader; `.` for the top meets the schema and is read.
///
/// Scenario: the example's second line is given the paths `/etc/passwd`, `a//b`, `./a`, `a/..` and `a/`; its folder, the second actor, is given the path `**`, and its test, the first, the paths `.` and `a//b`, then its file, the fourth, the path `.`; then the second line is given the path `.`, and the folder actor the path `.`.
///
/// Expected behavior:
/// - each of the five paths fails the schema, and the reader refuses it at `path` of line 2;
/// - the folder of path `**`, the test of `.` and of `a//b`, and the file of `.` each fail the schema, and the reader refuses each at `actors` of line 1;
/// - the path `.` and the folder `.` each meet the schema and are read.
#[test]
fn a_path_that_6_3_does_not_write_fails_the_schema_and_is_refused_by_the_reader() {
    let refused = |given: &str| match Recording::read(given.as_bytes()) {
        Err(RecordingError::Field { line, field, .. }) => Some((line, field)),
        _ => None,
    };
    let line = |given: &str, at: usize| given.lines().nth(at).unwrap_or_default().to_owned();
    let paths = ["/etc/passwd", "a//b", "./a", "a/..", "a/"]
        .map(|path| planted(2, |value| value["path"] = json!(path)));
    let actors = [
        (1, json!({ "folder": "**" })),
        (0, json!({ "test": "." })),
        (0, json!({ "test": "a//b" })),
        (3, json!({ "file": "." })),
    ]
    .map(|(at, actor)| planted(1, |value| value["actors"][at] = actor));
    let top = planted(2, |value| value["path"] = json!("."));
    let folder = planted(1, |value| value["actors"][1] = json!({ "folder": "." }));

    for given in &paths {
        assert_eq!(
            (meets(&line(given, 1)), refused(given)),
            (false, Some((2, "path"))),
            "{given}"
        );
    }
    for given in &actors {
        assert_eq!(
            (meets(&line(given, 0)), refused(given)),
            (false, Some((1, "actors"))),
            "{given}"
        );
    }
    assert!(meets(&line(&top, 1)) && Recording::read(top.as_bytes()).is_ok());
    assert!(meets(&line(&folder, 0)) && Recording::read(folder.as_bytes()).is_ok());
}

/// A line too deep for the reader meets the schema, which leaves a line's depth to the reader.
///
/// Scenario: the example's line of `**` gains a field `seen` that nests lists 64 levels deep, so that the line holds 65.
///
/// Expected behavior:
/// - the line meets the schema;
/// - the reader refuses it for its depth, at line 5.
#[test]
fn a_line_too_deep_for_the_reader_meets_the_schema() {
    let nested = format!("{}{}", "[".repeat(64), "]".repeat(64));
    let deep = EXAMPLE.replacen(
        "{\"path\":\"**\"",
        &format!("{{\"seen\":{nested},\"path\":\"**\""),
        1,
    );

    assert!(meets(deep.lines().nth(4).unwrap_or_default()));
    assert_eq!(
        Recording::read(deep.as_bytes()).err(),
        Some(RecordingError::TooDeep { line: 5 })
    );
}
