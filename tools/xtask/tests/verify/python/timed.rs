// SPDX-License-Identifier: MIT OR Apache-2.0
//! A Python test's time, which the stage `pytest` judges as a test of Rust's
//! is judged (`TEST-027`): three recorded runs, of a test that is slow alone
//! too, of one that is slow only among others and of one that never ends;
//! and, on reports written here, what the stage starts when it times a test
//! again, and what it makes of a case that says little.

use xtask::context::Context;
use xtask::finding::Exit;
use xtask::stage::Stage;
use xtask::stages::python::pytest::Pytest;

use super::case::{asked, planted, replayed};
use super::disk::Disk;
use super::{SUITE, WHEEL, member, said};
use crate::fake::{Fake, PYTEST_REPORT, exits, heads, run, tool_lines};

/// What each finding of the rule says to do.
const FIX: &str = "Make the test faster: pass the clock in as a parameter, wait on no real time, and do the work it repeats once.";

/// What the stage starts to time a test alone, before the test's id.
const ALONE: &str = "uv run --locked python -P -m pytest -p no:cacheprovider -o junit_family=xunit1 --junitxml /r/target/xtask/pytest/python-alone.xml -c pyproject.toml --rootdir .";

/// Where pytest writes the report of a test that is run alone.
const REPORT_ALONE: &str = "/r/target/xtask/pytest/python-alone.xml";

/// The member's one test file, which declares the case `test_one` on its
/// line 4, in a class.
const SOURCE: (&str, &str) = (
    "/r/python/tests/test_one.py",
    "import pytest\n\nclass TestOne:\n    def test_one(self, name):\n        assert name\n",
);

/// The case that the reports here give: one parameter of a test in a class.
const CASE: &str =
    r#"classname="tests.test_one.TestOne" name="test_one[a::b]" file="tests/test_one.py" line="3""#;

/// A report in which the case took `seconds` and passed.
fn passed(seconds: &str) -> String {
    format!(
        r#"<testsuites><testsuite><testcase {CASE} time="{seconds}" /></testsuite></testsuites>"#
    )
}

/// A report in which the case took `seconds` and failed with `message`,
/// raised at line 5 of its file.
fn failed(seconds: &str, message: &str) -> String {
    format!(
        r#"<testsuites><testsuite><testcase {CASE} time="{seconds}"><failure message="{message}">tests/test_one.py:5: Failed</failure></testcase></testsuite></testsuites>"#
    )
}

/// The member's machine, with the source of its test and pytest's two
/// reports: of every test, and of the test alone, which a run writes nothing
/// of where it is `None`.
fn timed(report: &str, alone: Option<&str>) -> Fake {
    let fake = member()
        .with_file(SOURCE.0, SOURCE.1)
        .with_file(PYTEST_REPORT.0, report);
    match alone {
        Some(alone) => fake.with_file(REPORT_ALONE, alone),
        None => fake,
    }
}

/// A test past its allowance, and still past it alone, is found at its function.
///
/// Scenario: a test file of two tests is added; one sleeps for five seconds,
/// and one takes no time.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started as the real run started it: pytest for the file,
///   for the slow test alone, by its id, and for the file on the oldest
///   Python, on which no test is timed again;
/// - the one finding is `TEST-027`, at line 7, which declares the test, with
///   both times.
#[test]
fn a_python_test_past_its_allowance_alone_too_is_found_at_its_function() {
    let case = planted(include_str!("../cases/python/late.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(
        case.fake.lines("python-alone.xml"),
        [format!(
            "{ALONE} tests/test_planted.py::test_planted_sleeps"
        )]
    );
    assert_eq!(
        run.out,
        [format!(
            "[TEST-027] python/tests/test_planted.py:7: The test `test_planted_sleeps` took 5.01 s, and 5.01 s timed again alone, past the 4 s a test may take. — fix: {FIX}"
        )]
    );
}

/// A test past its allowance that fits alone is no finding.
///
/// Scenario: a test file of two tests is added; one sleeps for five seconds
/// where the run holds another test, and not where it is alone.
///
/// Expected behavior:
/// - the run prints nothing and exits clean, as the real run did;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started as the real run started it, pytest once for the
///   slow test alone.
#[test]
fn a_python_test_past_its_allowance_that_fits_alone_is_no_finding() {
    let case = planted(include_str!("../cases/python/late-busy.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(
        case.fake.lines("python-alone.xml"),
        [format!(
            "{ALONE} tests/test_planted.py::test_planted_waits_for_others"
        )]
    );
}

/// A test that never ends is ended at a minute, and is found as ended, at the line it was stopped at.
///
/// Scenario: a test file is added whose one test waits for an event that
/// nothing sets, on line 15.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started as the real run started it, and pytest, on neither
///   Python, for the test alone;
/// - the one finding is of `pytest`, at line 15, and says that the test ran
///   past the time that `timeout` gives it, and what holds its report: it
///   hangs on the oldest Python too, and is found once.
#[test]
fn a_python_test_that_never_ends_is_found_as_ended_at_the_line_it_was_stopped_at() {
    let case = planted(include_str!("../cases/python/ended.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(case.fake.lines("python-alone.xml"), Vec::<String>::new());
    assert_eq!(
        run.out,
        [
            "[pytest] python/tests/test_planted.py:15: The test `test_planted_hangs` ran past the time that `timeout` of `python/pyproject.toml` gives a test, and pytest-timeout ended it. — fix: Read what `target/xtask/pytest/python.xml` holds of it, and make it end: bound each wait on a program, a file or a lock, and wait on no real time."
        ]
    );
}

/// A slow test is run alone by its whole id, on what its first run was given.
///
/// Scenario: `GOLDENS` and `PYTEST_ADDOPTS` are set in the environment, and
/// one parameter, `a::b`, of a test in a class took 5.21 seconds, then 5.18
/// alone.
///
/// Expected behavior:
/// - pytest is started alone once, for the file, the class and the test with
///   its parameter;
/// - both runs of pytest are given the folder of the wheel and the program,
///   and neither of the two variables;
/// - the finding is at line 4, which declares the function, with both times.
#[test]
fn a_slow_python_test_is_run_alone_by_its_id_on_what_its_first_run_was_given() {
    let fake = timed(&passed("5.210"), Some(&passed("5.180")))
        .with_var("GOLDENS", "1")
        .with_var("PYTEST_ADDOPTS", "-k nothing");

    let run = run("verify --tests", &fake);

    assert_eq!(
        fake.lines("python-alone.xml"),
        [format!(
            "{ALONE} tests/test_one.py::TestOne::test_one[a::b]"
        )]
    );
    for (name, value) in [
        ("PYTHONPATH", Some("/r/target/xtask/site/python")),
        (
            "ORDY_TEST_PROGRAM",
            Some("/r/target/xtask/program/debug/ordy"),
        ),
        ("GOLDENS", None),
        ("PYTEST_ADDOPTS", None),
    ] {
        assert_eq!(
            fake.found(SUITE, name),
            vec![value.map(str::to_owned); 2],
            "{name}"
        );
    }
    assert_eq!(
        run.out,
        [format!(
            "[TEST-027] python/tests/test_one.py:4: The test `test_one[a::b]` took 5.21 s, and 5.18 s timed again alone, past the 4 s a test may take. — fix: {FIX}"
        )]
    );
}

/// A run in which no test is past its allowance starts no second program.
///
/// Scenario: the report gives the member's one test exactly 4 seconds.
///
/// Expected behavior:
/// - the run exits clean, and pytest is started once.
#[test]
fn a_run_with_no_python_test_past_its_allowance_starts_no_second_program() {
    let fake = timed(&passed("4.000"), None);

    let run = run("verify --tests", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(fake.lines(SUITE).len(), 1);
}

/// The report of an earlier run alone never stands in for this one's.
///
/// Scenario: a test took 5.21 seconds. The machine holds the report of an
/// earlier run alone, which gave it 0.90 seconds, and loses that report as it
/// is removed; this run alone writes none.
///
/// Expected behavior:
/// - the earlier report is not read: the test keeps its first time, and is
///   found with it twice.
#[test]
fn the_report_of_an_earlier_python_run_alone_never_stands_in_for_this_one_s() {
    let fake = timed(&passed("5.210"), Some(&passed("0.900")));
    let context = Context::load(&fake).expect("the fake answers cargo metadata");
    let system = Disk::new(fake)
        .leaving("maturin build", WHEEL)
        .leaving("xtask/pytest/python.xml", PYTEST_REPORT.0);

    let outcome = Pytest::default().run(&context, &system);

    let found: Vec<String> = outcome.findings.iter().map(ToString::to_string).collect();
    assert_eq!(
        found,
        [format!(
            "[TEST-027] python/tests/test_one.py:4: The test `test_one[a::b]` took 5.21 s, and 5.21 s timed again alone, past the 4 s a test may take. — fix: {FIX}"
        )]
    );
}

/// A run of a test alone that is not on the suite's Python gives it no time, and is a failed tool.
///
/// Scenario: a test took 5.21 seconds on 3.15.2, and its run alone, by its
/// report, 0.90. In turn, that run says that it was on 3.14.10 and passed;
/// says so, and the test failed; and passed and names no Python.
///
/// Expected behavior:
/// - each gives the one failed tool that the suite's own run gives for it:
///   which Python ran and which was to run, or that what ran is unknown;
/// - the 0.90 is not taken: the test keeps its first time, and is found with
///   it.
#[test]
fn a_python_test_timed_alone_on_another_python_is_a_failed_tool_and_keeps_its_first_time() {
    let elsewhere = "tool `pytest` failed: `uv run pytest` ran on Python 3.14.10, and was started for Python 3.15.2, so what the member's suite does there is unknown.";
    let unnamed = "tool `pytest` failed: `uv run pytest` named no Python, so what the member's suite ran is unknown.";
    for (answer, failure) in [
        (exits(0, &said("3.14.10", "1 passed in 0.90s")), elsewhere),
        (exits(1, &said("3.14.10", "1 failed in 0.90s")), elsewhere),
        (exits(0, "1 passed in 0.90s\n"), unnamed),
    ] {
        let fake =
            timed(&passed("5.210"), Some(&passed("0.900"))).answering("python-alone.xml", answer);

        let run = run("verify --tests", &fake);

        let failed = tool_lines(&run.err);
        assert!(
            failed.len() == 1 && failed[0].starts_with(failure),
            "{failed:?}"
        );
        assert_eq!(
            run.out,
            [format!(
                "[TEST-027] python/tests/test_one.py:4: The test `test_one[a::b]` took 5.21 s, and 5.21 s timed again alone, past the 4 s a test may take. — fix: {FIX}"
            )]
        );
    }
}

/// A test that failed and is past its allowance is found twice: as failed, and as slow.
///
/// Scenario: pytest exits 1, and its report holds one case that failed at
/// line 5 after 5.21 seconds; alone it takes 5.18.
///
/// Expected behavior:
/// - the findings are `TEST-027` at the line that declares the test, and
///   `pytest` at the line that failed;
/// - no tool failed.
#[test]
fn a_failed_python_test_past_its_allowance_is_found_as_failed_and_as_slow() {
    let fake = timed(&failed("5.210", "assert 1 == 2"), Some(&passed("5.180"))).answering(
        "xtask/pytest/python.xml",
        exits(1, &said("3.15.2", "1 failed in 5.21s")),
    );

    let run = run("verify --tests", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[TEST-027] python/tests/test_one.py:4",
            "[pytest] python/tests/test_one.py:5",
        ]
    );
    assert_eq!(tool_lines(&run.err), Vec::<&str>::new());
}

/// A test whose own suite the limit ended is found as ended, and is not timed again.
///
/// Scenario: pytest exits 1, and its report holds one case that took a
/// minute and failed at line 5, since pytest-timeout's alarm went off inside
/// the suite that the test ran, which then ended with an internal error.
///
/// Expected behavior:
/// - the one finding says that the test ran past the time that `timeout`
///   gives it, at line 5;
/// - pytest is started once.
#[test]
fn a_python_test_whose_own_suite_the_limit_ended_is_found_as_ended() {
    let message = "Failed: The inner suite ended with 3: INTERNALERROR&gt; Failed: Timeout (&gt;60.0s) from pytest-timeout.";
    let fake = timed(&failed("60.020", message), None).answering(
        "xtask/pytest/python.xml",
        exits(1, &said("3.15.2", "1 failed in 60.02s")),
    );

    let run = run("verify --tests", &fake);

    assert_eq!(
        run.out,
        [
            "[pytest] python/tests/test_one.py:5: The test `test_one[a::b]` ran past the time that `timeout` of `python/pyproject.toml` gives a test, and pytest-timeout ended it. — fix: Read what `target/xtask/pytest/python.xml` holds of it, and make it end: bound each wait on a program, a file or a lock, and wait on no real time."
        ]
    );
    assert_eq!(fake.lines(SUITE).len(), 1);
}
