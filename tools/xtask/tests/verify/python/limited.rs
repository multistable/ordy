// SPDX-License-Identifier: MIT OR Apache-2.0
//! What tells a Python test that pytest-timeout ended at the member's limit
//! from one that failed with the same words: the time that it took, held to
//! the `timeout` of the member's project.

use super::timed::{failed, timed};
use super::{SUITE, said};
use crate::fake::{exits, run};

/// A failure that holds the limit's words is given as it is where its test did not take the limit's time.
///
/// Scenario: pytest exits 1, with three failed cases whose messages hold the
/// words of pytest-timeout. A fixture that two tests share hung for the
/// first, which took a minute, and pytest raised the kept failure again for
/// the second, at once. The third ran a suite of its own with a limit of one
/// second, which ended it.
///
/// Expected behavior:
/// - the first alone is said to run past the time that `timeout` gives it;
/// - the second and the third are found as tests that failed, each with the
///   first line of its own message;
/// - no test is run again alone.
#[test]
fn a_python_failure_with_the_limit_s_words_is_given_as_it_is_where_its_test_did_not_take_that_time()
{
    let kept = "failed on setup with &quot;Failed: Timeout (&gt;60.0s) from pytest-timeout.&quot;";
    let inner = "Failed: The inner suite ended with 1: Failed: Timeout (&gt;1.0s) from pytest-timeout.&#10;it counted 1 failed, and was to count 1 passed";
    let case = |name: &str, seconds: &str, failure: &str| {
        format!(
            r#"<testcase classname="tests.test_one.TestOne" name="{name}" file="tests/test_one.py" line="3" time="{seconds}">{failure}</testcase>"#
        )
    };
    let shared = format!(r#"<error message="{kept}">tests/test_one.py:5: Failed</error>"#);
    let report = format!(
        "<testsuites><testsuite>{}{}{}</testsuite></testsuites>",
        case("test_first", "60.009", &shared),
        case("test_second", "0.000", &shared),
        case(
            "test_inner",
            "1.074",
            &format!(r#"<failure message="{inner}">tests/test_one.py:5: Failed</failure>"#)
        ),
    );
    let fake = timed(&report, None).answering(
        "xtask/pytest/python.xml",
        exits(1, &said("3.15.2", "1 failed, 2 errors in 61.10s")),
    );

    let run = run("verify --tests", &fake);

    let found: Vec<&str> = run
        .out
        .iter()
        .filter_map(|line| line.split_once(" — fix: ").map(|(found, _)| found))
        .collect();
    assert_eq!(
        found,
        [
            "[pytest] python/tests/test_one.py:5: The test `test_first` ran past the time that `timeout` of `python/pyproject.toml` gives a test, and pytest-timeout ended it.",
            "[pytest] python/tests/test_one.py:5: The test `test_inner` failed: Failed: The inner suite ended with 1: Failed: Timeout (>1.0s) from pytest-timeout.",
            "[pytest] python/tests/test_one.py:5: The test `test_second` failed: failed on setup with \"Failed: Timeout (>60.0s) from pytest-timeout.\".",
        ]
    );
    assert_eq!(fake.lines(SUITE).len(), 1);
}

/// A hang is told by pytest-timeout's words and by the time that the member's project states, both.
///
/// Scenario: one case failed, with the words of pytest-timeout in all but the
/// last turn. The project states 2.5 seconds, and the case took exactly that,
/// and then a millisecond less; it states 90, and the case took a minute; it
/// states no `timeout`, and the case took a minute; and it states 60, and the
/// case took longer and failed by an assertion.
///
/// Expected behavior:
/// - the first alone is said to run past the time that `timeout` gives it;
/// - each other is said to have failed, with its message.
#[test]
fn a_python_hang_is_told_by_the_limit_s_words_and_by_the_time_that_the_project_states() {
    let limited = "Failed: Timeout (&gt;60.0s) from pytest-timeout.";
    for (stated, seconds, message, ended) in [
        ("timeout = 2.5\n", "2.500", limited, true),
        ("timeout = 2.5\n", "2.499", limited, false),
        ("timeout = 90\n", "60.009", limited, false),
        ("", "60.009", limited, false),
        ("timeout = 60\n", "60.100", "assert 1 == 2", false),
    ] {
        let fake = timed(&failed(seconds, message), None)
            .with_file(
                "/r/python/pyproject.toml",
                &format!(
                    "[project]\nrequires-python = \">=3.15\"\n[tool.pytest.ini_options]\n{stated}"
                ),
            )
            .answering(
                "xtask/pytest/python.xml",
                exits(1, &said("3.15.2", "1 failed in 61.00s")),
            );

        let run = run("verify --tests", &fake);

        let found = run
            .out
            .iter()
            .find_map(|line| line.strip_prefix("[pytest] python/tests/test_one.py:5: "));
        let opening = if ended {
            "The test `test_one[a::b]` ran past the time that `timeout` of `python/pyproject.toml` gives a test".to_owned()
        } else {
            format!(
                "The test `test_one[a::b]` failed: {}",
                message.replace("&gt;", ">")
            )
        };
        assert!(
            found.is_some_and(|found| found.starts_with(&opening)),
            "{stated:?}, {seconds} s: {:?}",
            run.out
        );
    }
}
