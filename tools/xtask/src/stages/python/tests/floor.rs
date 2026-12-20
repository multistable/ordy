// SPDX-License-Identifier: MIT OR Apache-2.0
//! The Pythons that the member's tests run on: the oldest that the project
//! states, when the tests run on it too, what the stage says of it, and what
//! a run on it adds.

use super::given::{built, change};
use crate::changed::Change;
use crate::finding::Finding;
use crate::stages::python::floor::{On, note, second};
use crate::stages::python::wheel::Built;

/// The tests run on the oldest Python too where the member changed or the change is unknown, and the note says so.
///
/// Scenario: the environment has Python 3.15.2, and the project states 3.11.
/// The note is asked for a changed set that is unknown, for a change of a
/// file of the member, and for one of the extension module's crate and of a
/// file beside the member's folder; then for a project that states no Python.
/// Last, the environment has 3.11.18, and then 3.1.4, whose text opens as
/// 3.11's does.
///
/// Expected behavior:
/// - the first two changes run the tests on 3.11 too;
/// - the third does not, and its note says why;
/// - a project that states none runs them on no other, and adds no sentence;
/// - an environment that has 3.11 runs them once, and one that has 3.1 twice.
#[test]
fn the_tests_run_on_the_oldest_python_too_where_the_member_changed_or_the_change_is_unknown() {
    let built = built();
    let unknown = Change::Unknown("Not a repository.".to_owned());
    let member = change(&[("python/src/ordy/version.py", false)]);
    let others = change(&[
        ("crates/hosts/pymodule/src/lib.rs", false),
        ("python.md", false),
    ]);

    for change in [&unknown, &member] {
        assert_eq!(second(change, Some("3.11"), &built), Some("3.11"));
        assert_eq!(
            note(change, Some("3.11"), &built),
            " It ran them on Python 3.15.2, and again on 3.11, the oldest that the package supports."
        );
    }
    assert_eq!(second(&others, Some("3.11"), &built), None);
    assert_eq!(
        note(&others, Some("3.11"), &built),
        " It ran them on Python 3.15.2, and not on 3.11, the oldest that the package supports, since the change touches nothing under `python/`."
    );
    assert_eq!(second(&unknown, None, &built), None);
    assert_eq!(note(&unknown, None, &built), "");
    let on = |python: &str| Built {
        python: python.to_owned(),
        ..built.clone()
    };
    assert_eq!(second(&unknown, Some("3.11"), &on("3.11.18")), None);
    assert_eq!(
        note(&unknown, Some("3.11"), &on("3.11.18")),
        " It ran them on Python 3.11.18, the oldest that the package supports."
    );
    assert_eq!(second(&unknown, Some("3.1"), &on("3.11.18")), Some("3.1"));
}

/// A finding of a run on the oldest Python names it, and its fix runs pytest there.
///
/// Scenario: a run of what the stage built is described, on the Python of the
/// environment and then on 3.11.
///
/// Expected behavior:
/// - the first adds nothing to a sentence, and its command chooses no Python;
/// - the second names 3.11, and its command runs pytest on 3.11 in an
///   environment that uv makes for that run alone.
#[test]
fn a_finding_of_a_run_on_the_oldest_python_names_it_and_its_fix_runs_pytest_there() {
    let built = built();
    let on = |floor| On {
        built: &built,
        floor,
    };

    assert_eq!(on(None).said(), "");
    assert_eq!(
        on(None).by_hand("-q"),
        "PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/r/target/xtask/site/python' ORDY_TEST_PROGRAM='/r/target/xtask/program/debug/ordy' uv run pytest -q"
    );
    assert_eq!(
        on(Some("3.11")).said(),
        " on Python 3.11, the oldest that the package supports"
    );
    assert_eq!(
        on(Some("3.11")).by_hand("-q"),
        "PYTHONDONTWRITEBYTECODE=1 PYTHONPATH='/r/target/xtask/site/python' ORDY_TEST_PROGRAM='/r/target/xtask/program/debug/ordy' uv run --isolated --python 3.11 pytest -q"
    );
}

/// A fault that both Pythons show is found once, and one that the oldest alone shows is kept.
///
/// Scenario: the run on the environment's Python has a finding of one test at
/// line 7 of a test file. The run on 3.11 has one of that test at that line;
/// and then four that differ in one thing each: of the same test at line 9,
/// of another test at line 7, of a test of that name in another file, and,
/// at line 7 of the same file, that none of its tests ran.
///
/// Expected behavior:
/// - the last four are kept, in their order, and the first is not.
#[test]
fn a_fault_that_both_pythons_show_is_found_once_and_one_of_the_oldest_alone_is_kept() {
    let built = built();
    let on = |floor| On {
        built: &built,
        floor,
    };
    let found = |on: On, path: &str, line: u32, target: &str| {
        Finding::new(
            "pytest",
            path,
            line,
            &format!("The test failed{}.", on.said()),
            &format!("Run `{}` in `python`.", on.by_hand(target)),
        )
    };
    let (one, two) = ("python/tests/test_a.py", "python/tests/test_b.py");
    let newest = [found(on(None), one, 7, "'tests/test_a.py::test_one'")];
    let floor = on(Some("3.11"));
    let kept = [
        found(floor, one, 9, "'tests/test_a.py::test_one'"),
        found(floor, one, 7, "'tests/test_a.py::test_two'"),
        found(floor, two, 7, "'tests/test_b.py::test_one'"),
        found(floor, one, 7, "tests/test_a.py"),
    ];
    let mut both = vec![found(floor, one, 7, "'tests/test_a.py::test_one'")];
    both.extend(kept.clone());

    assert_eq!(floor.beyond(&newest, both), kept);
}
