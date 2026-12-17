// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a file's kind as its path gives it, against 1.21 and 1.22 of `docs/spec/graph.md`.

use crate::graph::Kind;
use crate::written::kind;

/// A file is a test file where its name is `conftest.py`, where its name begins with `test_` or ends with `_test.py`, or where a folder on its path is named `tests`, and a source file otherwise, its path read as it is written.
///
/// Scenario: the members are eleven paths that 1.21 of the graph page gives as test files, and eighteen that it gives as source files. The test files: a `conftest.py` at the top and one under `src/app`; `tests/test_api.py`; `src/app/test_core.py` and `src/app/core_test.py`, each beside the source that it tests; `test_.py` and `_test.py`, the shortest of each name; and four files under a folder `tests` that no name marks, a helper, an `__init__.py`, a file of a folder `tests` inside a package, and a file of data three folders down. The source files: `src/app/core.py`; `src/app/tests.py`, `tests.py`, `src/app/testing.py` and `src/app/test.py`, whose names only resemble the three; `src/app/latest.py` and `src/app/attest_core.py`, which end and begin otherwise; `src/app/contest.py`; `src/app/conftest_utils.py`, whose name only begins with `conftest`; `src/app/core_testing.py` and `src/app/core_test.py.py`, whose names hold `_test` and `_test.py` and end otherwise; a file under a folder `test`, and one under `testing`; a file under `mytests` and one under `tests_old`, whose names only hold `tests`; and `Tests/helpers.py`, `src/app/Test_core.py` and `src/app/core_TEST.py`, which differ by their case.
///
/// Expected behavior:
/// - each of the eleven is a test file;
/// - each of the eighteen is a source file.
#[test]
fn a_file_is_a_test_file_by_its_name_or_by_a_folder_tests_on_its_path_and_a_source_file_otherwise()
{
    let tests = [
        "conftest.py",
        "src/app/conftest.py",
        "tests/test_api.py",
        "src/app/test_core.py",
        "src/app/core_test.py",
        "test_.py",
        "_test.py",
        "tests/helpers.py",
        "tests/__init__.py",
        "src/app/tests/factories.py",
        "tests/data/project/setup.py",
    ];
    let sources = [
        "src/app/core.py",
        "src/app/tests.py",
        "tests.py",
        "src/app/testing.py",
        "src/app/test.py",
        "src/app/latest.py",
        "src/app/attest_core.py",
        "src/app/contest.py",
        "src/app/conftest_utils.py",
        "src/app/core_testing.py",
        "src/app/core_test.py.py",
        "test/util.py",
        "testing/util.py",
        "mytests/x.py",
        "tests_old/x.py",
        "Tests/helpers.py",
        "src/app/Test_core.py",
        "src/app/core_TEST.py",
    ];

    let of_tests = tests.map(kind);
    let of_sources = sources.map(kind);

    assert_eq!(of_tests, [Kind::Test; 11], "{tests:?}");
    assert_eq!(of_sources, [Kind::Source; 18], "{sources:?}");
}
