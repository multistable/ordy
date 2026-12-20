# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of `ordy._system`: each replaces functions of Python's, as a test of a user's does."""

import os
import stat
from pathlib import Path
from typing import NoReturn

import pytest

from ordy._system import system


def test_no_function_calls_what_a_test_put_in_the_place_of_another(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A function of `system` calls none that a test replaced, however deep it calls it.

    Scenario: a link leads to a folder, which is the current one. Then each
    function that Python's own `realpath`, `abspath`, `samefile` and
    `fsdecode` call by its name in `os`, `os.path` or `stat` is replaced by
    one that raises, and the four are asked by `system`.

    Expected behavior:
    - each answers as it does where nothing is replaced.
    """
    folder, link = str(tmp_path.resolve() / "folder"), str(tmp_path / "link")
    Path(folder).mkdir()
    Path(link).symlink_to("folder", target_is_directory=True)
    monkeypatch.chdir(folder)

    def broken(*_: object, **__: object) -> NoReturn:
        raise AssertionError

    with monkeypatch.context() as patch:
        for name in ("getcwd", "lstat", "stat", "readlink", "fspath"):
            patch.setattr(os, name, broken)
        for name in ("join", "isabs", "normpath", "abspath", "realpath"):
            patch.setattr(os.path, name, broken)
        patch.setattr(stat, "S_ISLNK", broken)
        answers = (
            system.path.realpath(link),
            system.path.abspath("a/../b"),
            system.path.samefile(link, folder),
            system.fsdecode(b"a"),
        )

    assert answers == (folder, system.path.join(folder, "b"), True, "a")


def test_the_variables_are_the_ones_that_the_process_holds(monkeypatch: pytest.MonkeyPatch) -> None:
    """The `environ` of `system` is the mapping that Python made, whatever stands in its place.

    Scenario: a variable is set, and then another mapping, with none, is put
    in the place of `os.environ`.

    Expected behavior:
    - `system` gives the variable.
    """
    monkeypatch.setenv("ORDY_TEST_VARIABLE", "1")
    monkeypatch.setattr(os, "environ", {})

    assert system.environ["ORDY_TEST_VARIABLE"] == "1"
