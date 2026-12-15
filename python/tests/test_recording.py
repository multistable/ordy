# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of `ordy.recording`."""

import json
from collections.abc import Callable
from pathlib import Path

import pytest

from ordy import checkout, recording
from ordy.uses import RUN, Actor, Uses
from ordy.version import VERSION

Commit = Callable[[Path, dict[str, str]], str]
"""The fixture that commits files in a new repository."""

A: Actor = ("test", "test_a.py")
"""A test that the recording speaks for."""

B: Actor = ("test", "test_b.py")
"""A test that it does not."""

SHOP: Actor = ("file", "shop.py")
"""A file of the repository."""


@pytest.fixture
def written(tmp_path: Path, commit: Commit) -> Callable[[Uses], list[dict[str, object]]]:
    """Returns the function that reads the lines that uses are written as, in a repository.

    It tracks `shop.py`, `test_a.py`, `test_b.py`, `a.txt` and `b.txt`, and
    ignores `out`. The recording speaks for `test_a.py` alone.
    """
    names = ("shop.py", "test_a.py", "test_b.py", "a.txt", "b.txt")
    commit(tmp_path, dict.fromkeys(names, "") | {".gitignore": "out\n"})
    read = checkout.read(str(tmp_path))
    return lambda uses: [json.loads(line) for line in recording.lines(read, uses, {A[1]})]


def test_uses_are_written_by_their_path_with_the_places_of_their_actors(
    tmp_path: Path, written: Callable[[Uses], list[dict[str, object]]]
) -> None:
    """The first line states the actors, and each line after it a path and who used it.

    Scenario: a file is opened by a test and a file, a folder that is not
    there is listed by the run, and a module is loaded by the test.

    Expected behavior:
    - the first line holds the format's fields, with the actors in order;
    - each path has one line, in their order, with each use's actors by place.
    """
    uses = Uses(str(tmp_path))
    uses.made["opened"]["a.txt"] = {A, SHOP}
    uses.made["listed"]["new"] = {RUN}
    uses.made["loaded"]["shop.py"] = {A}

    head, *rest = written(uses)
    made = str(head.pop("commit"))

    assert head == {
        "format_version": 0,
        "producer": f"ordy.recorder {VERSION}",
        "name": f"the run at {made[:12]}",
        "whole": True,
        "actors": [{"file": "shop.py"}, {"run": True}, {"test": "test_a.py"}],
    }
    assert rest == [
        {"path": "a.txt", "opened": [0, 2]},
        {"path": "new", "listed": [1]},
        {"path": "shop.py", "loaded": [2]},
    ]


def test_a_path_that_would_explain_too_much_has_no_line(
    tmp_path: Path, written: Callable[[Uses], list[dict[str, object]]]
) -> None:
    """A path has no line where what is known of it does not say who depends on it.

    Scenario: a file is opened by a test that the recording does not speak
    for, alone; another that is there is only checked for; a path that git
    ignores is opened; and one whose name is not UTF-8 is.

    Expected behavior:
    - no path has a line, and the recording names its one test.
    """
    uses = Uses(str(tmp_path))
    uses.made["opened"] |= {"a.txt": {B}, "out": {A}, "\udcff": {A}}
    uses.made["checked"]["b.txt"] = {A}

    head, *rest = written(uses)

    assert head["actors"] == [{"test": "test_a.py"}]
    assert rest == []


def test_who_started_a_program_opened_every_file_that_a_line_explains(
    tmp_path: Path, written: Callable[[Uses], list[dict[str, object]]]
) -> None:
    """An actor that started a program is written as one that opened whatever is explained.

    Scenario: a test starts a program, as does one that the recording does
    not speak for; a file of the repository opened `a.txt`, and none `b.txt`.

    Expected behavior:
    - the test listed the whole tree, and opened each file of Python and
      `a.txt`;
    - `b.txt` has no line, so that its change runs everything.
    """
    uses = Uses(str(tmp_path))
    uses.starters = {A, B}
    uses.made["opened"]["a.txt"] = {SHOP}

    head, *rest = written(uses)

    assert head["actors"] == [{"file": "shop.py"}, {"test": "test_a.py"}]
    assert rest == [
        {"path": "**", "listed": [1]},
        {"path": "a.txt", "opened": [0, 1]},
        {"path": "shop.py", "opened": [1]},
        {"path": "test_a.py", "opened": [1]},
        {"path": "test_b.py", "opened": [1]},
    ]
