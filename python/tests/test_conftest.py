# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of what the tests share, in `conftest.py`."""

from collections.abc import Callable
from pathlib import Path

import pytest

Python = Callable[[str], Path]
"""The fixture that gives the Python of a version, where the wheel is installed."""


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
