// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a decision's record holds together, 9.4 of the page: each statement planted alone, and the order in which they are refused.

use serde_json::json;

use super::example::{EVERYTHING, EXAMPLE, everything, example, planted};
use crate::{Decided, Decision, DecisionError, Tested, TestedBy};

/// Returns the refusal of 9.4 at `name`, where the statement asks `expected`.
fn unheld(name: &str, expected: &'static str) -> DecisionError {
    DecisionError::Unheld {
        name: name.to_owned(),
        expected,
    }
}

/// What 9.4 asks of a narrowed decision.
const NARROWED: &str = "a decision `narrowed` has `tests` and no `grounds`";

/// What 9.4 asks of a decision of everything.
const EVERYTHING_ASKS: &str = "a decision `everything` has `grounds`, one at least, and no `tests`";

/// A decision whose word does not agree with its tests and grounds is refused.
///
/// Scenario: the members are a narrowed decision with no `tests`, and with `grounds` beside its tests; a decision of everything with no `grounds`, with an empty list of grounds, and with `tests` beside its grounds.
///
/// Expected behavior:
/// - each narrowed one is refused at `narrowed`, where a decision `narrowed` has `tests` and no `grounds`;
/// - each of everything is refused at `everything`, where a decision `everything` has `grounds`, one at least, and no `tests`.
#[test]
fn a_decision_whose_word_does_not_agree_with_its_tests_and_grounds_is_refused() {
    let ground = json!([{ "by": "ceiling", "says": "Too many." }]);
    let narrowed = [
        planted(EXAMPLE, |value| {
            value.as_object_mut().unwrap().remove("tests");
        }),
        planted(EXAMPLE, |value| value["grounds"] = ground.clone()),
    ];
    let whole = [
        planted(EVERYTHING, |value| {
            value.as_object_mut().unwrap().remove("grounds");
        }),
        planted(EVERYTHING, |value| value["grounds"] = json!([])),
        planted(EVERYTHING, |value| value["tests"] = json!([])),
    ];

    for line in narrowed {
        assert_eq!(
            Decision::read(&line),
            Err(unheld("narrowed", NARROWED)),
            "{line}"
        );
    }
    for line in whole {
        assert_eq!(
            Decision::read(&line),
            Err(unheld("everything", EVERYTHING_ASKS)),
            "{line}"
        );
    }
}

/// A path of `changed` or of a test that does not name a file is refused, at each kind of part that 4.6 refuses.
///
/// Scenario: the members are the paths `shop//a.py`, `./shop/a.py`, `shop/../a.py`, `/shop/a.py`, `shop/a.py/` and `..`, each given as the example's first changed path, then as its one test's path.
///
/// Expected behavior:
/// - each is refused at the path, where each path of `changed` names a file;
/// - each is refused at the path, where each test's path names a file.
#[test]
fn a_path_of_changed_or_of_a_test_that_names_no_file_is_refused() {
    let paths = [
        "shop//a.py",
        "./shop/a.py",
        "shop/../a.py",
        "/shop/a.py",
        "shop/a.py/",
        "..",
    ];

    for path in paths {
        let changed = planted(EXAMPLE, |value| value["changed"][0] = json!(path));
        let tested = planted(EXAMPLE, |value| value["tests"][0]["path"] = json!(path));
        assert_eq!(
            Decision::read(&changed),
            Err(unheld(path, "each path of `changed` names a file")),
            "{path}"
        );
        assert_eq!(
            Decision::read(&tested),
            Err(unheld(path, "each test's path names a file")),
            "{path}"
        );
    }
}

/// A path that stands twice in `changed`, and two tests of one path, are refused.
///
/// Scenario: the example's `changed` gains `uv.lock` a second time; then its tests gain a second test of `tests/test_rates.py`, owed by another word.
///
/// Expected behavior:
/// - the first is refused at `uv.lock`, where no path stands twice in `changed`;
/// - the second is refused at `tests/test_rates.py`, where no two tests have one path.
#[test]
fn a_path_twice_in_changed_and_two_tests_of_one_path_are_refused() {
    let changed = planted(EXAMPLE, |value| {
        value["changed"]
            .as_array_mut()
            .unwrap()
            .push(json!("uv.lock"));
    });
    let tested = planted(EXAMPLE, |value| {
        value["tests"]
            .as_array_mut()
            .unwrap()
            .push(json!({ "path": "tests/test_rates.py", "by": "stage", "says": "Always run." }));
    });

    let read = (Decision::read(&changed), Decision::read(&tested));

    assert_eq!(
        read,
        (
            Err(unheld("uv.lock", "no path stands twice in `changed`")),
            Err(unheld("tests/test_rates.py", "no two tests have one path"))
        )
    );
}

/// A test whose path is a `conftest.py` is refused, and a file whose name only holds the word is read.
///
/// Scenario: the example's one test is given the path `tests/api/conftest.py`, then `conftest.py` at the top, then `tests/api/my_conftest.py`.
///
/// Expected behavior:
/// - the first two are refused at their path, where no test's path is a `conftest.py`;
/// - the third is read, with its one test of that path.
#[test]
fn a_test_whose_path_is_a_conftest_is_refused() {
    let given = |path: &str| planted(EXAMPLE, |value| value["tests"][0]["path"] = json!(path));
    let mut expected = example();
    expected.decided = Decided::Narrowed(vec![Tested {
        path: "tests/api/my_conftest.py".to_owned(),
        by: TestedBy::Reached,
        says: "`tests/test_rates.py` may reach `shop/rates.py`.".to_owned(),
        chain: None,
    }]);

    for path in ["tests/api/conftest.py", "conftest.py"] {
        assert_eq!(
            Decision::read(&given(path)),
            Err(unheld(path, "no test's path is a `conftest.py`")),
            "{path}"
        );
    }
    assert_eq!(
        Decision::read(&given("tests/api/my_conftest.py")),
        Ok(expected)
    );
}

/// What does not hold together is refused in the order of the doc: the decision's word, then `changed`, then the tests.
///
/// Scenario: a narrowed decision with no `tests` and a path twice in `changed`; then one whose `changed` names `a//b.py` and whose test is a `conftest.py`.
///
/// Expected behavior:
/// - the first is refused at `narrowed`;
/// - the second is refused at `a//b.py`.
#[test]
fn what_does_not_hold_together_is_refused_word_then_changed_then_tests() {
    let first = planted(EXAMPLE, |value| {
        value.as_object_mut().unwrap().remove("tests");
        value["changed"] = json!(["uv.lock", "uv.lock"]);
    });
    let second = planted(EXAMPLE, |value| {
        value["changed"] = json!(["a//b.py"]);
        value["tests"][0]["path"] = json!("conftest.py");
    });

    let read = (Decision::read(&first), Decision::read(&second));

    assert_eq!(
        read,
        (
            Err(unheld("narrowed", NARROWED)),
            Err(unheld("a//b.py", "each path of `changed` names a file"))
        )
    );
}

/// Each test owed at least, on a decision of everything, is held as a test of a narrowed decision is.
///
/// Scenario: the decision of everything given `at_least` as `tests/conftest.py` twice; as `a//../b.py`; as `tests/test_a.py` twice; and as `tests/test_a.py` alone, which holds together.
///
/// Expected behavior:
/// - the first is refused at `tests/conftest.py`, where no test's path is a `conftest.py`;
/// - the second at `a//../b.py`, where each test's path names a file;
/// - the third at `tests/test_a.py`, where no two tests have one path;
/// - the last is read, with that one test owed at least.
#[test]
fn each_test_owed_at_least_is_held_as_a_test_is() {
    let test = |path: &str| json!({ "path": path, "by": "reached", "says": "It may reach it." });
    let given = |paths: &[&str]| {
        let tests: Vec<serde_json::Value> = paths.iter().map(|path| test(path)).collect();
        planted(EVERYTHING, |value| value["at_least"] = json!(tests))
    };
    let conftest = "tests/conftest.py";
    let mut expected = everything();
    if let Decided::Everything { at_least, .. } = &mut expected.decided {
        *at_least = Some(vec![Tested {
            path: "tests/test_a.py".to_owned(),
            by: TestedBy::Reached,
            says: "It may reach it.".to_owned(),
            chain: None,
        }]);
    }

    let read = [
        given(&[conftest, conftest]),
        given(&["a//../b.py"]),
        given(&["tests/test_a.py", "tests/test_a.py"]),
    ]
    .map(|line| Decision::read(&line));

    assert_eq!(
        read,
        [
            Err(unheld(conftest, "no test's path is a `conftest.py`")),
            Err(unheld("a//../b.py", "each test's path names a file")),
            Err(unheld("tests/test_a.py", "no two tests have one path")),
        ]
    );
    assert_eq!(Decision::read(&given(&["tests/test_a.py"])), Ok(expected));
}
