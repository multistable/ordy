// SPDX-License-Identifier: MIT OR Apache-2.0
//! The Pythons that the member's tests run on: the oldest that the project
//! states, when the tests run on it too, what the stage says of it, and what
//! a run on it adds.

use super::given::{built, change, context};
use crate::changed::Change;
use crate::finding::Finding;
use crate::stages::python::floor::{On, note, second};
use crate::stages::python::printed::ran_on;
use crate::stages::python::wheel::Built;

/// The tests run on the oldest Python too where the member changed or the change is unknown, and the note says so.
///
/// Scenario: the environment has Python 3.15.2, and the project states 3.11.
/// The note is asked for a changed set that is unknown, for a change of a
/// file of the member, and for one of the extension module's crate and of a
/// file beside the member's folder. Then the environment has 3.11.18, and the
/// project states 3.11, and then 3.1, whose text 3.11's opens with.
///
/// Expected behavior:
/// - the first two changes run the tests on 3.11 too;
/// - the third does not, and its note says why;
/// - an environment that has the Python that the project states runs them
///   once, and the note says that it is the oldest; another runs them twice.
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
        assert_eq!(second(change, "3.11", &built), Some("3.11"));
        assert_eq!(
            note(change, "3.11", &built),
            " It ran them on Python 3.15.2, and again on 3.11, the oldest that the package supports."
        );
    }
    assert_eq!(second(&others, "3.11", &built), None);
    assert_eq!(
        note(&others, "3.11", &built),
        " It ran them on Python 3.15.2, and not on 3.11, the oldest that the package supports, since the change touches nothing under `python/`."
    );
    let on = |python: &str| Built {
        python: python.to_owned(),
        ..built.clone()
    };
    assert_eq!(second(&unknown, "3.11", &on("3.11.18")), None);
    assert_eq!(
        note(&unknown, "3.11", &on("3.11.18")),
        " It ran them on Python 3.11.18, the oldest that the package supports."
    );
    assert_eq!(second(&unknown, "3.1", &on("3.11.18")), Some("3.1"));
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
/// line 7 of a test file. The run on 3.11 has one of that test at that line,
/// which says the same; and then five that differ in one thing each: of the
/// same test at line 9, of another test at line 7, of a test of that name in
/// another file, at line 7 of the same file, that none of its tests ran, and
/// of the same test at line 7, with another error.
///
/// Expected behavior:
/// - the last five are kept, in their order, and the first is not.
#[test]
fn a_fault_that_both_pythons_show_is_found_once_and_one_of_the_oldest_alone_is_kept() {
    let built = built();
    let on = |floor| On {
        built: &built,
        floor,
    };
    let saying = |on: On, path: &str, line: u32, target: &str, error: &str| {
        Finding::new(
            "pytest",
            path,
            line,
            &format!("The test failed{}: {error}.", on.said()),
            &format!("Run `{}` in `python`.", on.by_hand(target)),
        )
    };
    let found =
        |on: On, path: &str, line: u32, target: &str| saying(on, path, line, target, "assert 1");
    let (one, two) = ("python/tests/test_a.py", "python/tests/test_b.py");
    let newest = [found(on(None), one, 7, "'tests/test_a.py::test_one'")];
    let floor = on(Some("3.11"));
    let kept = [
        found(floor, one, 9, "'tests/test_a.py::test_one'"),
        found(floor, one, 7, "'tests/test_a.py::test_two'"),
        found(floor, two, 7, "'tests/test_b.py::test_one'"),
        found(floor, one, 7, "tests/test_a.py"),
        saying(floor, one, 7, "'tests/test_a.py::test_one'", "KeyError"),
    ];
    let mut both = vec![found(floor, one, 7, "'tests/test_a.py::test_one'")];
    both.extend(kept.clone());

    assert_eq!(floor.beyond(&newest, both), kept);
}

/// pytest's own words name the Python of a run, which is the one that the run was started for by its minor version.
///
/// Scenario: the environment has Python 3.15.0rc1. Four outputs are read: one
/// of a run on it, where pytest prints `3.15.0`; one of a run on 3.11.18,
/// which a test's own `platform` line follows; one that names no Python; and
/// an empty one. Each Python read is then held to the environment's, and to
/// 3.11.
///
/// Expected behavior:
/// - the first two give the version, and the last two none;
/// - a run is where it should be on 3.15.0 for the environment's Python and on
///   3.11.18 for 3.11, and on neither the other way round.
#[test]
fn pytest_s_own_words_name_the_python_of_a_run_which_is_held_to_its_minor_version() {
    let built = Built {
        python: "3.15.0rc1".to_owned(),
        ..built()
    };
    let is_on = |floor, ran: &str| {
        On {
            built: &built,
            floor,
        }
        .elsewhere(&context(), ran)
        .is_none()
    };

    assert_eq!(
        ran_on("= starts =\nplatform linux -- Python 3.15.0, pytest-9.2.0, pluggy-1.6.0\n"),
        Some("3.15.0")
    );
    assert_eq!(
        ran_on("platform darwin -- Python 3.11.18, pytest-9.2.0\nplatform x -- Python 3.15.0, y\n"),
        Some("3.11.18")
    );
    assert_eq!(ran_on("platform linux\n1 passed in 0.01s\n"), None);
    assert_eq!(ran_on(""), None);
    assert!(is_on(None, "3.15.0"));
    assert!(is_on(Some("3.11"), "3.11.18"));
    assert!(!is_on(None, "3.11.18"));
    assert!(!is_on(Some("3.11"), "3.15.0"));
}
