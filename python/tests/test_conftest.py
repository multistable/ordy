# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of what the tests share, in `conftest.py`."""

from collections.abc import Callable
from pathlib import Path
from typing import Final

import pytest

Python = Callable[[str], Path]
"""The fixture that gives the Python of a version, where the wheel is installed."""

Ran = Callable[..., None]
"""The fixture that asserts how a suite that a test ran ended, and names its error."""


def test_a_python_of_a_version_that_is_not_here_fails_the_test_that_asks_for_it(
    python: Python,
) -> None:
    """A test that asks for a Python of a version that uv does not find fails, and says the fix.

    Scenario: a test asks for Python 3.99, which no machine holds.

    Expected behavior:
    - the test fails, and does not skip, and names the command that
      installs the version: a test that runs on a version that is missing
      never passes, nor is it skipped.
    """
    # A skip is caught too, so that a helper that skipped would fail here.
    with pytest.raises((pytest.fail.Exception, pytest.skip.Exception)) as ended:
        python("3.99")

    assert (ended.type, str(ended.value)) == (
        pytest.fail.Exception,
        "No Python 3.99 is here, and a test runs one: `uv python install 3.99`.",
    )


SUITE: Final = "def test_one():\n    pass\n"
"""A test module whose one test passes."""


Suite = tuple[dict[str, str], list[str], int | None, dict[str, int], str]
"""A suite's files, its words, the exit and the counts asserted of it, and what is said of it."""

REFUSES: Final = """
import pytest
def pytest_configure(config):
    raise pytest.UsageError("The tree is no commit.")
"""
"""A plugin that refuses the run."""

RAISES: Final = """
def pytest_collection_finish(session):
    raise OSError("no room is left")
"""
"""A plugin that raises."""

ENDED: Final[dict[str, Suite]] = {
    "a test that raises": (
        {"test_a": "def test_one():\n    raise ValueError('of the suite')\n"},
        [],
        None,
        {"passed": 1},
        "1: ValueError: of the suite",
    ),
    "an assertion": (
        {"test_a": "def test_one():\n    assert 1 == 2\n"},
        [],
        0,
        {},
        "1: assert 1 == 2",
    ),
    "a module that does not compile": (
        {"test_a": "return 1\n"},
        [],
        None,
        {"passed": 1},
        "2: SyntaxError: 'return' outside function",
    ),
    "an option that pytest does not know": (
        {"test_a": SUITE},
        ["--tyop"],
        None,
        {"passed": 1},
        "4: pytest.main(): error: unrecognized arguments: --tyop",
    ),
    "a plugin that refuses the run": (
        {"conftest": REFUSES, "test_a": SUITE},
        [],
        None,
        {"passed": 1},
        "4: ERROR: The tree is no commit.",
    ),
    "a plugin that raises": (
        {"conftest": RAISES, "test_a": SUITE},
        [],
        0,
        {},
        "3: INTERNALERROR> OSError: no room is left",
    ),
    "counts that differ": (
        {"test_a": SUITE},
        [],
        None,
        {"passed": 2, "skipped": 1},
        "0: it counted 1 passed, and was to count 2 passed, 1 skipped",
    ),
    "an exit that differs": ({"conftest": ""}, [], 0, {"passed": 1}, "5: it was to end with 0"),
    "no test": (
        {"conftest": ""},
        [],
        None,
        {"passed": 1},
        "5: it counted no test, and was to count 1 passed",
    ),
}
"""Each suite that ended otherwise than is asserted of it, by what it is."""


@pytest.mark.parametrize("suite", ENDED.values(), ids=ENDED)
def test_a_suite_that_ended_otherwise_is_named_by_its_first_error(
    pytester: pytest.Pytester, assert_ran: Ran, suite: Suite
) -> None:
    """A suite that a test ran and that ended otherwise says why in the failure's first line.

    Scenario: nine suites are run, and each asserted to have ended as it did
    not, by its counts or by its exit: one whose test raises; one whose test
    asserts what is not so; one whose module does not compile; one given an
    option that pytest does not know; one that a plugin refuses to run on, as
    the recorder refuses a tree that is no commit; one in which a plugin
    raises; and, with no error to name, one that passed one test where two
    and one skipped were asserted, and one of no test.

    Expected behavior:
    - the first line of the failure holds the suite's exit status, and then
      the error of its test, of Python's compiler or of pytest; or, where it
      names none, the counts it ended with and those asserted, or the exit
      asserted.
    """
    files, words, status, counts, said = suite
    pytester.makepyfile(**files)
    run = pytester.runpytest_inprocess(*words)

    with pytest.raises(pytest.fail.Exception) as ended:
        assert_ran(run, status, **counts)

    assert str(ended.value).splitlines()[0] == f"The inner suite ended with {said}"


def test_a_suite_that_ended_as_asserted_fails_nothing(
    pytester: pytest.Pytester, assert_ran: Ran
) -> None:
    """A suite that ended with the exit and the counts asserted fails no test.

    Scenario: a suite of one test that passes and one that fails is asserted
    by its counts, by its exit and by both; and one of no test by its exit.

    Expected behavior:
    - nothing is raised.
    """
    pytester.makepyfile(test_a=SUITE + "def test_two():\n    assert False\n")
    run = pytester.runpytest_inprocess()
    none = pytester.runpytest_inprocess("--ignore=test_a.py")

    assert_ran(run, passed=1, failed=1)
    assert_ran(run, 1)
    assert_ran(run, 1, passed=1, failed=1)
    assert_ran(none, 5)
