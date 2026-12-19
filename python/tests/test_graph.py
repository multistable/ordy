# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of `ordy.graph`: a graph opened from what a stand-in for the program writes.

The tests never build a graph: a stand-in for the program, a script of
Python that the test writes in the folder that it makes the environment's
folder of scripts, prints the line that the test gives
it and writes the bytes that the test gives it where `--snapshot` asks. The
program's own writing is held by `crates/hosts/ordy/tests/it/profile/snapshot.rs`.
`SHOP` is what `ordy profile --snapshot` wrote of a repository of two files,
none recorded: `app.py`, which imports `lib`, and an empty `lib.py`. A new
major of the snapshot's layout makes it again, with
`ordy profile --snapshot <file>` run in such a repository and the file's
bytes in base64.
"""

import base64
import copy
import dataclasses
import json
import sys
import sysconfig
from pathlib import Path
from typing import Final

import pytest

from ordy import Graph, Refused

SHOP: Final = base64.b64decode(
    "ZnJvemVuIGdyYXBoAQAAAAAAAACsGMqNmaMhshwCAAAAAAAADAAAAAAAAAAoAgAAAAAAAAwAAAAAAAAA"
    "NAIAAAAAAAAEAAAAAAAAADgCAAAAAAAABAAAAAAAAAA8AgAAAAAAAAQAAAAAAAAAQAIAAAAAAAAEAAAA"
    "AAAAAEQCAAAAAAAAAAAAAAAAAABEAgAAAAAAAAgAAAAAAAAATAIAAAAAAAAEAAAAAAAAAFACAAAAAAAA"
    "BAAAAAAAAABUAgAAAAAAAAAAAAAAAAAAVAIAAAAAAAAIAAAAAAAAAFwCAAAAAAAADAAAAAAAAABoAgAA"
    "AAAAAAgAAAAAAAAAcAIAAAAAAAAIAAAAAAAAAHgCAAAAAAAABAAAAAAAAAB8AgAAAAAAAAwAAAAAAAAA"
    "iAIAAAAAAAAAAAAAAAAAAIgCAAAAAAAAAAAAAAAAAACIAgAAAAAAAAwAAAAAAAAAlAIAAAAAAAAEAAAA"
    "AAAAAJgCAAAAAAAAAAAAAAAAAACYAgAAAAAAAAIAAAAAAAAAmgIAAAAAAAAAAAAAAAAAAJoCAAAAAAAA"
    "AAAAAAAAAACaAgAAAAAAAAAAAAAAAAAAmgIAAAAAAAAMAAAAAAAAAKYCAAAAAAAAEAAAAAAAAAC2AgAA"
    "AAAAAAAAAAAAAAAAtgIAAAAAAAAGAAAAAAAAALwCAAAAAAAAAAAAAAAAAAC8AgAAAAAAAAAAAAAAAAAA"
    "AAAAAAYAAAAMAAAAAAAAAAEAAAABAAAAAQAAgAAAAAABAAAAAAAAAAAAAAAQAAAAAAAAAAAAAAD/////"
    "/////wAAAAADAAAABgAAAAAAAAABAAAAAAAAAAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"
    "AAAAAAAAYXBwLnB5bGliLnB5aW1wb3J0IHN0YXRlbWVudGFwcGxpYg=="
)
"""The snapshot of the repository of `app.py` and `lib.py`."""

MAJOR: Final = 12
"""Where a snapshot's major stands: after its signature of 12 bytes."""


def stand_in(
    folder: Path,
    line: object,
    written: bytes | None,
    status: int = 0,
) -> Path:
    """Writes in `folder` a stand-in for the program, and returns where it notes its words.

    The stand-in prints `line` as one line of JSON, or as it is where it is
    text; writes `written` where `--snapshot` asks, where it is given; notes
    its words in `words.json` beside itself; says `panicked` on its error
    stream; and exits with `status`.
    """
    folder.mkdir(parents=True, exist_ok=True)
    printed = line if isinstance(line, str) else json.dumps(line)
    script = folder / "ordy"
    script.write_text(
        f"""#!{sys.executable}
import json, pathlib, sys
words = sys.argv[1:]
pathlib.Path({str(folder / "words.json")!r}).write_text(json.dumps(words))
written = {written!r}
if written is not None:
    pathlib.Path(words[words.index("--snapshot") + 1]).write_bytes(written)
print({printed!r})
print("panicked", file=sys.stderr)
sys.exit({status})
""",
        encoding="utf-8",
    )
    script.chmod(0o755)
    return folder / "words.json"


def scripts_at(monkeypatch: pytest.MonkeyPatch, folder: Path) -> None:
    """Makes `folder` the environment's folder of scripts, where the package finds the program."""

    def scripts(name: str) -> str:
        assert name == "scripts"
        return str(folder)

    monkeypatch.setattr(sysconfig, "get_path", scripts)


def profiled(version: str, revision: object) -> dict[str, object]:
    """Returns the line of a profile that the program at `version` printed of `revision`."""
    result = {"format_version": 0, "producer": f"ordy {version}", "revision": revision}
    return {"format_version": 1, "ok": True, "command": "ordy profile", "result": result}


def test_a_graph_opens_from_the_snapshot_that_the_program_writes(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, workspace_version: str
) -> None:
    """A graph opens from the snapshot that the program writes, and the file goes once it is read.

    Scenario: the stand-in answers a profile of the files as they stand,
    from a program of the workspace's version, and writes the shop's
    snapshot; the graph of `shop` is opened.

    Expected behavior:
    - the graph's files are `app.py` and `lib.py`, and its revision is `None`;
    - the program was asked `profile shop --snapshot <file>`;
    - the file that it wrote is gone.
    """
    noted = stand_in(tmp_path / "bin", profiled(workspace_version, {"working": {}}), SHOP)
    scripts_at(monkeypatch, tmp_path / "bin")

    graph = Graph.open("shop")

    assert graph.files() == ("app.py", "lib.py")
    assert graph.revision is None
    words = json.loads(noted.read_text(encoding="utf-8"))
    assert words[:3] == ["profile", "shop", "--snapshot"]
    assert len(words) == 4
    assert not Path(words[3]).exists()


def test_a_graph_at_a_revision_is_asked_at_it_and_says_it(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, workspace_version: str
) -> None:
    """A graph at a revision is asked at it, and names the revision that was read.

    Scenario: the stand-in answers a profile of the revision `0a1b`; the
    graph of the current folder at `HEAD` is opened.

    Expected behavior:
    - the program was asked `profile . --at HEAD --snapshot <file>`;
    - the graph's revision is `0a1b`.
    """
    fixed = {"fixed": {"id": "0a1b"}}
    noted = stand_in(tmp_path / "bin", profiled(workspace_version, fixed), SHOP)
    scripts_at(monkeypatch, tmp_path / "bin")

    graph = Graph.open(at="HEAD")

    words = json.loads(noted.read_text(encoding="utf-8"))
    assert words[:5] == ["profile", ".", "--at", "HEAD", "--snapshot"]
    assert graph.revision == "0a1b"


def test_a_graph_opened_cannot_be_changed_through_what_the_package_gives(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, workspace_version: str
) -> None:
    """A graph opened cannot be changed through what the package gives, and a copy of it is itself.

    Scenario: the shop's graph is opened; then its revision, the graph that
    the extension module holds, and an attribute of that graph are each set;
    and the graph is copied, shallow and deep.

    Expected behavior:
    - setting the revision or the graph raises `FrozenInstanceError`;
    - setting an attribute of the extension module's graph raises `AttributeError`;
    - the files are a tuple, so that nothing changes them;
    - each copy is the graph itself.
    """
    stand_in(tmp_path / "bin", profiled(workspace_version, {"working": {}}), SHOP)
    scripts_at(monkeypatch, tmp_path / "bin")
    graph = Graph.open()

    with pytest.raises(dataclasses.FrozenInstanceError):
        # Pyright holds the field read-only, and the test sets it all the same.
        graph.revision = "HEAD"  # pyright: ignore[reportAttributeAccessIssue]
    with pytest.raises(dataclasses.FrozenInstanceError):
        # Pyright holds the field read-only, and the test sets it all the same.
        graph.frozen = graph.frozen  # pyright: ignore[reportAttributeAccessIssue]
    with pytest.raises(AttributeError):
        graph.frozen.files = list
    assert graph.files() == ("app.py", "lib.py")
    assert copy.copy(graph) is graph
    assert copy.deepcopy(graph) is graph


def test_the_program_s_refusal_is_raised_with_its_reason(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """The program's refusal is raised as it states it.

    Scenario: the stand-in prints the refusal `no_repository` of the folder
    `/srv`, writes nothing and exits `3`; the graph of `/srv` is opened.

    Expected behavior:
    - `Refused` is raised, its reason `no_repository`, its code `not_found`,
      its message, details and fix the line's.
    """
    error = {
        "code": "not_found",
        "reason": "no_repository",
        "message": "The folder is in no repository.",
        "details": {"folder": "/srv"},
    }
    line = {"format_version": 1, "ok": False, "error": error, "fix": "Run it in a repository."}
    stand_in(tmp_path / "bin", line, None, status=3)
    scripts_at(monkeypatch, tmp_path / "bin")

    with pytest.raises(Refused) as raised:
        Graph.open("/srv")

    refused = raised.value
    assert (refused.reason, refused.code) == ("no_repository", "not_found")
    assert refused.message == "The folder is in no repository."
    assert (refused.details, refused.fix) == ({"folder": "/srv"}, "Run it in a repository.")


def test_an_answer_of_another_version_is_refused(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """An answer from a program of another version is refused, and its file is not read.

    Scenario: the stand-in answers a profile from `ordy 9.9.9`, and writes
    bytes that are no snapshot; the graph is opened.

    Expected behavior:
    - `Refused` is raised, its reason `other_version`, its details naming `ordy 9.9.9`.
    """
    stand_in(tmp_path / "bin", profiled("9.9.9", {"working": {}}), b"no snapshot")
    scripts_at(monkeypatch, tmp_path / "bin")

    with pytest.raises(Refused) as raised:
        Graph.open()

    assert raised.value.reason == "other_version"
    assert raised.value.details == {"producer": "ordy 9.9.9"}


@pytest.mark.parametrize(
    ("written", "why"),
    [
        (b'{"ok":true}', "foreign"),
        (SHOP[:MAJOR] + bytes([SHOP[MAJOR] + 1]) + SHOP[MAJOR + 1 :], "other_layout"),
        (SHOP[:-1] + bytes([SHOP[-1] ^ 0xFF]), "damaged"),
    ],
)
def test_a_file_that_is_no_snapshot_of_this_build_is_refused(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    workspace_version: str,
    written: bytes,
    why: str,
) -> None:
    """A file that is no snapshot that this build reads is refused, and says why.

    Scenario: the stand-in answers a profile of the workspace's version, and
    writes, in turn, a line of JSON; the shop's snapshot with its major
    raised by one; and the shop's snapshot with its last byte changed.

    Expected behavior:
    - `Refused` is raised, its reason `invalid_snapshot`, its details' `why`
      `foreign`, `other_layout` and `damaged` in turn.
    """
    stand_in(tmp_path / "bin", profiled(workspace_version, {"working": {}}), written)
    scripts_at(monkeypatch, tmp_path / "bin")

    with pytest.raises(Refused) as raised:
        Graph.open()

    assert raised.value.reason == "invalid_snapshot"
    assert raised.value.details == {"why": why}


def test_a_line_that_is_no_answer_is_refused_with_how_the_program_exited(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A line that is no answer is refused, with how the program exited and its last word.

    Scenario: the stand-in prints `thread main panicked`, says `panicked`
    on its error stream, and exits `101`.

    Expected behavior:
    - `Refused` is raised, its reason `no_answer`, its details holding the
      status `101` and `panicked`.
    """
    stand_in(tmp_path / "bin", "thread main panicked", None, status=101)
    scripts_at(monkeypatch, tmp_path / "bin")

    with pytest.raises(Refused) as raised:
        Graph.open()

    assert raised.value.reason == "no_answer"
    assert raised.value.details == {"status": 101, "said": "panicked"}


def test_with_no_program_in_the_environment_the_graph_is_refused_whatever_path_holds(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, workspace_version: str
) -> None:
    """With no program in the environment's folder of scripts, opening a graph is refused.

    Scenario: the environment's folder of scripts is an empty folder, and
    `PATH` names a folder that holds a stand-in that would answer; the
    graph is opened.

    Expected behavior:
    - `Refused` is raised, its reason `no_program`, its code `not_found`;
    - the stand-in on `PATH` was never run.
    """
    noted = stand_in(tmp_path / "bin", profiled(workspace_version, {"working": {}}), SHOP)
    monkeypatch.setenv("PATH", str(tmp_path / "bin"))
    (tmp_path / "empty").mkdir()
    scripts_at(monkeypatch, tmp_path / "empty")

    with pytest.raises(Refused) as raised:
        Graph.open()

    assert (raised.value.reason, raised.value.code) == ("no_program", "not_found")
    assert not noted.exists()
