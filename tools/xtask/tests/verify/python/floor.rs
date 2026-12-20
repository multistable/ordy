// SPDX-License-Identifier: MIT OR Apache-2.0
//! The oldest Python that the package supports, which the member's tests run
//! on too: a recorded run of a test that fails there alone; and, on the fake
//! member, what starts the second run, what it is given, and what becomes of
//! a run there that leaves a test out or cannot start. What the two runs hold
//! against each other is in `both.rs`.

use xtask::context::Context;
use xtask::finding::Exit;
use xtask::stage::Stage;
use xtask::stages::python::pytest::Pytest;

use crate::fake::{Answer, Fake, PYTEST_REPORT, exits, heads, run, tool_lines};
use crate::python::disk::Disk;
use crate::python::{OLDEST_SUITE, SUITE, WHEEL, asked, member, note, planted, replayed, said};

/// The report that pytest writes on the oldest Python.
pub(super) const REPORT: &str = "/r/target/xtask/pytest/python-3.11.xml";

/// What the stage starts on the environment's Python, and on the oldest.
const NEWEST: &str = "uv run --locked python -P -m pytest -p no:cacheprovider -o junit_family=xunit1 --junitxml /r/target/xtask/pytest/python.xml -c pyproject.toml --rootdir .";
const OLDEST: &str = "uv run --locked --python 3.11 python -P -m pytest -p no:cacheprovider -o junit_family=xunit1 --junitxml /r/target/xtask/pytest/python-3.11.xml -c pyproject.toml --rootdir .";

/// The member's machine, whose project states `requires` and gives a test a
/// minute, whose environment has Python 3.15.2, and on which the tests pass on
/// both Pythons.
pub(super) fn stating(requires: &str) -> Fake {
    member()
        .with_file(
            "/r/python/pyproject.toml",
            &format!(
                "[project]\nrequires-python = {requires}\n[tool.pytest.ini_options]\ntimeout = 60\n"
            ),
        )
        .with_file(REPORT, PYTEST_REPORT.1)
        .answering(
            OLDEST_SUITE,
            exits(0, &said("3.11.18", "1 passed in 0.01s")),
        )
}

/// A test that fails on the oldest Python alone is a finding that names that Python.
///
/// Scenario: a test file is added whose one test holds, on line 16, that the
/// Python it runs on is newer than 3.11.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started as the real run started it, pytest once on each of
///   the two Pythons;
/// - the one finding is at line 16, names Python 3.11, and its fix runs
///   pytest there;
/// - the stage's note names both Pythons.
#[test]
fn a_test_that_fails_on_the_oldest_python_alone_is_a_finding_that_names_it() {
    let case = planted(include_str!("../cases/python/oldest.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(
        run.out,
        [
            "[pytest] python/tests/test_planted.py:16: The test `test_planted_needs_a_newer_python` failed on Python 3.11, the oldest that the package supports: AssertionError: assert 11 > 11. — fix: Run `PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/r/target/xtask/site/python' ORDY_TEST_PROGRAM='/r/target/xtask/program/debug/ordy' uv run --isolated --python 3.11 pytest 'tests/test_planted.py::test_planted_needs_a_newer_python'` in `python` to read its output, and correct the test or the code."
        ]
    );
    assert!(
        note(&run.err, "pytest").contains(
            "It ran them on Python 3.14.10, and again on 3.11, the oldest that the package supports."
        ),
        "{:?}",
        run.err
    );
}

/// The repository's own member is tested on the Python that its project states, with no list of versions to keep.
///
/// Scenario: the machine holds the member's project as the tree holds it, and
/// what changed is unknown.
///
/// Expected behavior:
/// - the stage starts pytest on a second Python, whose version, after `>=`,
///   is the project's `requires-python`;
/// - the run is clean.
#[test]
fn the_member_is_tested_on_the_oldest_python_that_its_own_project_states() {
    let project = include_str!("../../../../../python/pyproject.toml");
    let stated = project
        .lines()
        .find_map(|line| {
            line.strip_prefix("requires-python = \">=")?
                .strip_suffix('"')
        })
        .expect("the project states its oldest Python");
    let fake = stating("\">=3.11\"").with_file("/r/python/pyproject.toml", project);

    let run = run("verify --tests", &fake);

    assert_eq!(
        fake.lines("uv run --locked --python"),
        [OLDEST.replace("3.11", stated)]
    );
    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
}

/// The second run is given the same tests, wheel and program as the first, in an environment of its own.
///
/// Scenario: in git, the member's one test file changed; `PYTEST_ADDOPTS` is
/// set in the environment.
///
/// Expected behavior:
/// - pytest is started on the environment's Python and then on 3.11, each for
///   the one file, and each writes a report of its own;
/// - both are given the folder of the wheel and the program, and not the
///   variable;
/// - each has the environment that uv keeps for its Python.
#[test]
fn the_second_run_is_given_what_the_first_is_in_an_environment_of_its_own() {
    let fake = stating("\">=3.11\"")
        .with_var("PYTEST_ADDOPTS", "-k nothing")
        .in_git("M\0python/tests/test_one.py\0", "");

    let run = run("verify --tests", &fake);

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
    assert_eq!(
        fake.lines("-m pytest"),
        [
            format!("{NEWEST} tests/test_one.py"),
            format!("{OLDEST} tests/test_one.py"),
        ]
    );
    for (name, values) in [
        ("PYTHONPATH", [Some("/r/target/xtask/site/python"); 2]),
        (
            "ORDY_TEST_PROGRAM",
            [Some("/r/target/xtask/program/debug/ordy"); 2],
        ),
        ("PYTEST_ADDOPTS", [None; 2]),
        (
            "UV_PROJECT_ENVIRONMENT",
            [
                Some("/r/target/xtask/venv/python"),
                Some("/r/target/xtask/venv/python-3.11"),
            ],
        ),
    ] {
        assert_eq!(
            fake.found("-m pytest", name),
            values.map(|value| value.map(str::to_owned)),
            "{name}"
        );
    }
}

/// A change to a crate runs the tests on the newest Python alone.
///
/// Scenario: in git, a source file of the extension module's crate changed,
/// and no file of the member.
///
/// Expected behavior:
/// - pytest is started once, on the environment's Python;
/// - the stage's note names the oldest, and says why no test ran on it.
#[test]
fn a_change_to_a_crate_runs_the_tests_on_the_newest_python_alone() {
    let fake = stating("\">=3.11\"").in_git("M\0crates/hosts/pymodule/src/lib.rs\0", "");

    let run = run("verify --tests", &fake);

    assert_eq!(fake.lines("-m pytest"), [NEWEST]);
    assert!(
        note(&run.err, "pytest").contains(
            "It ran them on Python 3.15.2, and not on 3.11, the oldest that the package supports, since the change touches nothing under `python/`."
        ),
        "{:?}",
        run.err
    );
}

/// An oldest Python that is not stated in the one form that is read is a failed tool, and no test runs.
///
/// Scenario: the project states `requires-python` in five forms that the
/// stage does not read: with an upper bound, with a space, with a patch
/// number, with a major number alone, and as no string. Then it states none;
/// and then it is no TOML.
///
/// Expected behavior:
/// - each is one failed tool, which names the key and the form to write;
/// - nothing is built, and pytest is not started.
#[test]
fn an_oldest_python_not_stated_in_the_one_form_that_is_read_is_a_failed_tool_and_no_test_runs() {
    for requires in [
        "requires-python = \">=3.11,<4\"",
        "requires-python = \">= 3.11\"",
        "requires-python = \">=3.11.4\"",
        "requires-python = \">=3\"",
        "requires-python = 3.11",
        "name = \"ordy-api\"",
        "requires-python =",
    ] {
        let fake = stating("\">=3.11\"").with_file(
            "/r/python/pyproject.toml",
            &format!("[project]\n{requires}\n"),
        );

        let run = run("verify --tests", &fake);

        assert_eq!(run.exit, Exit::ToolFailed, "{requires}");
        assert_eq!(
            tool_lines(&run.err),
            [
                "tool `pytest` failed: `python/pyproject.toml` states no `requires-python` in the one form that the stage reads, so the oldest Python to run the tests on is unknown. — fix: Write it as `>=<major>.<minor>`, with no space and no other clause."
            ],
            "{requires}"
        );
        assert!(!fake.ran("maturin build"), "{requires}");
        assert!(!fake.ran("-m pytest"), "{requires}");
    }
}

/// Whatever keeps a test from running on the oldest Python alone names that Python, in what it says and in its fix.
///
/// Scenario: the member's one test passes on the environment's Python. On
/// 3.11, in turn: it is skipped; its file cannot be collected; pytest
/// collects no test, and its report holds none; and pytest passes and prints
/// no count.
///
/// Expected behavior:
/// - the first says that the suite ran 0 of 1 test on Python 3.11;
/// - the second, that the file could not be collected there;
/// - the third, that the suite collected none there, and that the run there
///   ran no test of the file;
/// - the last is a failed tool, since what ran there is unknown;
/// - the fix of each runs pytest there.
#[test]
fn whatever_keeps_a_test_from_running_on_the_oldest_python_alone_names_it() {
    const ON: &str = "on Python 3.11, the oldest that the package supports";
    const BY_HAND: &str = "Run `PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/r/target/xtask/site/python' ORDY_TEST_PROGRAM='/r/target/xtask/program/debug/ordy' uv run --isolated --python 3.11 pytest";
    let uncollected = r#"<testsuites><testsuite><testcase classname="" name="tests.test_one" file="tests/test_one.py"><error message="collection failure">tests/test_one.py:2: in &lt;module&gt;</error></testcase></testsuite></testsuites>"#;
    let cases = [
        (
            exits(0, &said("3.11.18", "1 skipped in 0.01s")),
            PYTEST_REPORT.1,
            vec![format!(
                "The member's suite ran 0 of the 1 test(s) it collected {ON}: 1 skipped"
            )],
        ),
        (
            exits(2, &said("3.11.18", "1 error in 0.01s")),
            uncollected,
            vec![format!(
                "The tests of `tests.test_one` could not be collected {ON}: collection failure"
            )],
        ),
        (
            exits(5, &said("3.11.18", "no tests ran in 0.01s")),
            "<testsuites></testsuites>",
            vec![
                format!("The member's suite collected no test {ON}."),
                format!("the run {ON} ran no test of it"),
            ],
        ),
        (
            exits(0, &said("3.11.18", "")),
            PYTEST_REPORT.1,
            vec![format!(
                "`uv run pytest` printed no line of counts {ON}, so what the member's suite ran is unknown."
            )],
        ),
    ];
    for (answer, report, words) in cases {
        let fake = stating("\">=3.11\"")
            .answering(OLDEST_SUITE, answer)
            .with_file(REPORT, report);

        let run = run("verify --tests", &fake);

        let mut lines = run.out.clone();
        lines.extend(tool_lines(&run.err).into_iter().map(str::to_owned));
        assert_eq!(lines.len(), words.len(), "{lines:?}");
        for (line, word) in lines.iter().zip(&words) {
            assert!(line.contains(word), "{line} holds no {word}");
            assert!(line.contains(BY_HAND), "{line}");
        }
    }
}

/// A test that fails on both Pythons is found once, as the newest's run shows it.
///
/// Scenario: on each Python pytest exits 1, and its report holds the one test,
/// failed at line 3 of its file.
///
/// Expected behavior:
/// - the one finding is at line 3, and names no Python.
#[test]
fn a_test_that_fails_on_both_pythons_is_found_once() {
    let failed = PYTEST_REPORT.1.replace(
        " /></testsuite>",
        r#"><failure message="assert 1 == 2">tests/test_one.py:3: AssertionError</failure></testcase></testsuite>"#,
    );
    let fake = stating("\">=3.11\"")
        .with_file(PYTEST_REPORT.0, &failed)
        .with_file(REPORT, &failed)
        .answering(SUITE, exits(1, &said("3.15.2", "1 failed in 0.01s")))
        .answering(
            OLDEST_SUITE,
            exits(1, &said("3.11.18", "1 failed in 0.01s")),
        );

    let run = run("verify --tests", &fake);

    assert_eq!(heads(&run.out), ["[pytest] python/tests/test_one.py:3"]);
    assert!(
        run.out[0].contains("The test `test_one` failed: assert 1 == 2."),
        "{:?}",
        run.out
    );
}

/// A test that never ends on both Pythons is found once, and one that never ends on the oldest alone names it.
///
/// Scenario: on 3.11 pytest exits 1, and its report holds the one test, which
/// pytest-timeout ended at line 3 of its file; on the environment's Python it
/// ended there too, and then, in a second run, it passes there.
///
/// Expected behavior:
/// - the first run has one finding, which names no Python and the report of
///   the environment's;
/// - so has the second, and it names Python 3.11 and the report of that run;
/// - no run starts the test again alone.
#[test]
fn a_test_that_never_ends_on_both_pythons_is_found_once_and_on_the_oldest_alone_names_it() {
    let ended = PYTEST_REPORT.1.replace(
        " /></testsuite>",
        r#" time="60.010"><failure message="Failed: Timeout (&gt;60.0s) from pytest-timeout.">tests/test_one.py:3: Failed</failure></testcase></testsuite>"#,
    );
    let oldest = || {
        stating("\">=3.11\"").with_file(REPORT, &ended).answering(
            OLDEST_SUITE,
            exits(1, &said("3.11.18", "1 failed in 60.01s")),
        )
    };
    let both = oldest()
        .with_file(PYTEST_REPORT.0, &ended)
        .answering(SUITE, exits(1, &said("3.15.2", "1 failed in 60.01s")));
    let found = |on: &str, report: &str| {
        format!(
            "[pytest] python/tests/test_one.py:3: The test `test_one` ran past the time that `timeout` of `python/pyproject.toml` gives a test, and pytest-timeout ended it{on}. — fix: Read what `target/xtask/pytest/{report}.xml` holds of it, and make it end: bound each wait on a program, a file or a lock, and wait on no real time."
        )
    };

    assert_eq!(run("verify --tests", &both).out, [found("", "python")]);
    let oldest = oldest();
    assert_eq!(
        run("verify --tests", &oldest).out,
        [found(
            " on Python 3.11, the oldest that the package supports",
            "python-3.11"
        )]
    );
    for fake in [&both, &oldest] {
        assert!(!fake.ran("python-alone.xml"));
    }
}

/// A test's time is judged on the environment's Python alone.
///
/// Scenario: the member's one test takes no time on the environment's Python,
/// and 5.21 seconds on 3.11.
///
/// Expected behavior:
/// - the run exits clean, and the test is not run again alone.
#[test]
fn a_test_s_time_is_judged_on_the_environment_s_python_alone() {
    let slow = PYTEST_REPORT
        .1
        .replace(" /></testsuite>", r#" time="5.210" /></testsuite>"#);
    let fake = stating("\">=3.11\"").with_file(REPORT, &slow);

    let run = run("verify --tests", &fake);

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
    assert!(!fake.ran("python-alone.xml"));
}

/// A machine that cannot give the oldest Python is a failed tool, never a pass, and the report of an earlier run there is not read.
///
/// Scenario: uv finds no Python 3.11 and fetches none, so pytest never
/// starts there. The machine holds the report that an earlier run on 3.11
/// left, and loses it as it is removed.
///
/// Expected behavior:
/// - the stage has no finding, and a failure that says what uv said;
/// - the earlier report was removed before the run on 3.11 was started.
#[test]
fn a_machine_that_cannot_give_the_oldest_python_is_a_failed_tool_never_a_pass() {
    let refused =
        "error: No interpreter found for Python 3.11 in managed installations or search path";
    let fake = stating("\">=3.11\"").answering(
        OLDEST_SUITE,
        Answer::Exits(2, String::new(), refused.to_owned()),
    );
    let context = Context::load(&fake).expect("the fake answers cargo metadata");
    let disk = Disk::new(fake)
        .leaving("maturin build", WHEEL)
        .leaving("xtask/pytest/python.xml", PYTEST_REPORT.0);

    let outcome = Pytest::default().run(&context, &disk);

    assert_eq!(outcome.findings, Vec::new());
    assert!(
        outcome
            .failures
            .iter()
            .any(|failure| failure.to_string().contains(refused)),
        "{:?}",
        outcome.failures
    );
    let events = disk.events();
    let place = |event: &str| events.iter().position(|one| one.starts_with(event));
    assert!(
        place(&format!("removed {REPORT}")) < place(&format!("ran {OLDEST}")),
        "{events:?}"
    );
    assert!(!disk.holds(REPORT));
}
