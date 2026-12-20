// SPDX-License-Identifier: MIT OR Apache-2.0
//! A decision's record as read: every field, the fields a reader does not know, the version, the depth, and the values of each field.

use serde_json::{Value, json};

use super::example::{EVERYTHING, EXAMPLE, everything, example, planted};
use crate::{Decided, Decision, DecisionError, Tested, TestedBy, Unnarrowed, UnnarrowedBy};

/// What the reader expects of a text.
const TEXT: &str = "a text that is not empty";

/// Returns the refusal of the field at `field`, where the reader expected `expected`.
const fn field(field: &'static str, expected: &'static str) -> DecisionError {
    DecisionError::Field { field, expected }
}

/// A narrowed decision with every field is read as the page states each.
///
/// Scenario: the example decision's record of the page, which holds every field of a record and of a test's record, is read.
///
/// Expected behavior:
/// - the decision is exactly the one that the example states: its producer; its base, `origin/main` as the remote's default branch, of the one merge base `c1`, in a history that is not cut; its commit; its two changed paths; its recording `r7`, of a run at `c1`; and its one test, `tests/test_rates.py`, owed because it is `reached`, with the sentence it says.
#[test]
fn a_narrowed_decision_with_every_field_is_read_as_the_page_states_each() {
    let read = Decision::read(EXAMPLE);

    assert_eq!(read, Ok(example()));
}

/// A decision of everything is read with each of its grounds, and with no recording where none was given.
///
/// Scenario: a made-up decision `everything` with no `recording`, whose two grounds are given `unrecorded` first and `input` second, is read.
///
/// Expected behavior:
/// - the decision has no recording, the one changed path `uv.lock`, and decides everything on the two grounds, `input` then `unrecorded`, each with its sentence.
#[test]
fn a_decision_of_everything_is_read_with_each_of_its_grounds() {
    let read = Decision::read(EVERYTHING);

    assert_eq!(read, Ok(everything()));
}

/// A change that touches no path, and a narrowed decision that owes no test, are read.
///
/// Scenario: the example is read with `changed` an empty list and `tests` an empty list.
///
/// Expected behavior:
/// - the decision has no changed path and is narrowed to no test.
#[test]
fn a_change_that_touches_nothing_and_owes_no_test_is_read() {
    let line = planted(EXAMPLE, |value| {
        value["changed"] = json!([]);
        value["tests"] = json!([]);
    });
    let mut expected = example();
    expected.changed = Vec::new();
    expected.decided = Decided::Narrowed(Vec::new());

    let read = Decision::read(&line);

    assert_eq!(read, Ok(expected));
}

/// Each word of `by` that the page lists is read, of a test and of a ground.
///
/// Scenario: the members are the four words of a test's record, `changed`, `reached`, `recorded` and `stage`, each given to the example's one test, and the eight words of a ground, `input`, `unparsed`, `unread`, `recorded`, `stage`, `ceiling`, `unrecorded` and `asked`, each given as the one ground of the made-up decision of everything, which says `A ground.`.
///
/// Expected behavior:
/// - each of the four is read as its own word, in the example's one test;
/// - each of the eight is read as its own word, in the decision's one ground.
#[test]
fn each_word_of_by_that_the_page_lists_is_read_of_a_test_and_of_a_ground() {
    let tested = [
        ("changed", TestedBy::Changed),
        ("reached", TestedBy::Reached),
        ("recorded", TestedBy::Recorded),
        ("stage", TestedBy::Stage),
    ];
    let unnarrowed = [
        ("input", UnnarrowedBy::Input),
        ("unparsed", UnnarrowedBy::Unparsed),
        ("unread", UnnarrowedBy::Unread),
        ("recorded", UnnarrowedBy::Recorded),
        ("stage", UnnarrowedBy::Stage),
        ("ceiling", UnnarrowedBy::Ceiling),
        ("unrecorded", UnnarrowedBy::Unrecorded),
        ("asked", UnnarrowedBy::Asked),
    ];

    for (word, by) in tested {
        let line = planted(EXAMPLE, |value| value["tests"][0]["by"] = json!(word));
        let mut expected = example();
        expected.decided = Decided::Narrowed(vec![Tested {
            path: "tests/test_rates.py".to_owned(),
            by,
            says: "`tests/test_rates.py` may reach `shop/rates.py`.".to_owned(),
            chain: None,
        }]);
        assert_eq!(Decision::read(&line), Ok(expected), "{word}");
    }
    for (word, by) in unnarrowed {
        let line = planted(EVERYTHING, |value| {
            value["grounds"] = json!([{ "by": word, "says": "A ground." }]);
        });
        let mut expected = everything();
        expected.decided = Decided::Everything {
            grounds: vec![Unnarrowed {
                by,
                says: "A ground.".to_owned(),
                paths: Vec::new(),
            }],
            at_least: None,
        };
        assert_eq!(Decision::read(&line), Ok(expected), "{word}");
    }
}

/// A reader ignores a field that it does not know, in every object of a decision's record.
///
/// Scenario: the example gains a field `planted` in the record itself and in its test's record; the made-up decision of everything gains one in its first ground.
///
/// Expected behavior:
/// - the two decisions read are exactly the example's and the made-up one's.
#[test]
fn a_reader_ignores_a_field_that_it_does_not_know_in_every_object() {
    let narrowed = planted(EXAMPLE, |value| {
        for pointer in ["", "/tests/0"] {
            let object = value.pointer_mut(pointer).unwrap().as_object_mut().unwrap();
            object.insert("planted".to_owned(), json!({ "any": [1] }));
        }
    });
    let whole = planted(EVERYTHING, |value| {
        value["grounds"][0]["planted"] = json!(true);
    });

    let read = (Decision::read(&narrowed), Decision::read(&whole));

    assert_eq!(read, (Ok(example()), Ok(everything())));
}

/// A reader refuses a version that it does not know before any other field, and reads version 1 in its plain spelling alone.
///
/// Scenario: the example is read with `format_version` given as `0`, the version that this format held before 1, `2`, the text `"1"`, `-1`, `0.5`, `null` and `4294967296`, and with none; then with `0` and no `producer`; then with the version written into the line as `1.0`, `1e0` and `10e-1`.
///
/// Expected behavior:
/// - each of the eight is refused as an unknown version, holding what the record gave: `0`, `2`, `"1"`, `-1`, `0.5`, `null`, `4294967296` and `nothing`;
/// - the record of version `0` with no producer is refused for its version, and not for the field;
/// - each of the three spellings that is not plain is refused as an unknown version, holding the number as the parser reads it: `1.0`, each time.
#[test]
fn a_reader_refuses_a_version_that_it_does_not_know_before_any_other_field() {
    let given = |version: Option<Value>| {
        planted(EXAMPLE, |value| {
            let object = value.as_object_mut().unwrap();
            match version {
                Some(version) => object.insert("format_version".to_owned(), version),
                None => object.remove("format_version"),
            };
        })
    };
    let versions = [
        (Some(json!(0)), "0"),
        (Some(json!(2)), "2"),
        (Some(json!("1")), "\"1\""),
        (Some(json!(-1)), "-1"),
        (Some(json!(0.5)), "0.5"),
        (Some(Value::Null), "null"),
        (Some(json!(4_294_967_296_u64)), "4294967296"),
        (None, "nothing"),
    ];
    let unknown_and_bare = planted(EXAMPLE, |value| {
        value["format_version"] = json!(0);
        value.as_object_mut().unwrap().remove("producer");
    });
    let spelt = |spelling: &str| {
        EXAMPLE.replacen(
            "\"format_version\":1",
            &format!("\"format_version\":{spelling}"),
            1,
        )
    };
    let spellings = [("1.0", "1.0"), ("1e0", "1.0"), ("10e-1", "1.0")];

    for (version, shown) in versions {
        assert_eq!(
            Decision::read(&given(version)),
            Err(DecisionError::UnknownVersion(shown.to_owned())),
            "{shown}"
        );
    }
    assert_eq!(
        Decision::read(&unknown_and_bare),
        Err(DecisionError::UnknownVersion("0".to_owned()))
    );
    for (spelling, shown) in spellings {
        assert_eq!(
            Decision::read(&spelt(spelling)),
            Err(DecisionError::UnknownVersion(shown.to_owned())),
            "{spelling}"
        );
    }
}

/// A reader reads a decision's record that nests 64 levels, and refuses one that nests 65 for its depth, before its version.
///
/// Scenario: the example gains a field that nests lists so that the record nests 64 levels, its own object counted; then one more level, with the version also made `0`.
///
/// Expected behavior:
/// - the record of 64 levels is read as the example;
/// - the record of 65 levels is refused for its depth, and not for its version.
#[test]
fn a_reader_reads_64_levels_and_refuses_65_before_the_version() {
    let nested = |levels: usize, version: u64| {
        let deep = format!("{}{}", "[".repeat(levels - 1), "]".repeat(levels - 1));
        EXAMPLE.replacen(
            "{\"format_version\":1,",
            &format!("{{\"format_version\":{version},\"planted\":{deep},"),
            1,
        )
    };

    let read = (
        Decision::read(&nested(64, 1)),
        Decision::read(&nested(65, 0)),
    );

    assert_eq!(read, (Ok(example()), Err(DecisionError::TooDeep)));
}

/// A line that is not JSON, or not an object, is refused as such.
///
/// Scenario: the members are the line `nope` and the line `[1]`.
///
/// Expected behavior:
/// - `nope` is refused as no JSON, in the parser's words, `expected ident at line 1 column 2`;
/// - `[1]` is refused as no object.
#[test]
fn a_line_that_is_not_json_or_not_an_object_is_refused_as_such() {
    let read = (Decision::read("nope"), Decision::read("[1]"));

    assert_eq!(
        read,
        (
            Err(DecisionError::NotJson(
                "expected ident at line 1 column 2".to_owned()
            )),
            Err(DecisionError::NotAnObject)
        )
    );
}

/// Returns `line` with the value at the pointer `at` replaced by `given`, or taken away where `given` is none.
fn plant(line: &str, at: &str, given: Option<Value>) -> String {
    planted(line, |value| match given {
        None => {
            let (parent, key) = at.rsplit_once('/').unwrap();
            value
                .pointer_mut(parent)
                .unwrap()
                .as_object_mut()
                .unwrap()
                .remove(key);
        }
        Some(given) => *value.pointer_mut(at).unwrap() = given,
    })
}

/// Each part of `base` and of `recording` that is missing or outside its values is refused at its field, by its path in the record, as a run's record refuses a part of its base.
///
/// Scenario: the members are, each planted alone in the example: `base.asked` empty; `base.from` the word `asked`; `base.commits` empty; no `base.shallow`; `recording.name` empty; and no `recording.commit`.
///
/// Expected behavior:
/// - each is refused at its field, with what the reader expected there, as the list in the body gives beside each plant.
#[test]
fn each_part_of_the_base_and_the_recording_is_refused_at_its_field() {
    let parts: [(&str, Option<Value>, DecisionError); 6] = [
        ("/base/asked", Some(json!("")), field("base.asked", TEXT)),
        (
            "/base/from",
            Some(json!("asked")),
            field("base.from", "`option` or `default`"),
        ),
        (
            "/base/commits",
            Some(json!([])),
            field("base.commits", "a list of one text or more"),
        ),
        (
            "/base/shallow",
            None,
            field("base.shallow", "`true` or `false`"),
        ),
        (
            "/recording/name",
            Some(json!("")),
            field("recording.name", TEXT),
        ),
        ("/recording/commit", None, field("recording.commit", TEXT)),
    ];

    for (at, given, refused) in parts {
        assert_eq!(
            Decision::read(&plant(EXAMPLE, at, given)),
            Err(refused),
            "{at}"
        );
    }
}

/// A field that is missing, or whose value is not one that the page gives it, is refused at that field.
///
/// Scenario: the members are each field of section 9's tables in turn: missing (`None` in the list) where it is always present, or given a value of another type, an empty text, or a word outside its set, `base` and `recording` each as the text that version 0 gave; each planted alone in the example, or in the made-up decision of everything for a ground's fields.
///
/// Expected behavior:
/// - each is refused at its field, with what the reader expected there, as the list in the body gives beside each plant.
#[test]
fn a_field_missing_or_outside_its_values_is_refused_at_that_field() {
    let texts = "a list of texts that are not empty";
    let objects = "a list of objects";
    let words = "`changed`, `reached`, `recorded`, `unrecorded` or `stage`";
    let grounds =
        "`input`, `unparsed`, `unread`, `recorded`, `stage`, `ceiling`, `unrecorded` or `asked`";
    let narrowed: [(&str, Option<Value>, DecisionError); 15] = [
        ("/producer", None, field("producer", TEXT)),
        ("/base", Some(json!("c1")), field("base", "an object")),
        ("/commit", Some(json!(7)), field("commit", TEXT)),
        ("/changed", None, field("changed", texts)),
        ("/changed", Some(json!("uv.lock")), field("changed", texts)),
        ("/changed/0", Some(json!("")), field("changed", texts)),
        ("/changed/0", Some(json!(1)), field("changed", texts)),
        (
            "/recording",
            Some(json!("r7")),
            field("recording", "an object"),
        ),
        (
            "/decision",
            Some(json!("partial")),
            field("decision", "`narrowed` or `everything`"),
        ),
        ("/tests", Some(json!({})), field("tests", objects)),
        (
            "/tests/0",
            Some(json!("tests/test_rates.py")),
            field("tests", objects),
        ),
        ("/tests/0/path", Some(json!("")), field("tests.path", TEXT)),
        (
            "/tests/0/by",
            Some(json!("graph")),
            field("tests.by", words),
        ),
        ("/tests/0/by", None, field("tests.by", words)),
        ("/tests/0/says", Some(json!("")), field("tests.says", TEXT)),
    ];
    let whole: [(&str, Option<Value>, DecisionError); 3] = [
        ("/grounds", Some(json!(1)), field("grounds", objects)),
        (
            "/grounds/0/by",
            Some(json!("full")),
            field("grounds.by", grounds),
        ),
        ("/grounds/0/says", None, field("grounds.says", TEXT)),
    ];
    for (at, given, refused) in narrowed {
        assert_eq!(
            Decision::read(&plant(EXAMPLE, at, given)),
            Err(refused),
            "{at}"
        );
    }
    for (at, given, refused) in whole {
        assert_eq!(
            Decision::read(&plant(EVERYTHING, at, given)),
            Err(refused),
            "{at}"
        );
    }
}

/// A value outside its set is refused before what does not hold together.
///
/// Scenario: the made-up decision of everything gains `tests`, which 9.4 refuses, whose one test's `by` is `graph`, a word outside its set.
///
/// Expected behavior:
/// - the record is refused at `tests.by`, and not for 9.4.
#[test]
fn a_value_outside_its_set_is_refused_before_what_does_not_hold_together() {
    let line = planted(EVERYTHING, |value| {
        value["tests"] = json!([{ "path": "tests/test_a.py", "by": "graph", "says": "A test." }]);
    });

    let read = Decision::read(&line);

    assert_eq!(
        read,
        Err(field(
            "tests.by",
            "`changed`, `reached`, `recorded`, `unrecorded` or `stage`"
        ))
    );
}

/// A reader does not rely on the order of `changed`, `tests` or `grounds`.
///
/// Scenario: a narrowed decision whose `changed` lists `uv.lock` before `shop/rates.py` and whose tests list `tests/test_rates.py` before `tests/test_a.py`, and the made-up decision of everything with its two grounds in the other order, are read.
///
/// Expected behavior:
/// - the narrowed decision holds its changed paths and its tests in the order of their paths;
/// - the decision of everything is the made-up one, its grounds in the order of their words.
#[test]
fn a_reader_does_not_rely_on_the_order_of_changed_tests_or_grounds() {
    let narrowed = planted(EXAMPLE, |value| {
        value["changed"] = json!(["uv.lock", "shop/rates.py"]);
        value["tests"]
            .as_array_mut()
            .unwrap()
            .push(json!({ "path": "tests/test_a.py", "by": "stage", "says": "Always run." }));
    });
    let whole = planted(EVERYTHING, |value| {
        value["grounds"].as_array_mut().unwrap().reverse();
    });
    let mut expected = example();
    expected.decided = Decided::Narrowed(vec![
        Tested {
            path: "tests/test_a.py".to_owned(),
            by: TestedBy::Stage,
            says: "Always run.".to_owned(),
            chain: None,
        },
        Tested {
            path: "tests/test_rates.py".to_owned(),
            by: TestedBy::Reached,
            says: "`tests/test_rates.py` may reach `shop/rates.py`.".to_owned(),
            chain: None,
        },
    ]);

    let read = (Decision::read(&narrowed), Decision::read(&whole));

    assert_eq!(read, (Ok(expected), Ok(everything())));
}
