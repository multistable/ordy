// SPDX-License-Identifier: MIT OR Apache-2.0
//! A test file kept out of a run never passes for one that ran. Each of the
//! three recorded cases changes `numbers` in `version.py` so that it reads
//! the first two digits alone of a patch number, which a test of `tests/test_version.py` finds, and
//! keeps that file out of a run of pytest: by a `pytest.ini` beside the
//! project, by the caller's `PYTEST_ADDOPTS`, each with
//! `--ignore=tests/test_version.py`, and by a `conftest.py` whose
//! `collect_ignore` names it. Run by hand, pytest passed with each. The
//! stage gives pytest the project alone and starts it without the variable,
//! so the first two hide nothing; the third does hide the file, and the
//! stage holds each test file it asked for against the report.

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, PYTEST_REPORT, exits, heads, run, tool_lines};
use crate::python::floor::stating;
use crate::python::{SUITE, asked, member, planted, replayed, said};

/// The test of `tests/test_version.py` that finds the planted fault, at the
/// line of its first assertion.
const FOUND: [&str; 1] = ["[pytest] python/tests/test_version.py:47"];

/// A `pytest.ini` beside the project hides no test, and is refused.
///
/// Scenario: the fault is planted, and a `pytest.ini` beside the project
/// ignores the test file that finds it.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started as the real run started it, pytest once on each of
///   the two Pythons;
/// - the run prints the `pytest.ini` as a finding of `pytest`, at its first
///   line;
/// - it prints the test that finds the fault, since pytest read the project
///   alone and ran it.
#[test]
fn a_pytest_ini_beside_the_project_hides_no_test_and_is_refused() {
    let case = planted(include_str!("../cases/python/hidden-ini.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(
        heads(&run.out),
        [
            "[pytest] python/pytest.ini:1",
            "[pytest] python/tests/test_version.py:47",
        ]
    );
    assert_eq!(
        case.printed.first().map(String::as_str),
        Some(
            "[pytest] python/pytest.ini:1: `pytest.ini` configures `pytest` beside `pyproject.toml`, which is the one configuration that `verify` gives it, so a run by hand here judges by other rules. — fix: Remove it, and set the options of `pytest` in `python/pyproject.toml`."
        )
    );
}

/// The caller's `PYTEST_ADDOPTS` hides no test.
///
/// Scenario: the fault is planted, and the real run of `verify` was started
/// with `PYTEST_ADDOPTS=--ignore=tests/test_version.py`; the replay's
/// machine sets that variable, `PYTEST_PLUGINS` and `GOLDENS`.
///
/// Expected behavior:
/// - the run prints the test that finds the fault;
/// - pytest starts without each of the three variables, and with the
///   caller's other variables as they are.
#[test]
fn the_caller_s_pytest_addopts_hides_no_test() {
    let mut case = planted(include_str!("../cases/python/hidden-addopts.txt"));
    case.fake = case
        .fake
        .with_var("PYTEST_ADDOPTS", "--ignore=tests/test_version.py")
        .with_var("PYTEST_PLUGINS", "planted")
        .with_var("GOLDENS", "overwrite")
        .with_var("HOME", "/home");

    let run = run("verify", &case.fake);

    assert_eq!(run.out, case.printed);
    assert_eq!(heads(&run.out), FOUND);
    assert_eq!(case.fake.found(SUITE, "PYTEST_ADDOPTS"), [None]);
    assert_eq!(case.fake.found(SUITE, "PYTEST_PLUGINS"), [None]);
    assert_eq!(case.fake.found(SUITE, "GOLDENS"), [None]);
    assert_eq!(case.fake.found(SUITE, "HOME"), [Some("/home".to_owned())]);
}

/// No variable of uv's chooses what a tool of the member runs on, or whether the lock's own runs.
///
/// Scenario: the caller's environment holds each variable by which uv would
/// leave out what the lock installs, so that the `pytest` of `PATH` ran in
/// its place; run no project, or another; give the run another environment or
/// another Python; or read variables from a file. It holds the folder of uv's
/// cache too, and the tests run on two Pythons.
///
/// Expected behavior:
/// - every start of `uv` and of `uvx` is without each of them, and has the
///   cache's folder as it is.
#[test]
fn no_variable_of_uv_s_chooses_what_a_tool_of_the_member_runs_on() {
    let mut fake = stating("\">=3.11\"").with_var("UV_CACHE_DIR", "/cache");
    let choosing = [
        "UV_ENV_FILE",
        "UV_ISOLATED",
        "UV_NO_DEFAULT_GROUPS",
        "UV_NO_DEV",
        "UV_NO_GROUP",
        "UV_NO_PROJECT",
        "UV_NO_SYNC",
        "UV_PROJECT",
        "UV_PYTHON",
        "UV_WORKING_DIR",
        "UV_WORKING_DIRECTORY",
    ];
    for name in choosing {
        fake = fake.with_var(name, "1");
    }

    let run = run("verify", &fake);

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
    for (key, starts) in [
        ("uv run --locked", 7),
        ("uv pip install", 1),
        ("maturin build", 1),
    ] {
        for name in choosing {
            assert_eq!(fake.found(key, name), vec![None; starts], "{key}, {name}");
        }
        assert_eq!(
            fake.found(key, "UV_CACHE_DIR"),
            vec![Some("/cache".to_owned()); starts]
        );
    }
}

/// A test file that a `conftest.py` keeps out of the run is a finding.
///
/// Scenario: the fault is planted; a second test file, `tests/test_other.py`,
/// holds one test that passes; and `tests/conftest.py` names
/// `test_version.py` in `collect_ignore`. pytest collected one test, ran
/// it, and exited 0.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the tools that it says failed are those that the real run said failed;
/// - each tool is started as the real run started it, pytest once on each of
///   the two Pythons;
/// - the run prints one finding of `pytest`, at the first line of the test
///   file that the run ran no test of, and exits 1;
/// - the test file whose test ran is no finding.
#[test]
fn a_test_file_that_a_conftest_keeps_out_of_the_run_is_a_finding() {
    let case = planted(include_str!("../cases/python/hidden-conftest.txt"));

    let run = replayed(&case);

    assert_eq!(run.out, case.printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), case.exit);
    assert_eq!(tool_lines(&run.err), case.failed);
    assert_eq!(asked(&case), case.commands);
    assert_eq!(heads(&run.out), ["[pytest] python/tests/test_version.py:1"]);
    assert_eq!(
        case.printed,
        [
            "[pytest] python/tests/test_version.py:1: The member holds the test file `tests/test_version.py`, and the run ran no test of it. — fix: Run `PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/r/target/xtask/site/python' ORDY_TEST_PROGRAM='/r/target/xtask/program/debug/ordy' uv run pytest tests/test_version.py` in `python` to read what keeps it out, and let its tests run; a test file belongs under `tests/`."
        ]
    );
}

/// The member with one changed source file, whose mirror is its one test
/// file; pytest prints `counted`.
fn mirrored(counted: &str) -> Fake {
    member()
        .with_file("/r/python/tests/test_version.py", "")
        .answering(SUITE, exits(0, &said("3.15.2", counted)))
        .in_git("M\0python/src/ordy/version.py\0", "")
}

/// The report of a run that holds one case of `tests/test_version.py`.
const REPORT: &str = r#"<testsuites><testsuite name="pytest"><testcase classname="tests.test_version" name="test_a" file="tests/test_version.py" line="11" /></testsuite></testsuites>"#;

/// A run that passes and cannot be counted is a failed tool, never a pass.
///
/// Scenario: a source file changed, and pytest exits 0 four times: with its
/// line of counts and a report that holds the mirror; with no line of
/// counts; with no report; and with a report that is not well formed.
///
/// Expected behavior:
/// - the first run is clean, and pytest was asked for the mirror alone;
/// - each of the three others exits 2, with the failure of `pytest` that
///   says what is unknown;
/// - the fix of the first two names pytest run by hand on the folder that
///   the wheel was installed into, and the third's the report to read.
#[test]
fn a_run_that_passes_and_cannot_be_counted_is_a_failed_tool_never_a_pass() {
    let whole = mirrored("9 passed in 0.02s").with_file(PYTEST_REPORT.0, REPORT);
    let silent = mirrored("").with_file(PYTEST_REPORT.0, REPORT);
    let mut unwritten = mirrored("9 passed in 0.02s");
    unwritten
        .files
        .retain(|(path, _)| path.to_string_lossy() != PYTEST_REPORT.0);
    let torn = mirrored("9 passed in 0.02s")
        .with_file(PYTEST_REPORT.0, "<testsuites><testcase></testsuites>");

    let clean = run("verify", &whole);
    assert_eq!((clean.exit, clean.out), (Exit::Clean, Vec::new()));
    assert_eq!(
        whole.lines(SUITE),
        [
            "uv run --locked python -P -m pytest -p no:cacheprovider -o junit_family=xunit1 --junitxml /r/target/xtask/pytest/python.xml -c pyproject.toml --rootdir . tests/test_version.py"
        ]
    );
    let by_hand = " — fix: Run `PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/r/target/xtask/site/python' ORDY_TEST_PROGRAM='/r/target/xtask/program/debug/ordy' uv run pytest -v` in `python`, and remove what keeps it from printing the Python that it runs on above its tests and their counts below them, and from writing its report.";
    for (fake, said, fix) in [
        (
            &silent,
            "tool `pytest` failed: `uv run pytest` printed no line of counts, so what the member's suite ran is unknown.",
            by_hand,
        ),
        (
            &unwritten,
            "tool `pytest` failed: `uv run pytest` wrote no report, so what the member's suite ran is unknown.",
            by_hand,
        ),
        (
            &torn,
            "tool `pytest` failed: The report `/r/target/xtask/pytest/python.xml` cannot be read: the report is not well formed at byte 22: ill-formed XML: expected `</testcase>`, but `</testsuites>` was found",
            " — fix: Read `/r/target/xtask/pytest/python.xml` by hand, and run `cargo xtask verify` again.",
        ),
    ] {
        let run = run("verify", fake);

        assert_eq!(run.exit, Exit::ToolFailed, "{said}");
        let failed = tool_lines(&run.err);
        assert!(
            failed.len() == 1 && failed[0].starts_with(said),
            "{failed:?}"
        );
        assert!(failed[0].ends_with(fix), "{failed:?}");
    }
}

/// A run that skips a test, or collects none, fails its stage.
///
/// Scenario: a source file changed. pytest exits 0 and counts one test
/// skipped; then it exits 5, having collected no test, and its report holds
/// no case.
///
/// Expected behavior:
/// - the first run prints the finding of the count, at the project;
/// - the second prints that the suite collected no test, and the test file
///   that the run ran no test of.
#[test]
fn a_run_that_skips_a_test_or_collects_none_fails_its_stage() {
    let skipping = mirrored("8 passed, 1 skipped in 0.02s").with_file(PYTEST_REPORT.0, REPORT);
    let empty = mirrored("")
        .answering(
            SUITE,
            Answer::Exits(5, said("3.15.2", "no tests ran in 0.00s"), String::new()),
        )
        .with_file(
            PYTEST_REPORT.0,
            "<testsuites><testsuite name=\"pytest\" /></testsuites>",
        );

    let skipped = run("verify", &skipping);
    let none = run("verify", &empty);

    assert_eq!(
        skipped.out,
        [
            "[pytest] python/pyproject.toml:1: The member's suite ran 8 of the 9 test(s) it collected: 1 skipped, 0 deselected and 0 expected to fail. — fix: Run `PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/r/target/xtask/site/python' ORDY_TEST_PROGRAM='/r/target/xtask/program/debug/ordy' uv run pytest -q -rsxX` in `python` to read which tests it leaves out, and let each run; a test that must go is removed."
        ]
    );
    assert_eq!(
        none.out,
        [
            "[pytest] python/pyproject.toml:1: The member's suite collected no test. — fix: Run `PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/r/target/xtask/site/python' ORDY_TEST_PROGRAM='/r/target/xtask/program/debug/ordy' uv run pytest -q` in `python`, and restore the tests that it no longer collects.",
            "[pytest] python/tests/test_version.py:1: The member holds the test file `tests/test_version.py`, and the run ran no test of it. — fix: Run `PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/r/target/xtask/site/python' ORDY_TEST_PROGRAM='/r/target/xtask/program/debug/ordy' uv run pytest tests/test_version.py` in `python` to read what keeps it out, and let its tests run; a test file belongs under `tests/`.",
        ]
    );
    assert_eq!(none.exit, Exit::Findings);
}

/// A test file outside `tests/` is a finding of a run of every test.
///
/// Scenario: outside a git repository, the member holds `tests/test_one.py`,
/// whose case the report holds, and a test file beside the package's
/// source, which the project's `testpaths` does not reach. It also holds
/// test files in a folder whose name opens with a dot, in the environment
/// that a run by hand leaves, and in a `__pycache__`.
///
/// Expected behavior:
/// - the run prints one finding, at the test file beside the source;
/// - no file of the three folders that are not read is a finding.
#[test]
fn a_test_file_outside_tests_is_a_finding_of_a_run_of_every_test() {
    let fake = member()
        .with_file("/r/python/src/ordy/test_inside.py", "")
        .with_file("/r/python/tests/.hidden/test_hidden.py", "")
        .with_file("/r/python/.venv/lib/test_installed.py", "")
        .with_file("/r/python/tests/__pycache__/test_cached.py", "");

    let run = run("verify", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[pytest] python/src/ordy/test_inside.py:1: The member holds the test file `src/ordy/test_inside.py`, and the run ran no test of it. — fix: Run `PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/r/target/xtask/site/python' ORDY_TEST_PROGRAM='/r/target/xtask/program/debug/ordy' uv run pytest src/ordy/test_inside.py` in `python` to read what keeps it out, and let its tests run; a test file belongs under `tests/`."
        ]
    );
}
