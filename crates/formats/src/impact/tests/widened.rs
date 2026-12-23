// SPDX-License-Identifier: MIT OR Apache-2.0
//! The parts of `impact`'s result that say what to run first and what holds the rest, each present only where there is something to say (2.10, 3.7 and 3.8 of `docs/spec/impact.md`).

use serde_json::json;

use super::{reached, result, unrecorded, valid};
use crate::{OpenCall, SHOWN, Shown, Suite, Widened, WideningFile};

/// Returns the file at `path`, which one test reaches and one is left after, with a call on each line of `lines`, or not read whole where they are none.
fn file(path: &str, lines: Option<&[u64]>) -> WideningFile {
    let call = |line: &u64| OpenCall {
        line: *line,
        called: "import_module".to_owned(),
    };
    WideningFile {
        path: path.to_owned(),
        calls: lines.map(|lines| Shown::of(lines.iter().map(call).collect())),
        tests: 1,
        left: 1,
    }
}

/// A result holds `untouched`, `first` and `widened` only where the change is empty, a test is surely reached, and a test is owed for a load alone.
///
/// Scenario: a result that owes one test by a possible chain; one of an empty change, which owes none; and one that surely reaches one more test than a list holds, with one test owed for two files that may load any file, the first with a call and the second not read whole.
///
/// Expected behavior:
/// - the first holds none of the three fields, and `suite.certain` as 0; the second holds `untouched` as true;
/// - the third counts every test of `first`, holds the first 20 and says that the list is cut; its `widened` holds the count, the two sentences, and its files as a bounded part, the call by its line and what is called, and no `calls` for the file not read whole;
/// - each meets the committed schema.
#[test]
fn what_leads_and_what_holds_the_rest_stand_only_where_there_is_something_to_say() {
    let one = || vec![reached("test_a.py", None)];
    let plain = result(vec![unrecorded()], one());
    let mut empty = result(Vec::new(), Vec::new());
    empty.untouched = true;
    empty.causes = Shown::of(Vec::new());
    let mut full = result(vec![unrecorded()], one());
    let near = (0..=SHOWN).map(|at| format!("test_{at:02}.py"));
    full.first = Shown::of(near.collect());
    full.suite = Suite {
        total: 40,
        owed: 22,
        certain: 21,
    };
    full.widened = Some(Widened {
        tests: 1,
        says: "1 test.".to_owned(),
        fix: "Declare it.".to_owned(),
        files: Shown::of(vec![file("a.py", Some(&[7])), file("b.py", None)]),
    });

    let [plain, empty, full] = [plain, empty, full].map(|impact| impact.value());

    let held = |value: &serde_json::Value| {
        ["untouched", "first", "widened"].map(|field| value.get(field).is_some())
    };
    assert_eq!(held(&plain), [false, false, false]);
    assert_eq!(plain["suite"]["certain"], 0);
    assert_eq!(held(&empty), [true, false, false]);
    assert_eq!(empty["untouched"], true);
    assert_eq!(held(&full), [false, true, true]);
    let first = &full["first"];
    assert_eq!(
        (&first["count"], &first["total"], &first["truncated"]),
        (&json!(SHOWN), &json!(SHOWN + 1), &json!(true))
    );
    assert_eq!(first["tests"][0], "test_00.py");
    let calls = json!({
        "count": 1,
        "total": 1,
        "truncated": false,
        "calls": [{ "line": 7, "called": "import_module" }],
    });
    assert_eq!(
        full["widened"],
        json!({
            "tests": 1,
            "says": "1 test.",
            "fix": "Declare it.",
            "count": 2,
            "total": 2,
            "truncated": false,
            "files": [
                { "path": "a.py", "calls": calls, "tests": 1, "left": 1 },
                { "path": "b.py", "tests": 1, "left": 1 },
            ],
        })
    );
    for value in [&plain, &empty, &full] {
        assert!(valid(value), "{value}");
    }
}
