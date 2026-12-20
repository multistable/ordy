# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of `ordy.grimp.exceptions`: grimp 3.20's `tests/unit/test_exceptions.py`, again.

The exceptions are grimp's, under grimp's names: a syntax error's words and
its equality are grimp's own.
"""

import pickle

import pytest

import ordy
from ordy.grimp import exceptions

ERROR = ("path/to/somefile.py", 3, "something wrong")
"""The file, the line and the text of grimp's syntax error."""


def test_str() -> None:
    """A syntax error says its file, its line and its text, as grimp words them.

    Scenario: the error of `path/to/somefile.py`, line 3, `something wrong`.

    Expected behavior:
    - its text is grimp's.
    """
    error = exceptions.SourceSyntaxError(*ERROR)

    assert str(error) == "Syntax error in path/to/somefile.py, line 3: something wrong"


def test_same_values_are_equal() -> None:
    """Two syntax errors of the same file, line and text are equal.

    Scenario: two errors made of the same three values.

    Expected behavior:
    - they are equal, and their hashes are too.
    """
    assert exceptions.SourceSyntaxError(*ERROR) == exceptions.SourceSyntaxError(*ERROR)
    assert hash(exceptions.SourceSyntaxError(*ERROR)) == hash(exceptions.SourceSyntaxError(*ERROR))


@pytest.mark.parametrize(
    "other",
    [
        ("path/to/anotherfile.py", 3, "something wrong"),
        ("path/to/somefile.py", 4, "something wrong"),
        ("path/to/somefile.py", 3, "something else wrong"),
    ],
)
def test_different_values_are_not_equal(other: tuple[str, int, str]) -> None:
    """Two syntax errors of another file, line or text are not equal.

    Scenario: the error of grimp's test against one that differs in its
    file, its line or its text.

    Expected behavior:
    - they are not equal.
    """
    assert exceptions.SourceSyntaxError(*ERROR) != exceptions.SourceSyntaxError(*other)


def test_a_syntax_error_is_pickled_and_read_back_whole() -> None:
    """A syntax error passes between processes whole.

    Scenario: an error is pickled and read back.

    Expected behavior:
    - the error read back equals the first.
    """
    error = exceptions.SourceSyntaxError(*ERROR)

    # The bytes are the test's own, pickled a line before.
    assert pickle.loads(pickle.dumps(error)) == error  # noqa: S301


@pytest.mark.parametrize(
    "error",
    [
        exceptions.ModuleNotPresent,
        exceptions.NoSuchContainer,
        exceptions.NotATopLevelModule,
        exceptions.InvalidModuleExpression,
        exceptions.InvalidImportExpression,
    ],
)
def test_each_exception_is_one_of_grimp_s(error: type[Exception]) -> None:
    """Each exception is a `GrimpException`, so a caller's `except` reads as it did with grimp.

    Scenario: each class of the module that `ordy.grimp` raises.

    Expected behavior:
    - it is a subclass of `GrimpException`, and not of `ValueError`;
    - it is also an `ordy.Refused`.
    """
    assert issubclass(error, exceptions.GrimpException)
    assert not issubclass(error, ValueError)
    assert issubclass(error, ordy.Refused)
