// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which files the member's tests are, and which of them a run's report holds
//! a case of.

use std::collections::{BTreeMap, BTreeSet};

use super::given::{built, lines, newest, owned};
use crate::stages::python::held::{is_test, reported, unrun};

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
/// Scenario: the member holds four test files. The report holds a case of
/// `tests/test_version.py`, as an empty tag; a case of two classes in
/// `tests/test_c.py`, with a failure inside, whose function is written in
/// another file; a case with no class, of `tests/test_d.py`, which could not
/// be collected; and a case that names no file of the member. The run was
/// asked for `tests/test_version.py` and for `tests/a/test_b.py`.
///
/// Expected behavior:
/// - the report's cases are one of each of the three files that ran one, by
///   the id that pytest runs it by, with the classes around it: a test is of
///   the file whose class ran it, not of the file that it is written in;
/// - `tests/a/test_b.py` is one finding, at its first line;
/// - a report that is not well formed is refused with the reader's reason: the byte, the tag that it expected and the one that it found.
#[test]
fn a_test_file_asked_for_with_no_case_in_the_report_is_a_finding() {
    let xml = r#"<testsuites><testsuite name="pytest"><testcase classname="tests.test_version" name="test_a" file="tests/test_version.py" line="11" /><testcase classname="tests.test_c.TestD.TestE" name="test_b[1]" file="tests/shared.py" line="25"><failure message="m">text</failure></testcase><testcase classname="" name="tests.test_d" file="tests/test_d.py"><error message="collection failure" /></testcase><testcase classname="x" name="no_file" file="tests/test_c.py" /></testsuite></testsuites>"#;
    let held = owned(&[
        "tests/a/test_b.py",
        "tests/test_c.py",
        "tests/test_d.py",
        "tests/test_version.py",
    ]);
    let asked = owned(&["tests/a/test_b.py", "tests/test_version.py"]);

    let cases = reported(xml, &held).expect("the report is well formed");
    let named = |file: &str, id: &str| (file.to_owned(), BTreeSet::from([id.to_owned()]));
    assert_eq!(
        cases,
        BTreeMap::from([
            named(
                "tests/test_c.py",
                "tests/test_c.py::TestD::TestE::test_b[1]"
            ),
            named("tests/test_d.py", "tests/test_d.py::tests.test_d"),
            named("tests/test_version.py", "tests/test_version.py::test_a"),
        ])
    );
    assert_eq!(
        lines(&unrun(&asked, &cases, &newest(&built()))),
        [
            "[pytest] python/tests/a/test_b.py:1: The member holds the test file `tests/a/test_b.py`, and the run ran no test of it. — fix: Run `PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/r/target/xtask/site/python' ORDY_TEST_PROGRAM='/r/target/xtask/program/debug/ordy' uv run pytest tests/a/test_b.py` in `python` to read what keeps it out, and let its tests run; a test file belongs under `tests/`."
        ]
    );
    assert_eq!(
        reported("<testsuites><testcase></testsuites>", &held),
        Err("the report is not well formed at byte 22: ill-formed XML: expected `</testcase>`, but `</testsuites>` was found".to_owned())
    );
}
