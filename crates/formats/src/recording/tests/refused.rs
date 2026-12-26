// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a reader of a recording refuses: bytes, lines, the version before any field, the depth before the version, each field, and lines that do not hold together.

use serde_json::{Value, json};

use super::example::{EXAMPLE, planted};
use crate::{Recording, RecordingError};

/// What the reader expects of a text.
const TEXT: &str = "a text that is not empty";

/// What the reader expects of an actor.
const ACTOR: &str = "an object that holds one key: `test` or `file`, with a file's path; `folder`, with a folder's path or `.`; or `run`, with `true`";

/// What the reader expects of a path.
const PATH: &str =
    "a path from the top whose parts are none of them empty, `.` or `..`, `.` for the top, or `**`";

/// Returns the refusal of the field at `field` of line `line`, where the reader expected `expected`.
const fn field(line: usize, field: &'static str, expected: &'static str) -> RecordingError {
    RecordingError::Field {
        line,
        field,
        expected,
    }
}

/// Returns what the reader returns of `given`, the error alone.
fn refusal(given: &str) -> Option<RecordingError> {
    Recording::read(given.as_bytes()).err()
}

/// Bytes that are not UTF-8, no line, a line that is not JSON and one that is no object are each refused, at their line.
///
/// Scenario: the reader is given the byte `0xFF`; nothing; one line feed; the example with a third line `{"path":` cut short; and the example with a blank second line, then with `[1]` as its second line.
///
/// Expected behavior:
/// - the byte is refused as not UTF-8; nothing and a lone line feed as no line;
/// - the cut line as not JSON at line 3, with the parser's words; the blank line as not JSON at line 2;
/// - `[1]` as no object at line 2.
#[test]
fn bytes_that_are_no_text_no_line_and_lines_that_are_no_object_are_refused() {
    let mut lines: Vec<&str> = EXAMPLE.lines().collect();
    lines[2] = "{\"path\":";
    let cut = lines.join("\n");
    let blank = EXAMPLE.replacen('\n', "\n\n", 1);
    let array = EXAMPLE.replacen('\n', "\n[1]\n", 1);

    assert_eq!(
        Recording::read(&[0xFF]).err(),
        Some(RecordingError::NotText)
    );
    assert_eq!(refusal(""), Some(RecordingError::Empty));
    assert_eq!(refusal("\n"), Some(RecordingError::Empty));
    assert!(
        matches!(refusal(&cut), Some(RecordingError::NotJson { line: 3, said }) if !said.is_empty())
    );
    assert!(matches!(
        refusal(&blank),
        Some(RecordingError::NotJson { line: 2, .. })
    ));
    assert_eq!(
        refusal(&array),
        Some(RecordingError::NotAnObject { line: 2 })
    );
}

/// A version that the reader does not know is refused before any other field, version 0 among them, and the version that it reads in every spelling but the plain one.
///
/// Scenario: the first line's `format_version` is given as `2`, `"0"`, `"1"`, `0.0`, `1.0`, `-0`, `null` and left out, each on a line that lacks `producer` too; as `2` on a line followed by one that is not JSON; and the page's example is given with `format_version` `0`, as a recorder wrote it before the format moved to `1`.
///
/// Expected behavior:
/// - each is refused for its version, holding what the line gave: `2`, `"0"`, `"1"`, `0.0`, `1.0`, `-0.0`, `null`, and `nothing` where it was left out;
/// - the version `2` is refused before the later line is read, so not as a line that is not JSON;
/// - the example of version `0` is refused for its version, `0`, in the words below.
#[test]
fn a_version_that_the_reader_does_not_know_is_refused_before_any_other_field() {
    let given = |version: Option<Value>| {
        let text = planted(1, |value| {
            let fields = value.as_object_mut().unwrap();
            fields.remove("producer");
            match version {
                Some(version) => fields.insert("format_version".to_owned(), version),
                None => fields.remove("format_version"),
            };
        });
        refusal(&text)
    };
    let raw = |spelling: &str| {
        refusal(&EXAMPLE.replacen(
            "\"format_version\":1",
            &format!("\"format_version\":{spelling}"),
            1,
        ))
    };

    assert_eq!(
        given(Some(json!(2))),
        Some(RecordingError::UnknownVersion("2".to_owned()))
    );
    assert_eq!(
        given(Some(json!("0"))),
        Some(RecordingError::UnknownVersion("\"0\"".to_owned()))
    );
    assert_eq!(
        given(Some(json!("1"))),
        Some(RecordingError::UnknownVersion("\"1\"".to_owned()))
    );
    assert_eq!(
        raw("0.0"),
        Some(RecordingError::UnknownVersion("0.0".to_owned()))
    );
    assert_eq!(
        raw("1.0"),
        Some(RecordingError::UnknownVersion("1.0".to_owned()))
    );
    assert_eq!(
        raw("-0"),
        Some(RecordingError::UnknownVersion("-0.0".to_owned()))
    );
    assert_eq!(
        given(Some(Value::Null)),
        Some(RecordingError::UnknownVersion("null".to_owned()))
    );
    assert_eq!(
        given(None),
        Some(RecordingError::UnknownVersion("nothing".to_owned()))
    );
    let first = planted(1, |value| value["format_version"] = json!(2));
    let first = first.lines().next().unwrap_or_default();
    assert_eq!(
        refusal(&format!("{first}\n{{\"path\":\n")),
        Some(RecordingError::UnknownVersion("2".to_owned()))
    );
    assert_eq!(
        raw("0").map(|refused| refused.to_string()),
        Some("The recording states `format_version` 0, and this reader reads version 1. Read the recording with a reader of its own version.".to_owned())
    );
}

/// A line of 64 levels is read, and one of 65 is refused for its depth before its version, on any line.
///
/// Scenario: the example's first line gains a field `seen` that nests lists 63 levels deep, then 64; the second, with `format_version` 9 too; and a later line, the line of `**`, gains one 64 deep.
///
/// Expected behavior:
/// - the line of 64 levels is read as the example;
/// - the first line of 65 levels, whose version is 9, is refused for its depth at line 1, not for its version;
/// - the later line of 65 levels is refused for its depth at line 5.
#[test]
fn a_line_of_64_levels_is_read_and_one_of_65_refused_before_its_version() {
    let nested = |levels: usize| format!("{}{}", "[".repeat(levels), "]".repeat(levels));
    let first = |levels: usize, version: u32| {
        EXAMPLE.replacen(
            "{\"format_version\":1,",
            &format!(
                "{{\"seen\":{},\"format_version\":{version},",
                nested(levels)
            ),
            1,
        )
    };
    let later = EXAMPLE.replacen(
        "{\"path\":\"**\"",
        &format!("{{\"seen\":{},\"path\":\"**\"", nested(64)),
        1,
    );

    assert_eq!(
        Recording::read(first(63, 1).as_bytes()).map(|read| read.name),
        Ok("r7".to_owned())
    );
    assert_eq!(
        refusal(&first(64, 9)),
        Some(RecordingError::TooDeep { line: 1 })
    );
    assert_eq!(refusal(&later), Some(RecordingError::TooDeep { line: 5 }));
}

/// Each field of the first line that is missing or holds what the format does not give it is refused at that field.
///
/// Scenario: on the first line, `producer`, `name` and `commit` are each emptied and each left out; `whole` is given as `"yes"` and left out; `actors` is given as an object and left out; and the first actor is given as no key, as two keys, as `run` holding `false`, as a test of path `..`, as a folder of path `**`, as a file of path `a//b`, and as a test and a file of path `.`.
///
/// Expected behavior:
/// - each text is refused at its field as not a text that is not empty;
/// - `whole`, given or left out, is refused as not `true` or `false`; `actors`, given or left out, as not a list of actors;
/// - each actor is refused at `actors` as not an object of one key.
#[test]
fn a_field_of_the_first_line_missing_or_outside_its_values_is_refused_at_that_field() {
    let at = |plant: &dyn Fn(&mut Value)| refusal(&planted(1, plant));
    let actor = |given: Value| at(&|value: &mut Value| value["actors"][0] = given.clone());

    for key in ["producer", "name", "commit"] {
        assert_eq!(
            at(&|value: &mut Value| value[key] = json!("")),
            Some(field(1, key, TEXT))
        );
        assert_eq!(
            at(&|value: &mut Value| {
                value.as_object_mut().unwrap().remove(key);
            }),
            Some(field(1, key, TEXT))
        );
    }
    let without = |key: &str| {
        at(&|value: &mut Value| {
            value.as_object_mut().unwrap().remove(key);
        })
    };
    let whole = Some(field(1, "whole", "`true` or `false`"));
    let actors = Some(field(1, "actors", "a list of actors"));
    assert_eq!(
        at(&|value: &mut Value| value["whole"] = json!("yes")),
        whole
    );
    assert_eq!(without("whole"), whole);
    assert_eq!(at(&|value: &mut Value| value["actors"] = json!({})), actors);
    assert_eq!(without("actors"), actors);
    for given in [
        json!({}),
        json!({ "test": "t.py", "file": "t.py" }),
        json!({ "run": false }),
        json!({ "test": ".." }),
        json!({ "folder": "**" }),
        json!({ "file": "a//b" }),
        json!({ "test": "." }),
        json!({ "file": "." }),
    ] {
        assert_eq!(actor(given), Some(field(1, "actors", ACTOR)));
    }
}

/// Each field of a path's line that is missing or holds what the format does not give it is refused at that field and line.
///
/// Scenario: the second line's `path` is left out, then given as `shop/./prices.yaml` and as `/shop`; its `opened` is given as `3`, as `[-1]` and as `[1.5]`.
///
/// Expected behavior:
/// - each path is refused at `path` of line 2, as not a path from the top;
/// - each `opened` is refused at `opened` of line 2, as not a list of whole numbers.
#[test]
fn a_field_of_a_path_s_line_missing_or_outside_its_values_is_refused_at_that_field() {
    let at = |plant: &dyn Fn(&mut Value)| refusal(&planted(2, plant));

    assert_eq!(
        at(&|value: &mut Value| {
            value.as_object_mut().unwrap().remove("path");
        }),
        Some(field(2, "path", PATH))
    );
    for path in ["shop/./prices.yaml", "/shop"] {
        assert_eq!(
            at(&|value: &mut Value| value["path"] = json!(path)),
            Some(field(2, "path", PATH))
        );
    }
    for opened in [json!(3), json!([-1]), json!([1.5])] {
        assert_eq!(
            at(&|value: &mut Value| value["opened"] = opened.clone()),
            Some(field(2, "opened", "a list of whole numbers"))
        );
    }
}

/// A use that names a place past the actors, and a path on two lines, do not hold together and are refused at the later line.
///
/// Scenario: the line of `**` names place `4` among the example's four actors, then place `3`; and the example gains a sixth line that names `shop/plugins` again.
///
/// Expected behavior:
/// - place `4` is refused at line 5, at `4`, as a place that `actors` does not hold; place `3`, the last, is read;
/// - the path given twice is refused at line 6, at `shop/plugins`, as a path that stands on two lines.
#[test]
fn a_place_past_the_actors_and_a_path_on_two_lines_are_refused() {
    let place = |given: u32| {
        Recording::read(
            EXAMPLE
                .replacen("\"listed\":[2]", &format!("\"listed\":[{given}]"), 1)
                .as_bytes(),
        )
    };
    let twice = format!("{EXAMPLE}{{\"path\":\"shop/plugins\",\"checked\":[1]}}\n");

    assert_eq!(
        place(4).err(),
        Some(RecordingError::Unheld {
            line: 5,
            name: "4".to_owned(),
            expected: "each place of a use is one that `actors` holds",
        })
    );
    assert!(place(3).is_ok());
    assert_eq!(
        refusal(&twice),
        Some(RecordingError::Unheld {
            line: 6,
            name: "shop/plugins".to_owned(),
            expected: "a path stands on one line alone",
        })
    );
}
