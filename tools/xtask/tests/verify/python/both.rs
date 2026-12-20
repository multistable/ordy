// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two runs of the member's tests, on the environment's Python and on the
//! oldest, held against each other: each was on the Python that it was started
//! for, both held the same cases, and a fault of one never hides a fault of
//! the other.

use xtask::finding::Exit;

use crate::fake::{Fake, PYTEST_REPORT, exits, heads, run, tool_lines};
use crate::python::floor::{REPORT, stating};
use crate::python::{OLDEST_SUITE, SUITE, asked, planted, replayed, said};

/// The member tested on 3.15.2 and on 3.11.18, each run ending as its exit,
/// its counts and the cases of its report say.
fn twice(newest: (i32, &str, &str), oldest: (i32, &str, &str)) -> Fake {
    let report = |cases: &str| {
        format!("<testsuites><testsuite name=\"pytest\">{cases}</testsuite></testsuites>")
    };
    stating("\">=3.11\"")
        .answering(SUITE, exits(newest.0, &said("3.15.2", newest.1)))
        .with_file(PYTEST_REPORT.0, &report(newest.2))
        .answering(OLDEST_SUITE, exits(oldest.0, &said("3.11.18", oldest.1)))
        .with_file(REPORT, &report(oldest.2))
}

/// A case of a report: the test `name` of `class` in `tests/test_one.py`,
/// with what pytest wrote inside it.
fn case(class: &str, name: &str, inside: &str) -> String {
    format!(
        r#"<testcase classname="tests.test_one{class}" name="{name}" file="tests/test_one.py" line="3">{inside}</testcase>"#
    )
}

/// What pytest writes inside the case of a test that failed with `message`,
/// raised at `place`.
fn failed(message: &str, place: &str) -> String {
    format!(r#"<failure message="{message}">{place}: AssertionError</failure>"#)
}

/// A run on another Python than the one that it was started for is a failed tool, and nothing it found is taken.
///
/// Scenario: the tests pass on both Pythons by their counts and their reports.
/// In turn: the run started for 3.11 says that it was on 3.14.10, as the
/// `pytest` of `PATH` does where uv installs none; the run started for the
/// environment's 3.15.2 says 3.14.10; the run started for 3.11 says 3.14.10,
/// and one test failed there; and a run that passes names no Python.
///
/// Expected behavior:
/// - each ends with one failed tool and no finding;
/// - the first three say which Python ran, and which was to run;
/// - the last says that what ran is unknown.
#[test]
fn a_run_on_another_python_than_it_was_started_for_is_a_failed_tool_and_no_finding() {
    let passed = "1 passed in 0.01s";
    let elsewhere = |own: &str, folder: &str| {
        format!(
            "tool `pytest` failed: `uv run pytest` ran on Python 3.14.10, and was started for Python {own}, so what the member's suite does there is unknown. — fix: Remove `/r/target/xtask/venv/{folder}`, the environment that uv keeps for that Python and makes anew, and run `cargo xtask verify` again."
        )
    };
    let whole = case("", "test_one", "");
    let fault = case(
        "",
        "test_one",
        &failed("assert 1 == 2", "tests/test_one.py:3"),
    );
    for (key, answer, oldest, failure) in [
        (
            OLDEST_SUITE,
            exits(0, &said("3.14.10", passed)),
            &whole,
            elsewhere("3.11", "python-3.11"),
        ),
        (
            SUITE,
            exits(0, &said("3.14.10", passed)),
            &whole,
            elsewhere("3.15.2", "python"),
        ),
        (
            OLDEST_SUITE,
            exits(1, &said("3.14.10", "1 failed in 0.01s")),
            &fault,
            elsewhere("3.11", "python-3.11"),
        ),
        (
            OLDEST_SUITE,
            exits(0, "1 passed in 0.01s\n"),
            &whole,
            "tool `pytest` failed: `uv run pytest` named no Python on Python 3.11, the oldest that the package supports, so what the member's suite ran is unknown. — fix: Run `PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/r/target/xtask/site/python' ORDY_TEST_PROGRAM='/r/target/xtask/program/debug/ordy' uv run --isolated --python 3.11 pytest -v` in `python`, and remove what keeps it from printing the Python that it runs on above its tests and their counts below them, and from writing its report.".to_owned(),
        ),
    ] {
        let fake = twice((0, passed, &whole), (0, passed, oldest)).answering(key, answer);

        let run = run("verify --tests", &fake);

        assert_eq!(run.out, Vec::<String>::new());
        assert_eq!(tool_lines(&run.err), [failure]);
        assert_eq!(run.exit, Exit::ToolFailed);
    }
}

/// A test that one Python alone holds is a finding that names it, and the Python that never ran it.
///
/// Scenario: a test file is added with two tests, the second of them under
/// `if sys.version_info >= (3, 12):`. Both runs pass.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started as the real run started it;
/// - the one finding is at the test file, names the second test, the Python
///   that ran it and the one that did not, and says how a test asks for a
///   Python.
#[test]
fn a_test_that_one_python_alone_holds_is_a_finding_that_names_it() {
    let case = planted(include_str!("../cases/python/newer.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(
        run.out,
        [
            "[pytest] python/tests/test_planted.py:1: The suite ran `tests/test_planted.py::test_planted_on_newer_pythons` on Python 3.14.10 and not on Python 3.11. — fix: Let each of them run on both; a test that is for one version asks for that Python by the fixture `python` of `python/tests/conftest.py`, and a case whose id holds the version of its Python, or an address, is given an id that every run spells alike."
        ]
    );
}

/// A test that a class inherits from another file's is a case of the test file that ran it.
///
/// Scenario: a test file is added with two classes, the second of them under
/// `if sys.version_info >= (3, 12):`, and each inherits its one test from a
/// class of another file, which pytest's report names for both. Both runs
/// pass.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started as the real run started it;
/// - the one finding is at the test file, and names the second class's test:
///   the newer Python alone ran it.
#[test]
fn a_test_inherited_from_another_file_is_a_case_of_the_test_file_that_ran_it() {
    let case = planted(include_str!("../cases/python/inherited.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(heads(&run.out), ["[pytest] python/tests/test_planted.py:1"]);
    assert!(
        run.out[0].contains(": The suite ran `tests/test_planted.py::TestOnNewerPythons::test_planted_is_inherited` on Python 3.14.10 and not on Python 3.11."),
        "{:?}",
        run.out
    );
}

/// The two runs are held against each other case by case, either way, and only where both went through their tests.
///
/// Scenario: in turn, on 3.15.2 and on 3.11: a class's test and one case of a
/// test with parameters ran on the first alone, and another case of it on the
/// second alone; the second run was stopped after the first of two tests; and
/// the second run held no case of the file.
///
/// Expected behavior:
/// - the first gives one finding for each Python, which names the cases that
///   the other never ran;
/// - the second is a failed tool and no finding, since what it would have run
///   is unknown;
/// - the third is the one finding of the file that ran no test.
#[test]
fn the_two_runs_are_held_against_each_other_case_by_case_either_way() {
    let both = case("", "test_one", "");
    let other = case("", "test_other", "").replace("test_one", "test_two");

    let apart = run(
        "verify --tests",
        &twice(
            (
                0,
                "3 passed in 0.01s",
                &[
                    both.clone(),
                    case(".TestA", "test_one", ""),
                    case("", "test_two[1]", ""),
                ]
                .concat(),
            ),
            (
                0,
                "2 passed in 0.01s",
                &[both.clone(), case("", "test_two[2]", "")].concat(),
            ),
        ),
    );
    let stopped = run(
        "verify --tests",
        &twice(
            (
                0,
                "2 passed in 0.01s",
                &[both.clone(), case("", "test_two", "")].concat(),
            ),
            (2, "1 passed in 0.01s", &both),
        ),
    );
    let without = run(
        "verify --tests",
        &twice(
            (0, "1 passed in 0.01s", &both),
            (0, "1 passed in 0.01s", &other),
        ),
    );

    assert_eq!(
        heads(&apart.out),
        ["[pytest] python/tests/test_one.py:1"; 2]
    );
    assert!(apart.out[1].contains(": The suite ran `tests/test_one.py::test_two[2]` on Python 3.11 and not on Python 3.15.2."), "{:?}", apart.out);
    assert!(apart.out[0].contains(": The suite ran `tests/test_one.py::TestA::test_one` and `tests/test_one.py::test_two[1]` on Python 3.15.2 and not on Python 3.11."), "{:?}", apart.out);
    assert_eq!(
        (stopped.exit, stopped.out),
        (Exit::ToolFailed, Vec::<String>::new())
    );
    assert_eq!(without.out.len(), 1, "{:?}", without.out);
    assert!(
        without.out[0].contains("ran no test of it"),
        "{:?}",
        without.out
    );
}

/// A fault of the oldest Python is found beside one of the newest, whatever the two have in common.
///
/// Scenario: in turn, on 3.15.2 and on 3.11: one test of four is skipped, and
/// three are; one test fails at one line, with another error on each; and a
/// test fails in one class, and the test of its name in another class, with
/// one error and no line of the file.
///
/// Expected behavior:
/// - each gives a finding of the first run and one of the second, which names
///   Python 3.11.
#[test]
fn a_fault_of_the_oldest_python_is_found_beside_one_of_the_newest() {
    const ON: &str = "on Python 3.11, the oldest that the package supports";
    let four: String = ["test_a", "test_b", "test_c", "test_d"]
        .map(|name| case("", name, ""))
        .concat();
    let at = "tests/test_one.py:3";
    let in_classes = |first: &str, second: &str| {
        [
            case(".TestA", "test_x", first),
            case(".TestB", "test_x", second),
        ]
        .concat()
    };
    let gone = failed("assert 1 == 2", "conftest.py:9");
    for (newest, oldest, words) in [
        (
            (0, "3 passed, 1 skipped in 0.01s", four.clone()),
            (0, "1 passed, 3 skipped in 0.01s", four.clone()),
            [
                "ran 3 of the 4 test(s) it collected: 1 skipped".to_owned(),
                format!("ran 1 of the 4 test(s) it collected {ON}: 3 skipped"),
            ],
        ),
        (
            (
                1,
                "1 failed in 0.01s",
                case("", "test_one", &failed("assert 1 == 2", at)),
            ),
            (
                1,
                "1 failed in 0.01s",
                case("", "test_one", &failed("KeyError: 'a'", at)),
            ),
            [
                "The test `test_one` failed: assert 1 == 2.".to_owned(),
                format!("The test `test_one` failed {ON}: KeyError: 'a'."),
            ],
        ),
        (
            (1, "1 failed, 1 passed in 0.01s", in_classes(&gone, "")),
            (1, "1 failed, 1 passed in 0.01s", in_classes("", &gone)),
            [
                "uv run pytest 'tests/test_one.py::TestA::test_x'".to_owned(),
                "uv run --isolated --python 3.11 pytest 'tests/test_one.py::TestB::test_x'"
                    .to_owned(),
            ],
        ),
    ] {
        let fake = twice(
            (newest.0, newest.1, &newest.2),
            (oldest.0, oldest.1, &oldest.2),
        );

        let run = run("verify --tests", &fake);

        assert_eq!(run.out.len(), 2, "{:?}", run.out);
        for word in &words {
            assert!(
                run.out.iter().any(|line| line.contains(word)),
                "{word}: {:?}",
                run.out
            );
        }
    }
}
