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

Submodule = Callable[[Path, str, dict[str, str]], None]
"""The fixture that commits a submodule in a repository."""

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
    return lambda uses: [
        json.loads(line)
        for line in recording.lines(read, uses, {A[1]}, recording.loaded_before(read, uses))
    ]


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
        "format_version": 1,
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


def test_a_link_that_leads_to_a_name_that_is_not_utf_8_has_the_one_line(
    tmp_path: Path, written: Callable[[Uses], list[dict[str, object]]]
) -> None:
    """What a path through a link leads to has no line where its name is not UTF-8.

    Scenario: a test opens a link that leads to a file whose name is not UTF-8.

    Expected behavior:
    - the link has a line, and what it leads to has none.
    """
    (tmp_path / "link").symlink_to("\udcff")
    uses = Uses(str(tmp_path))
    uses.made["opened"]["link"] = {A}

    _, *rest = written(uses)

    assert rest == [{"path": "link", "opened": [0]}]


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


def test_a_tracked_module_loaded_before_the_recorder_started_makes_the_run_a_starter(
    tmp_path: Path, written: Callable[[Uses], list[dict[str, object]]]
) -> None:
    """The run is written as a starter where a module that git tracks was loaded before.

    Scenario: two modules were loaded before the recorder started: `shop.py`,
    which git tracks, and one of the ignored folder `out`, as a module of a
    virtual environment inside the repository is; the test opened `a.txt`.

    Expected behavior:
    - the run listed the whole tree, and opened each file of Python and
      `a.txt`, beside the test;
    - the ignored module has no line.
    """
    uses = Uses(str(tmp_path))
    uses.before = {"shop.py", "out/plugin.py"}
    uses.made["loaded"]["shop.py"] = {RUN}
    uses.made["loaded"]["out/plugin.py"] = {RUN}
    uses.made["opened"]["a.txt"] = {A}

    head, *rest = written(uses)

    assert head["actors"] == [{"run": True}, {"test": "test_a.py"}]
    assert rest == [
        {"path": "**", "listed": [0]},
        {"path": "a.txt", "opened": [0, 1]},
        {"path": "shop.py", "loaded": [0], "opened": [0]},
        {"path": "test_a.py", "opened": [0]},
        {"path": "test_b.py", "opened": [0]},
    ]


def test_a_module_that_git_does_not_track_loaded_before_makes_the_run_a_starter(
    tmp_path: Path, written: Callable[[Uses], list[dict[str, object]]]
) -> None:
    """The run is written as a starter where a module that git does not track was loaded before.

    Scenario: `plugin.py`, written in the repository and not committed, was
    loaded before the recorder started; the test opened `a.txt`.

    Expected behavior:
    - the run listed the whole tree, and opened each file of Python that git
      tracks and `a.txt`, beside the test;
    - the module has its line, loaded by the run.
    """
    (tmp_path / "plugin.py").write_text("", encoding="utf-8")
    uses = Uses(str(tmp_path))
    uses.before = {"plugin.py"}
    uses.made["loaded"]["plugin.py"] = {RUN}
    uses.made["opened"]["a.txt"] = {A}

    head, *rest = written(uses)

    assert head["actors"] == [{"run": True}, {"test": "test_a.py"}]
    assert rest == [
        {"path": "**", "listed": [0]},
        {"path": "a.txt", "opened": [0, 1]},
        {"path": "plugin.py", "loaded": [0]},
        {"path": "shop.py", "opened": [0]},
        {"path": "test_a.py", "opened": [0]},
        {"path": "test_b.py", "opened": [0]},
    ]


def test_a_module_that_git_ignores_loaded_before_makes_no_starter(
    tmp_path: Path, written: Callable[[Uses], list[dict[str, object]]]
) -> None:
    """A module loaded before the recorder started that git ignores leaves the run as it was.

    Scenario: a module of the ignored folder `out`, as one of a virtual
    environment inside the repository is, was loaded before the recorder
    started; the test opened `a.txt`.

    Expected behavior:
    - the test alone opened `a.txt`, and no line lists the whole tree.
    """
    uses = Uses(str(tmp_path))
    uses.before = {"out/plugin.py"}
    uses.made["loaded"]["out/plugin.py"] = {RUN}
    uses.made["opened"]["a.txt"] = {A}

    head, *rest = written(uses)

    assert head["actors"] == [{"test": "test_a.py"}]
    assert rest == [{"path": "a.txt", "opened": [0]}]


@pytest.mark.parametrize(
    ("used", "expected"),
    [
        ("sub/x.py", [{"path": "sub", "loaded": [0]}, {"path": "sub/x.py", "loaded": [0]}]),
        ("ul/a.py", [{"path": "near/a.py", "loaded": [0]}, {"path": "ul/a.py", "loaded": [0]}]),
        ("out/e.py", [{"path": "out/e.py", "loaded": [0]}]),
    ],
    ids=["submodule", "link-in", "link-out"],
)
def test_a_file_in_a_submodule_or_through_a_link_that_git_does_not_track_is_recorded(
    tmp_path: Path,
    commit: Commit,
    submodule: Submodule,
    used: str,
    expected: list[dict[str, object]],
) -> None:
    """A file in a submodule, or through a link that git does not track, is recorded.

    Scenario: a repository tracks `near/a.py` and holds the submodule `sub`,
    of `x.py`; it does not track `ul`, a link to `near`, nor `out`, a link
    to a folder outside it. The test loaded `used`: the submodule's file, or
    a file through `ul` or through `out`. Git refuses to be asked whether it
    ignores any of these paths.

    Expected behavior:
    - the recording is written, and credits the test with the path, and with
      the entry that git tracks and the file of the repository that the path
      leads to, where it has them (4.7 of the recorder's page).
    """
    top = tmp_path / "top"
    (tmp_path / "far").mkdir()
    (top / "near").mkdir(parents=True)
    commit(top, {"near/a.py": "", "test_a.py": ""})
    submodule(top, "sub", {"x.py": ""})
    (top / "ul").symlink_to("near", target_is_directory=True)
    (top / "out").symlink_to(tmp_path / "far", target_is_directory=True)
    read = checkout.read(str(top))
    uses = Uses(str(top))
    uses.made["loaded"][used] = {A}

    head, *rest = (json.loads(line) for line in recording.lines(read, uses, {A[1]}, set()))

    assert head["actors"] == [{"test": "test_a.py"}]
    assert rest == expected


def test_a_path_beneath_a_folder_that_may_not_be_searched_is_recorded(
    tmp_path: Path, commit: Commit, request: pytest.FixtureRequest
) -> None:
    """A path beneath a folder that may not be searched is recorded, and that folder is no link.

    Scenario: a repository tracks `test_a.py` and ignores `locked/`. The test
    loaded `test_a.py` and opened `locked/inner/x`, then left `locked` with
    no permission to search it, so that whether `inner` is a link cannot be
    looked at; the run ends so. The permission is given back as the test
    ends.

    Expected behavior:
    - the recording is written: the test loaded `test_a.py`, and the ignored
      path has no line.
    """
    commit(tmp_path, {"test_a.py": "", ".gitignore": "locked/\n"})
    locked = tmp_path / "locked"
    (locked / "inner").mkdir(parents=True)
    read = checkout.read(str(tmp_path))
    uses = Uses(str(tmp_path))
    uses.made["loaded"]["test_a.py"] = {A}
    uses.made["opened"]["locked/inner/x"] = {A}
    locked.chmod(0)
    request.addfinalizer(lambda: locked.chmod(0o755))

    head, *rest = (json.loads(line) for line in recording.lines(read, uses, {A[1]}, set()))

    assert head["actors"] == [{"test": "test_a.py"}]
    assert rest == [{"path": "test_a.py", "loaded": [0]}]
