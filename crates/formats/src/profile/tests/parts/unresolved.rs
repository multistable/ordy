// SPDX-License-Identifier: MIT OR Apache-2.0
//! The graph's digest and the calls whose names their files do not work out: as they are written, read back and refused (2.17, sections 11 and 12 of `docs/spec/profile.md`).

use serde_json::{Value, json};

use crate::profile::tests::example::{example, expected_at, meets, planted, whole};
use crate::{Bounded, Profile, UnresolvedCall};

/// The list of the calls not worked out, by its path in a profile.
const UNRESOLVED: &str = "unresolved";

/// Returns a call as a profile's line writes one: its `path`, its `line`, what is `called` and how many `tests` reach it.
fn call(path: &str, line: u64, called: &str, tests: u64) -> Value {
    json!({ "path": path, "line": line, "called": called, "tests": tests })
}

/// The digest is written after the revision and the calls not worked out last, each call with its path, its line, what is called and its tests, and the profile reads back as it was written.
///
/// Scenario: the example's profile is given two calls of one file, on lines 3 and 12, the second reached by the example's one test file, and a third of a later file on line 4294967296, one past the largest number of 32 bits. It is written as its value, held to the committed schema, and read.
///
/// Expected behavior:
/// - the profile's keys are in the page's order, `digest` after `revision` and `unresolved` last;
/// - `unresolved` is exactly the value below: `count`, `total`, `truncated`, and under `calls` each call's `path`, `line`, `called` and `tests`;
/// - the value meets the committed schema, and reads back as the profile that was written, its last line whole.
#[test]
fn the_digest_and_each_call_not_worked_out_are_written_in_the_page_s_order_and_read_back() {
    let made = |path: &str, line, called: &str, tests| UnresolvedCall {
        path: path.to_owned(),
        line,
        called: called.to_owned(),
        tests,
    };
    let mut profile = example();
    profile.unresolved = Bounded::of(vec![
        made("billing/totals.py", 3, "patch", 0),
        made("billing/totals.py", 12, "importlib.import_module", 1),
        made("legacy/old.py", 1 << 32, "python", 0),
    ]);

    let value = profile.value();

    let keys: Vec<&String> = value.as_object().unwrap().keys().collect();
    assert_eq!(
        keys,
        [
            "format_version",
            "producer",
            "revision",
            "digest",
            "files",
            "roots",
            "imports",
            "cycles",
            "unread",
            "unresolved"
        ]
    );
    assert_eq!(
        value["unresolved"].to_string(),
        r#"{"count":3,"total":3,"truncated":false,"calls":[{"path":"billing/totals.py","line":3,"called":"patch","tests":0},{"path":"billing/totals.py","line":12,"called":"importlib.import_module","tests":1},{"path":"legacy/old.py","line":4294967296,"called":"python","tests":0}]}"#
    );
    assert!(meets(&value));
    assert_eq!(Profile::read(&value), Ok(profile));
}

/// A reader refuses a digest that is not 64 hexadecimal digits in small letters, and the committed schema refuses it too.
///
/// Scenario: the example's profile is read with its digest absent, of 63 digits, in capitals, holding a `g`, and as a number.
///
/// Expected behavior:
/// - each is refused at `digest`, and none meets the committed schema.
#[test]
fn a_reader_refuses_a_digest_of_another_form() {
    let digits = "0123456789abcdef".repeat(4);
    let unwritten = [
        None,
        Some(json!("0123456789abcdef".repeat(4).replacen('0', "", 1))),
        Some(json!(digits.to_uppercase())),
        Some(json!(digits.replace('f', "g"))),
        Some(json!(7)),
    ];

    for digest in unwritten {
        let plant = |profile: &mut Value| match &digest {
            Some(digest) => profile["digest"] = digest.clone(),
            None => {
                profile.as_object_mut().unwrap().remove("digest");
            }
        };
        assert!(expected_at("digest", plant).is_some(), "{digest:?}");
        assert!(!meets(&planted(plant)), "{digest:?}");
    }
}

/// A reader refuses calls not worked out that are not written as the page writes them, and a call that more tests reach than the graph holds test files.
///
/// Scenario: the example's profile is read with its calls changed one way at a time: two out of the order of their paths; two of one path out of the order of their lines; one call twice; one with an empty path, one with no `called`, one on line 0; the list absent; and the example's call reached by 2 tests, of a graph of 1 test file.
///
/// Expected behavior:
/// - the first three are refused at `unresolved`, for calls in the order of their paths, then of their lines, then of what is called, each once;
/// - the next four are refused there as no list of calls, and the committed schema refuses each of them;
/// - the call reached by 2 tests is refused there, for no more tests than `files.test` counts.
#[test]
fn a_reader_refuses_calls_not_worked_out_that_are_not_written_as_the_page_writes_them() {
    let ordered =
        "calls in the order of their paths, then of their lines, then of what is called, each once";
    let with = |calls: Vec<Value>| {
        move |profile: &mut Value| profile["unresolved"] = whole("calls", &json!(calls))
    };
    let first = call("billing/totals.py", 12, "patch", 1);
    let later = call("legacy/old.py", 1, "python", 0);

    assert_eq!(
        expected_at(UNRESOLVED, with(vec![later.clone(), first.clone()])),
        Some(ordered)
    );
    let earlier = call("billing/totals.py", 3, "patch", 1);
    assert_eq!(
        expected_at(UNRESOLVED, with(vec![first.clone(), earlier])),
        Some(ordered)
    );
    assert_eq!(
        expected_at(UNRESOLVED, with(vec![first.clone(), first.clone()])),
        Some(ordered)
    );
    let unwritten: [fn(&mut Value); 4] = [
        |profile| profile["unresolved"]["calls"][0]["path"] = json!(""),
        |profile| {
            profile["unresolved"]["calls"][0]
                .as_object_mut()
                .unwrap()
                .remove("called");
        },
        |profile| profile["unresolved"]["calls"][0]["line"] = json!(0),
        |profile| {
            profile.as_object_mut().unwrap().remove("unresolved");
        },
    ];
    for plant in unwritten {
        let refused = expected_at(UNRESOLVED, plant);
        assert!(
            refused.is_some_and(|expected| expected != ordered),
            "{refused:?}"
        );
        assert!(!meets(&planted(plant)));
    }
    assert_eq!(
        expected_at(UNRESOLVED, |profile: &mut Value| {
            profile["unresolved"]["calls"][0]["tests"] = json!(2);
        }),
        Some("calls each reached by no more tests than `files.test` counts")
    );
}
