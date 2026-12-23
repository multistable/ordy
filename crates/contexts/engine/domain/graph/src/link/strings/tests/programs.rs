// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the programs that a file runs load, by hand: the modules that a
//! program's code imports or that it runs by `-m`, and the files that a
//! child pytest's paths name; and the programs whose loads a file does not
//! work out (2.87 and 2.88 of `docs/spec/graph.md`).

use std::num::NonZeroU32;

use facts::{Call, Callee, Values};

use super::{Owned, at, built, built_of, edge, edges_in, edges_of, known, nothing, open, pragma};
use crate::{Certainty, Loads, UnresolvedCall};

/// Returns a possible edge at import by a child program to `to`, on
/// `line`.
fn ran(to: &str, line: u32) -> Owned {
    edge(
        to,
        "child program",
        Certainty::Possible,
        Loads::AtImport,
        line,
    )
}

/// Returns a program of `callee` at the top level on `line`, run by a list
/// of its arguments, of `value`.
fn program(callee: Callee, value: Values, line: u32) -> Call {
    Call {
        callee,
        called: None,
        start: None,
        value,
        place: at(line),
        last: NonZeroU32::new(line).unwrap(),
        within: None,
    }
}

/// Returns the program of the file at `file`, on `line`, of `called`, whose
/// loads its file does not work out.
fn unresolved(file: &str, line: u32, called: &str) -> UnresolvedCall {
    UnresolvedCall {
        file: file.to_owned(),
        line: NonZeroU32::new(line).unwrap(),
        called: called.to_owned(),
    }
}

/// A program gives a possible edge by `child program` to the file of each module that it imports and the packages on the way, a module's `__main__` read as the module where it is no package; one whose loads are not worked out is unresolved, as `python`.
///
/// Scenario: `app.py` runs on line 2 a program of `pkg.models` and `other`, on line 3 one of `pkg.plugins.__main__` and `pkg.plugins.a.__main__`, and on line 4 one of any string; the edges and the unresolved calls of `app.py` are read.
///
/// Expected behavior:
/// - by `child program`, possible and at import: to `pkg/models.py`, `pkg/__init__.py` and `other.py` from line 2, and to `pkg/plugins/__init__.py` and `pkg/plugins/a.py` from line 3, no `__main__.py` standing there;
/// - the program of line 4 is unresolved, as `python`.
#[test]
fn a_program_gives_edges_by_child_program_to_the_modules_that_it_loads() {
    let mut app = nothing();
    app.calls = vec![
        program(Callee::Program, known(&["other", "pkg.models"]), 2),
        program(
            Callee::Program,
            known(&["pkg.plugins.__main__", "pkg.plugins.a.__main__"]),
            3,
        ),
        program(Callee::Program, open(""), 4),
    ];

    let edges = edges_of(&app, &[], "app.py");
    let found = built(&app, &[]).unresolved_calls();

    let mut expected = vec![
        ran("other.py", 2),
        ran("pkg/__init__.py", 2),
        ran("pkg/models.py", 2),
        ran("pkg/plugins/__init__.py", 3),
        ran("pkg/plugins/a.py", 3),
    ];
    expected.sort_unstable();
    assert_eq!(edges, expected);
    assert_eq!(found, [unresolved("app.py", 4, "python")]);
}

/// A module of `-m` that is no dotted name is looked up as the import system looks it up, each part the file or the folder that bears exactly that part: the program loads each file so found, up to the first part that none bears, and nothing past it, and is never unresolved for it.
///
/// Scenario: beside `my-tool.py`, `tools.py`, `not.py`, `pkg/__init__.py`, `pkg/run-it.py`, `lib/__init__.py`, `lib/sub.py`, `my-pkg/__init__.py` and `my-pkg/__main__.py`, `app.py` runs by `-m`, each name followed by `.__main__` as `-m` runs it, a program of `not slow` on line 2, of `no-such-tool` on line 3, of `.tools` on line 4, of the empty name on line 5, of `my-tool` on line 6, of `pkg.run-it` on line 7, of `my-pkg` on line 8, of the keywords `not` on line 9 and `class` on line 10, and of `lib..sub` on line 11; the edges and the unresolved calls of `app.py` are read.
///
/// Expected behavior:
/// - by `child program`, possible and at import: to `my-tool.py` from line 6, to `pkg/__init__.py` and `pkg/run-it.py` from line 7, to `my-pkg/__init__.py` and `my-pkg/__main__.py` from line 8, to `not.py` from line 9, and to `lib/__init__.py` alone from line 11, whose empty part no file bears;
/// - none from lines 2 to 5 and 10: names with spaces and with a dash that no file bears, one that starts with a dot, which Python refuses, the empty name, and a keyword that no file bears;
/// - no program is unresolved.
#[test]
fn a_module_of_dash_m_that_is_no_dotted_name_is_looked_up_exactly() {
    let paths = [
        "my-tool.py",
        "tools.py",
        "not.py",
        "pkg/__init__.py",
        "pkg/run-it.py",
        "lib/__init__.py",
        "lib/sub.py",
        "my-pkg/__init__.py",
        "my-pkg/__main__.py",
    ];
    let names = [
        "not slow",
        "no-such-tool",
        ".tools",
        "",
        "my-tool",
        "pkg.run-it",
        "my-pkg",
        "not",
        "class",
        "lib..sub",
    ];
    let mut app = nothing();
    app.calls = (2..)
        .zip(names)
        .map(|(line, name)| {
            let run = format!("{name}.__main__");
            program(Callee::Program, known(&[run.as_str()]), line)
        })
        .collect();

    let edges = edges_in(&paths, &app, &[], "app.py");
    let found = built_of(&paths, &app, &[]).unresolved_calls();

    let mut expected = vec![
        ran("my-tool.py", 6),
        ran("pkg/__init__.py", 7),
        ran("pkg/run-it.py", 7),
        ran("my-pkg/__init__.py", 8),
        ran("my-pkg/__main__.py", 8),
        ran("not.py", 9),
        ran("lib/__init__.py", 11),
    ];
    expected.sort_unstable();
    assert_eq!(edges, expected);
    assert_eq!(found, []);
}

/// A child pytest gives a possible edge by `child program` to the file that each of its paths names and to each test module and conftest beneath a folder that one names, but not to a helper there; a path that names nothing, or any string, leaves it unresolved, as `pytest`, unless a declaration of loads that settles it stands on its line.
///
/// Scenario: beside `tests/test_a.py`, `tests/unit/test_b.py`, `tests/unit/b_test.py`, `tests/unit/conftest.py` and `tests/unit/helpers.py`, `app.py` runs pytest on line 2 given `./tests/test_a.py` and `tests/unit/`, on line 3 given `tests/missing.py`, on line 4 given any string, and on lines 5 and 6 given `tests/gone.py`, with a declaration of loads on each, of `tests.unit.helpers` on line 5 and of `tests.gone`, which gives nothing, on line 6; the edges and the unresolved calls of `app.py` are read.
///
/// Expected behavior:
/// - by `child program`, possible and at import, from line 2: to `tests/test_a.py`, `tests/unit/test_b.py`, `tests/unit/b_test.py` and `tests/unit/conftest.py`; and by `declared` from line 5, certain, to `tests/unit/helpers.py`;
/// - the child pytests of lines 3, 4 and 6 are unresolved, as `pytest`; that of line 5 is not.
#[test]
fn a_child_pytest_gives_edges_to_the_tests_that_its_paths_name() {
    let paths = [
        "tests/test_a.py",
        "tests/unit/test_b.py",
        "tests/unit/b_test.py",
        "tests/unit/conftest.py",
        "tests/unit/helpers.py",
    ];
    let mut app = nothing();
    app.calls = vec![
        program(
            Callee::Pytest,
            known(&["./tests/test_a.py", "tests/unit/"]),
            2,
        ),
        program(Callee::Pytest, known(&["tests/missing.py"]), 3),
        program(Callee::Pytest, open(""), 4),
        program(Callee::Pytest, known(&["tests/gone.py"]), 5),
        program(Callee::Pytest, known(&["tests/gone.py"]), 6),
    ];
    app.pragmas = vec![
        pragma("ordy", "loads", &["tests.unit.helpers"], 5),
        pragma("ordy", "loads", &["tests.gone"], 6),
    ];
    app.pragmas_within = vec![None; 2];

    let edges = edges_in(&paths, &app, &[], "app.py");
    let found = built_of(&paths, &app, &[]).unresolved_calls();

    let mut expected = vec![
        ran("tests/test_a.py", 2),
        ran("tests/unit/b_test.py", 2),
        ran("tests/unit/conftest.py", 2),
        ran("tests/unit/test_b.py", 2),
        edge(
            "tests/unit/helpers.py",
            "declared",
            Certainty::Certain,
            Loads::AtImport,
            5,
        ),
    ];
    expected.sort_unstable();
    assert_eq!(edges, expected);
    let lines = [3, 4, 6];
    assert_eq!(
        found,
        lines.map(|line| unresolved("app.py", line, "pytest"))
    );
}

/// A child pytest reads each item that a file or a folder bears as a path and passes over the others, an option's value among them; with `--doctest-modules`, every module beneath a folder that it names; and pytest's own `__main__`, where the codebase holds pytest.
///
/// Scenario: beside `pytest/__init__.py`, `pytest/__main__.py`, `app/__init__.py`, `app/models.py`, `app/test_models.py` and `testing/test_b.py`, `app.py` runs pytest on line 2 given `no:cacheprovider`, `testing` and `other/test_y.py`, which nothing bears, and on line 3 given `--doctest-modules` and `app`; the edges and the unresolved calls of `app.py` are read.
///
/// Expected behavior:
/// - by `child program`, possible and at import: from line 2, to `testing/test_b.py` and to `pytest/__main__.py` and `pytest/__init__.py`; from line 3, to every module under `app`, and to pytest's `__main__` and package;
/// - neither child pytest is unresolved.
#[test]
fn a_child_pytest_reads_each_item_that_a_file_or_a_folder_bears() {
    let paths = [
        "pytest/__init__.py",
        "pytest/__main__.py",
        "app/__init__.py",
        "app/models.py",
        "app/test_models.py",
        "testing/test_b.py",
    ];
    let mut runner = nothing();
    runner.calls = vec![
        program(
            Callee::Pytest,
            known(&["no:cacheprovider", "other/test_y.py", "testing"]),
            2,
        ),
        program(Callee::Pytest, known(&["--doctest-modules", "app"]), 3),
    ];

    let edges = edges_in(&paths, &runner, &[], "app.py");
    let found = built_of(&paths, &runner, &[]).unresolved_calls();

    let mut expected = vec![
        ran("pytest/__init__.py", 2),
        ran("pytest/__main__.py", 2),
        ran("testing/test_b.py", 2),
        ran("app/__init__.py", 3),
        ran("app/models.py", 3),
        ran("app/test_models.py", 3),
    ];
    expected.sort_unstable();
    assert_eq!(edges, expected);
    assert_eq!(found, []);
}
