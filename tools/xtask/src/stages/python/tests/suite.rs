// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the member's tests are for a change, what a run of them left out,
//! and what the stages share.

use std::path::Path;

use super::given::{built, changing, context, lines, owned};
use crate::junit::Failed;
use crate::stages::python::floor::On;
use crate::stages::python::held::{is_test, reported, unrun};
use crate::stages::python::printed::{Counts, counts};
use crate::stages::python::pytest::{finding, left_out};
use crate::stages::python::selection::{Chosen, chosen, mirror};
use crate::stages::python::wheel::Built;
use crate::stages::python::{from_root, judged};
use crate::system::{Invocation, Output};
use std::collections::{BTreeMap, BTreeSet};

/// A run on the environment's own Python, of what the stage built.
fn newest(built: &Built) -> On<'_> {
    On { built, floor: None }
}

/// A file is a test file by its name, as pytest takes it.
///
/// Scenario: eight paths are asked: two that pytest collects by name, one
/// in a folder, and five that it does not.
///
/// Expected behavior:
/// - `test_*.py` and `*_test.py` are test files, in any folder;
/// - a `conftest.py`, a name with no underscore after `test`, a plural
///   `_tests`, a file that is no Python and a package's `__init__.py` are not.
#[test]
fn a_file_is_a_test_file_by_its_name_as_pytest_takes_it() {
    for path in [
        "tests/test_version.py",
        "version_test.py",
        "tests/a/b/test_c.py",
    ] {
        assert!(is_test(path), "{path}");
    }
    for path in [
        "tests/conftest.py",
        "tests/testversion.py",
        "tests/version_tests.py",
        "tests/test_version.txt",
        "tests/__init__.py",
    ] {
        assert!(!is_test(path), "{path}");
    }
}

/// A test file that the run was asked for and that the report holds no case
/// of is a finding.
///
/// Scenario: the report holds a case of `tests/test_version.py`, as an
/// empty tag; a case of two classes in `tests/test_c.py`, with a failure
/// inside; and a case that names no file. The run was asked for `tests/test_version.py` and
/// for `tests/a/test_b.py`.
///
/// Expected behavior:
/// - the report's cases are the test of each of the two files, by the id that
///   pytest runs it by, with the class around it;
/// - `tests/a/test_b.py` is one finding, at its first line;
/// - a report that is not well formed is refused with the reader's reason.
#[test]
fn a_test_file_asked_for_with_no_case_in_the_report_is_a_finding() {
    let xml = r#"<testsuites><testsuite name="pytest"><testcase classname="tests.test_version" name="test_a" file="tests/test_version.py" line="11" /><testcase classname="tests.test_c.TestD.TestE" name="test_b[1]" file="tests/test_c.py" line="25"><failure message="m">text</failure></testcase><testcase classname="x" name="no_file" /></testsuite></testsuites>"#;
    let asked = owned(&["tests/a/test_b.py", "tests/test_version.py"]);

    let cases = reported(xml).expect("the report is well formed");
    let named = |file: &str, id: &str| (file.to_owned(), BTreeSet::from([id.to_owned()]));
    assert_eq!(
        cases,
        BTreeMap::from([
            named(
                "tests/test_c.py",
                "tests/test_c.py::TestD::TestE::test_b[1]"
            ),
            named("tests/test_version.py", "tests/test_version.py::test_a"),
        ])
    );
    assert_eq!(
        lines(&unrun(&asked, &cases, &newest(&built()))),
        [
            "[pytest] python/tests/a/test_b.py:1: The member holds the test file `tests/a/test_b.py`, and the run ran no test of it. — fix: Run `PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/r/target/xtask/site/python' ORDY_TEST_PROGRAM='/r/target/xtask/program/debug/ordy' uv run pytest tests/a/test_b.py` in `python` to read what keeps it out, and let its tests run; a test file belongs under `tests/`."
        ]
    );
    assert!(
        reported("<testsuites><testcase></testsuites>")
            .is_err_and(|why| why.starts_with("the report is not well formed at byte "))
    );
}

/// A source file's mirror is the test file at the same place under `tests/`.
///
/// Scenario: seven paths are asked for their mirror: a module of the
/// package, a module two folders down, the package's `__init__.py`, the
/// `__init__.py` of a package inside it, a file that is no Python, a test
/// file and a module outside the package.
///
/// Expected behavior:
/// - a module `src/ordy/<folders>/<name>.py` is mirrored by
///   `tests/<folders>/test_<name>.py`;
/// - the five others have no mirror.
#[test]
fn a_source_file_s_mirror_is_the_test_file_at_the_same_place_under_tests() {
    assert_eq!(
        mirror("src/ordy/version.py").as_deref(),
        Some("tests/test_version.py")
    );
    assert_eq!(
        mirror("src/ordy/a/b/handles.py").as_deref(),
        Some("tests/a/b/test_handles.py")
    );
    for path in [
        "src/ordy/__init__.py",
        "src/ordy/a/__init__.py",
        "src/ordy/py.typed",
        "tests/test_version.py",
        "src/other/version.py",
    ] {
        assert_eq!(mirror(path), None, "{path}");
    }
}

/// A change to source files and test files runs their test files alone.
///
/// Scenario: the member holds three test files. A change touches a source
/// file whose mirror is held, deletes a second source file whose mirror is
/// held, touches one test file that is also the first mirror, and touches
/// two files outside the member.
///
/// Expected behavior:
/// - the run is asked for the two mirrors, sorted, each once;
/// - the third test file is not asked for.
#[test]
fn a_change_to_source_files_and_test_files_runs_their_test_files_alone() {
    let held = owned(&[
        "tests/a/test_b.py",
        "tests/test_other.py",
        "tests/test_version.py",
    ]);
    let context = changing(&[
        ("README.md", false),
        ("python/src/ordy/version.py", false),
        ("python/src/ordy/a/b.py", true),
        ("python/tests/test_version.py", false),
        ("tools/xtask/src/lib.rs", false),
    ]);

    let chosen = chosen(&context, &held);

    assert_eq!(
        chosen,
        Chosen::Files(owned(&["tests/a/test_b.py", "tests/test_version.py"]))
    );
    assert_eq!(
        chosen.said(),
        "It ran `tests/a/test_b.py` and `tests/test_version.py`: each is a test file that the change touches, the mirror of a source file that it touches, or a test of the engine, which is built from a crate that it touches."
    );
}

/// A file that every test reads, or that no test file mirrors, runs every test.
///
/// Scenario: the member holds the mirror of `version.py`, and a test file
/// outside `tests/`. Beside a change to `version.py`, each of these is
/// changed in turn: the project, its lock file, a `conftest.py`, the
/// package's `__init__.py`, its `py.typed`, the hub, a source file with no
/// mirror, a deleted test file, and the test file outside `tests/`.
///
/// Expected behavior:
/// - each asks for every test, and the reason names the file;
/// - a changed set that is unknown asks for every test, and says so;
/// - a change that touches no file of the member asks for every test.
#[test]
fn a_file_that_every_test_reads_or_that_no_test_file_mirrors_runs_every_test() {
    let held = owned(&["src/ordy/test_inside.py", "tests/test_version.py"]);
    for (path, deleted) in [
        ("python/pyproject.toml", false),
        ("python/uv.lock", false),
        ("python/tests/conftest.py", false),
        ("python/src/ordy/__init__.py", false),
        ("python/src/ordy/py.typed", false),
        ("python/AGENTS.md", false),
        ("python/src/ordy/handles.py", false),
        ("python/tests/test_gone.py", true),
        ("python/src/ordy/test_inside.py", false),
    ] {
        let context = changing(&[("python/src/ordy/version.py", false), (path, deleted)]);

        assert_eq!(
            chosen(&context, &held),
            Chosen::Every(format!(
                "the change touches `{path}`, which is no test file under `tests/` and which no test file mirrors."
            )),
            "{path}"
        );
    }
    let unknown = chosen(&context(), &held);
    assert_eq!(
        unknown,
        Chosen::Every("the changed set is unknown.".to_owned())
    );
    assert_eq!(
        unknown.said(),
        "It ran every test of `python/`: the changed set is unknown."
    );
    assert_eq!(
        chosen(&changing(&[("README.md", false)]), &held),
        Chosen::Every("the change touches no file of the member.".to_owned())
    );
}

/// pytest's last line of counts gives what a run collected and left out.
///
/// Scenario: nine outputs are read: a run that passed whole; one with a
/// failure, a skip, two deselected, an expected failure, an unexpected pass
/// and warnings, between the bars pytest draws; one whose count is followed
/// by another line; one that ran no test; one with an error; one with a
/// word that pytest does not print; one with words and no count; one whose
/// count is followed by no time; and an empty one.
///
/// Expected behavior:
/// - each count is read into what was collected, skipped, deselected and
///   expected to fail, warnings left out;
/// - the unknown word, the words with no count, the count with no time
///   and the empty output give no count.
#[test]
fn pytest_s_last_line_of_counts_gives_what_a_run_collected_and_left_out() {
    let counted = |held, skipped, deselected, expected| Counts {
        held,
        skipped,
        deselected,
        expected,
    };

    assert_eq!(
        counts("....\n9 passed in 0.02s\n"),
        Some(counted(9, 0, 0, 0))
    );
    assert_eq!(
        counts(
            "x\n= 1 failed, 451 passed, 1 skipped, 2 deselected, 1 xfailed, 1 xpassed, 3 warnings in 3.21s (0:00:03) =\n"
        ),
        Some(counted(457, 1, 2, 2))
    );
    assert_eq!(
        counts("128 passed, 6 deselected in 4.07s\nextra: printed after\n"),
        Some(counted(134, 0, 6, 0))
    );
    assert_eq!(counts("no tests ran in 0.01s\n"), Some(counted(0, 0, 0, 0)));
    assert_eq!(
        counts("8 passed, 1 error in 0.10s\n"),
        Some(counted(9, 0, 0, 0))
    );
    assert_eq!(counts("3 passed, 1 rerun in 0.10s\n"), None);
    assert_eq!(counts("explored: 3 walks in all\n"), None);
    assert_eq!(counts("3 passed in all\n"), None);
    assert_eq!(counts(""), None);
}

/// A run that left a test out is a finding at the project, and one that ran
/// every test it collected is none.
///
/// Scenario: a run collected 457 tests, of which it skipped 1, deselected 2
/// and held 2 as expected to fail; then, in turn, a run that only skipped
/// one, only deselected one, and only expected one to fail; then a run that
/// left none out.
///
/// Expected behavior:
/// - the first is one finding at the first line of `python/pyproject.toml`,
///   which says that 452 of the 457 ran and counts each kind;
/// - each of the three that left one test out is a finding;
/// - the run that left none out is no finding.
#[test]
fn a_run_that_left_a_test_out_is_a_finding_at_the_project() {
    let counted = |held, skipped, deselected, expected| Counts {
        held,
        skipped,
        deselected,
        expected,
    };

    assert_eq!(
        left_out(counted(457, 1, 2, 2), &newest(&built()))
            .map(|found| found.to_string())
            .as_deref(),
        Some(
            "[pytest] python/pyproject.toml:1: The member's suite ran 452 of the 457 test(s) it collected: 1 skipped, 2 deselected and 2 expected to fail. — fix: Run `PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/r/target/xtask/site/python' ORDY_TEST_PROGRAM='/r/target/xtask/program/debug/ordy' uv run pytest -q -rsxX` in `python` to read which tests it leaves out, and let each run; a test that must go is removed."
        )
    );
    for one in [
        counted(9, 1, 0, 0),
        counted(9, 0, 1, 0),
        counted(9, 0, 0, 1),
    ] {
        assert!(
            left_out(one, &newest(&built())).is_some_and(|found| found
                .message
                .starts_with("The member's suite ran 8 of the 9 test(s) it collected: ")),
            "{one:?}"
        );
    }
    assert_eq!(left_out(counted(9, 0, 0, 0), &newest(&built())), None);
}

/// A failed test is a finding at the line of its file where it failed.
///
/// Scenario: the member holds `tests/test_version.py` and
/// `tests/a/test_version.py`. Five cases failed: a test of the first file,
/// whose traceback ends at line 66 of it; a test of a class in the second
/// file, with no traceback; a case of a file that the member does not hold;
/// a test that pytest-timeout stopped; and the first file as a whole, which
/// pytest could not collect.
///
/// Expected behavior:
/// - the first is found at line 66 of its file, with the first line of
///   what it said and the command that runs it alone;
/// - the second is found at the first line of the second file, and its
///   command names the class;
/// - the third is found at the first line of `python/pyproject.toml`;
/// - a case whose class two files' names open is found in the file that
///   names it whole;
/// - the fourth says that it passed its time;
/// - the fifth is found at the first line of the file, and says that its
///   tests could not be collected.
#[test]
fn a_failed_test_is_a_finding_at_the_line_of_its_file_where_it_failed() {
    let held = owned(&["tests/a/test_version.py", "tests/test_version.py"]);
    let case = |class: &str, name: &str, message: &str, text: &str| Failed {
        class: class.to_owned(),
        name: name.to_owned(),
        message: message.to_owned(),
        text: text.to_owned(),
        ..Failed::default()
    };
    let failed = case(
        "tests.test_version",
        "test_planted_fails",
        "assert (1, 2, 3) == (1, 2, 4)\n  \n  At index 2 diff: 3 != 4",
        "def test_planted_fails() -> None:\n>       assert numbers(\"1.2.3\") == (1, 2, 4)\nE       assert (1, 2, 3) == (1, 2, 4)\n\ntests/test_version.py:66: AssertionError",
    );
    let in_class = case("tests.a.test_version.TestGroup", "test_inner", "", "");
    let unheld = case("tests.test_gone", "test_x", "collection failure", "");
    let late = case(
        "tests.test_version",
        "test_planted_sleeps",
        "Failed: Timeout (>4.0s) from pytest-timeout.",
        ">       time.sleep(6)\nE       Failed: Timeout (>4.0s) from pytest-timeout.\n\ntests/test_version.py:79: Failed",
    );

    assert_eq!(
        finding(&failed, &held, &newest(&built())).to_string(),
        "[pytest] python/tests/test_version.py:66: The test `test_planted_fails` failed: assert (1, 2, 3) == (1, 2, 4). — fix: Run `PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/r/target/xtask/site/python' ORDY_TEST_PROGRAM='/r/target/xtask/program/debug/ordy' uv run pytest 'tests/test_version.py::test_planted_fails'` in `python` to read its output, and correct the test or the code."
    );
    assert_eq!(
        finding(&in_class, &held, &newest(&built())).to_string(),
        "[pytest] python/tests/a/test_version.py:1: The test `test_inner` failed. — fix: Run `PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/r/target/xtask/site/python' ORDY_TEST_PROGRAM='/r/target/xtask/program/debug/ordy' uv run pytest 'tests/a/test_version.py::TestGroup::test_inner'` in `python` to read its output, and correct the test or the code."
    );
    let found = finding(&unheld, &held, &newest(&built()));
    assert_eq!(
        (found.path.as_str(), found.line),
        ("python/pyproject.toml", 1)
    );
    let nested = owned(&["tests/test_a.py", "tests/test_a/test_b.py"]);
    let inner = finding(
        &case("tests.test_a.test_b", "test_inner", "", ""),
        &nested,
        &newest(&built()),
    );
    assert_eq!(inner.path, "python/tests/test_a/test_b.py");
    let uncollected = case(
        "",
        "tests.test_version",
        "collection failure",
        "E   SyntaxError",
    );
    assert_eq!(
        finding(&uncollected, &held, &newest(&built())).to_string(),
        "[pytest] python/tests/test_version.py:1: The tests of `tests.test_version` could not be collected: collection failure. — fix: Run `PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/r/target/xtask/site/python' ORDY_TEST_PROGRAM='/r/target/xtask/program/debug/ordy' uv run pytest 'tests/test_version.py'` in `python` to read its output, and correct the test or the code."
    );
    assert_eq!(
        finding(&late, &held, &newest(&built())).to_string(),
        "[pytest] python/tests/test_version.py:79: The test `test_planted_sleeps` failed: Failed: Timeout (>4.0s) from pytest-timeout. — fix: Run `PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/r/target/xtask/site/python' ORDY_TEST_PROGRAM='/r/target/xtask/program/debug/ordy' uv run pytest 'tests/test_version.py::test_planted_sleeps'` in `python` to read its output, and correct the test or the code."
    );
}

/// A path that a tool printed is given from the repository's root.
///
/// Scenario: a tool printed a path under the root, a path from the member's
/// folder, one that opens with `./`, and a path outside the root.
///
/// Expected behavior:
/// - the path under the root is given from the root;
/// - a path from the member's folder gains the member's folder;
/// - the path outside the root is given as it was printed.
#[test]
fn a_path_that_a_tool_printed_is_given_from_the_repository_s_root() {
    let context = context();

    assert_eq!(
        from_root("/r/python/src/ordy/version.py", &context),
        "python/src/ordy/version.py"
    );
    assert_eq!(
        from_root("tests/test_version.py", &context),
        "python/tests/test_version.py"
    );
    assert_eq!(
        from_root("./tests/test_version.py", &context),
        "python/tests/test_version.py"
    );
    assert_eq!(from_root("/elsewhere/x.py", &context), "/elsewhere/x.py");
}

/// A lock file that uv refuses is a finding, and no failure of the tool.
///
/// Scenario: `uv run --locked` ends with code 2 and uv's words for a lock
/// file that does not match the project; a second run ends with code 2 and
/// other words; a third exits 0.
///
/// Expected behavior:
/// - the first is one finding of `uv`, at the first line of the lock file;
/// - the second is the tool's failure, with what it printed;
/// - the third is clean.
#[test]
fn a_lock_file_that_uv_refuses_is_a_finding_and_no_failure_of_the_tool() {
    let invocation = Invocation::new(
        "uv",
        &["run", "--locked", "ruff", "check"],
        Path::new("/r/python"),
    );
    let ended = |code: i32, stderr: &str| Output {
        code: Some(code),
        stdout: String::new(),
        stderr: stderr.to_owned(),
    };
    let stale = ended(
        2,
        "error: The lockfile at `uv.lock` needs to be updated, but `--locked` was provided. To update the lockfile, run `uv lock`.\n",
    );

    let refused = judged("ruff", &invocation, &stale, Vec::new());
    let failed = judged(
        "ruff",
        &invocation,
        &ended(2, "error: No interpreter found\n"),
        Vec::new(),
    );
    let clean = judged("ruff", &invocation, &ended(0, ""), Vec::new());

    assert_eq!(
        lines(&refused.findings),
        [
            "[uv] python/uv.lock:1: The lock file does not match `python/pyproject.toml`, so `uv run --locked` started no tool. — fix: Run `uv lock` in `python`, and keep the lock file in the change."
        ]
    );
    assert_eq!(refused.failures, []);
    assert_eq!(
        failed
            .failures
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>(),
        [
            "tool `ruff` failed: `uv run` ended with code 2 and reported no finding. It printed: error: No interpreter found. — fix: Run `uv run --locked ruff check` alone to read the whole of its output, and correct what stops it."
        ]
    );
    assert_eq!((clean.findings.len(), clean.failures.len()), (0, 0));
}

/// A failure is found at its line where its traceback names the test file by its whole path, as it does once a test has changed folder.
///
/// Scenario: a traceback that names `tests/a/test_b.py` by its path from the
/// machine's root, at line 209, and then a file of the package; and one that
/// names, by such a path, a file whose name ends as the test file's does, and
/// in a sentence the test file itself.
///
/// Expected behavior:
/// - the first is found at line 209;
/// - the second at line 1, the file's first: neither is a line of a traceback
///   in that file.
#[test]
fn a_failure_is_found_at_its_line_where_its_traceback_names_the_file_by_its_whole_path() {
    let held = owned(&["tests/a/test_b.py"]);
    let failed = |text: &str| Failed {
        class: "tests.a.test_b".to_owned(),
        name: "test_c".to_owned(),
        message: "TypeError".to_owned(),
        kind: String::new(),
        text: text.to_owned(),
    };
    let moved = failed(
        "\n/home/one two/python/tests/a/test_b.py:209: \n_ _ _\n\n/home/one/site/ordy/graph.py:5: TypeError",
    );
    let other =
        failed("/home/one/contests/a/test_b.py:12: TypeError\nsee /tests/a/test_b.py:13: not here");

    assert_eq!(finding(&moved, &held, &newest(&built())).line, 209);
    assert_eq!(finding(&other, &held, &newest(&built())).line, 1);
}
