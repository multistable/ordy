# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of `ordy.graph`: a graph opened, and the questions asked of it.

The tests of opening never build a graph: a stand-in for the program, a
script of Python that the test writes and names in the record of a
distribution `ordy` that it installs, prints the line that the test gives it
and writes the bytes that the test gives it where `--snapshot` asks. Those of
the questions open a repository's files with the program that the tree built
(`opened` of `conftest.py`), and hold each answer to what that program prints
of the same question. The program's own writing is held by
`crates/hosts/ordy/tests/it/profile/snapshot.rs`. `SHOP` is what
`ordy profile --snapshot` wrote of a repository of two files, none recorded:
`app.py`, which imports `lib`, and an empty `lib.py`. A new major of the
snapshot's layout makes it again, with `ordy profile --snapshot <file>` run
in such a repository and the file's bytes in base64.
"""

import base64
import copy
import dataclasses
import doctest
import json
import os
import shlex
import subprocess
import sys
import sysconfig
from collections.abc import Callable
from pathlib import Path
from typing import Final, cast

import pytest

from ordy import (
    Chain,
    File,
    Graph,
    Hop,
    Members,
    Package,
    Refused,
    Set,
    Unresolved,
    UnresolvedCall,
    Witness,
)
from ordy.graph import SCRIPT, program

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
    script = folder / SCRIPT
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


def recorded(monkeypatch: pytest.MonkeyPatch, site: Path, script: Path | None) -> None:
    """Installs in `site`, first on Python's path, a distribution `ordy` that records `script`.

    Where `script` is `None`, the record names no program.
    """
    info = site / "ordy-0.0.0.dist-info"
    info.mkdir(parents=True)
    metadata = "Metadata-Version: 2.1\nName: ordy\nVersion: 0.0.0\n"
    (info / "METADATA").write_text(metadata, encoding="utf-8")
    listed = ["ordy-0.0.0.dist-info/METADATA,,"]
    if script is not None:
        listed.append(f"{Path(os.path.relpath(script, site)).as_posix()},,")
    (info / "RECORD").write_text("\n".join(listed) + "\n", encoding="utf-8")
    monkeypatch.setattr(sys, "path", [str(site), *sys.path])


DIGEST: Final = "5d" * 32
"""The digest that the stand-in's profiles give."""

CALL: Final = {"path": "app.py", "line": 3, "called": "importlib.import_module", "tests": 0}
"""The one call not worked out that the stand-in's profiles list."""


def profiled(version: str, revision: object) -> dict[str, object]:
    """Returns the line of a profile that the program at `version` printed of `revision`.

    It gives its digest and its one call not worked out.
    """
    unresolved = {"count": 1, "total": 1, "truncated": False, "calls": [CALL]}
    result = {
        "format_version": 1,
        "producer": f"ordy {version}",
        "revision": revision,
        "digest": DIGEST,
        "unresolved": unresolved,
    }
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
    recorded(monkeypatch, tmp_path / "site", tmp_path / "bin" / SCRIPT)

    graph = Graph.open("shop")

    assert graph.files() == ("app.py", "lib.py")
    assert graph.revision is None
    words = json.loads(noted.read_text(encoding="utf-8"))
    assert words[:3] == ["profile", "shop", "--snapshot"]
    assert len(words) == 4
    assert not Path(words[3]).exists()


def test_a_graph_gives_the_profile_s_digest_and_its_calls_not_worked_out(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, workspace_version: str
) -> None:
    """A graph gives the digest and the calls not worked out that its profile gives.

    Scenario: the stand-in answers a profile whose digest is `5d` 32 times
    and that lists one call of `importlib.import_module`, on line 3 of
    `app.py`, which no test reaches; the graph is opened.

    Expected behavior:
    - `digest` is that text;
    - `unresolved()` holds a total of 1 and that call, with its four fields.
    """
    stand_in(tmp_path / "bin", profiled(workspace_version, {"working": {}}), SHOP)
    recorded(monkeypatch, tmp_path / "site", tmp_path / "bin" / SCRIPT)

    graph = Graph.open()

    assert graph.digest == DIGEST
    call = UnresolvedCall("app.py", 3, "importlib.import_module", 0)
    assert graph.unresolved() == Unresolved(1, (call,))


@pytest.mark.parametrize("left_out", ["digest", "unresolved"])
def test_a_profile_without_its_digest_or_its_calls_is_no_answer(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, workspace_version: str, left_out: str
) -> None:
    """A profile that gives no digest, or no list of the calls not worked out, is no answer.

    Scenario: the stand-in answers a profile of the workspace's version
    without its `digest`, and then without its `unresolved`, writes the
    shop's snapshot and exits `0`; the graph is opened.

    Expected behavior:
    - each is refused `no_answer`, with the exit `0`.
    """
    line = profiled(workspace_version, {"working": {}})
    del cast("dict[str, object]", line["result"])[left_out]
    stand_in(tmp_path / "bin", line, SHOP)
    recorded(monkeypatch, tmp_path / "site", tmp_path / "bin" / SCRIPT)

    with pytest.raises(Refused) as refused:
        Graph.open()

    assert refused.value.reason == "no_answer"
    assert refused.value.details["status"] == 0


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
    recorded(monkeypatch, tmp_path / "site", tmp_path / "bin" / SCRIPT)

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
    recorded(monkeypatch, tmp_path / "site", tmp_path / "bin" / SCRIPT)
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
    recorded(monkeypatch, tmp_path / "site", tmp_path / "bin" / SCRIPT)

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
    recorded(monkeypatch, tmp_path / "site", tmp_path / "bin" / SCRIPT)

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
    recorded(monkeypatch, tmp_path / "site", tmp_path / "bin" / SCRIPT)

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
    recorded(monkeypatch, tmp_path / "site", tmp_path / "bin" / SCRIPT)

    with pytest.raises(Refused) as raised:
        Graph.open()

    assert raised.value.reason == "no_answer"
    assert raised.value.details == {"status": 101, "said": "panicked"}


def test_a_record_that_names_no_program_is_refused_whatever_path_holds(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, workspace_version: str
) -> None:
    """Where the distribution's record names no program, opening a graph is refused.

    Scenario: the distribution `ordy` is installed with a record that names
    no program, and `PATH` names a folder that holds a stand-in that would
    answer; the graph is opened.

    Expected behavior:
    - `Refused` is raised, its reason `no_program`, its code `not_found`;
    - the stand-in on `PATH` was never run.
    """
    noted = stand_in(tmp_path / "bin", profiled(workspace_version, {"working": {}}), SHOP)
    monkeypatch.setenv("PATH", str(tmp_path / "bin"))
    recorded(monkeypatch, tmp_path / "site", None)

    with pytest.raises(Refused) as raised:
        Graph.open()

    assert (raised.value.reason, raised.value.code) == ("no_program", "not_found")
    assert not noted.exists()


def test_no_program_in_the_folder_asked_or_on_path_ever_runs(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, workspace_version: str
) -> None:
    """No program that stands in the folder asked of, or on `PATH`, ever runs.

    Scenario: the folder asked of, which is the current folder and the one
    folder of `PATH`, holds `ordy`, `ordy.bat`, `ordy.cmd` and `ordy.exe`,
    each a program that would note that it ran; the distribution's program
    stands elsewhere; the graph of the current folder is opened.

    Expected behavior:
    - the graph is the shop's, and the distribution's program was asked;
    - none of the four ran.
    """
    repository = tmp_path / "repository"
    repository.mkdir()
    ran = repository / "planted-ran"
    for name in ["ordy", "ordy.bat", "ordy.cmd", "ordy.exe"]:
        planted = repository / name
        planted.write_text(f"#!{sys.executable}\nopen({str(ran)!r}, 'w').close()\n")
        planted.chmod(0o755)
    noted = stand_in(tmp_path / "bin", profiled(workspace_version, {"working": {}}), SHOP)
    recorded(monkeypatch, tmp_path / "site", tmp_path / "bin" / SCRIPT)
    monkeypatch.chdir(repository)
    monkeypatch.setenv("PATH", str(repository))

    graph = Graph.open()

    assert graph.files() == ("app.py", "lib.py")
    assert noted.exists()
    assert not ran.exists()


def test_a_program_installed_for_one_user_is_found(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, workspace_version: str
) -> None:
    """A program that the distribution installed for one user alone is found and run.

    Scenario: the distribution `ordy` is installed in the scheme of one user
    whose base, `PYTHONUSERBASE`, is a folder of the test's, and its program
    in that scheme's folder of scripts; the graph is opened.

    Expected behavior:
    - the user's folder of scripts is not the environment's;
    - the graph is the shop's, opened by that program.
    """
    base = str(tmp_path / "user")
    monkeypatch.setenv("PYTHONUSERBASE", base)
    scheme = sysconfig.get_preferred_scheme("user")
    site = Path(sysconfig.get_path("purelib", scheme, vars={"userbase": base}))
    scripts = Path(sysconfig.get_path("scripts", scheme, vars={"userbase": base}))
    noted = stand_in(scripts, profiled(workspace_version, {"working": {}}), SHOP)
    recorded(monkeypatch, site, scripts / SCRIPT)

    graph = Graph.open()

    assert scripts != Path(sysconfig.get_path("scripts"))
    assert graph.files() == ("app.py", "lib.py")
    assert noted.exists()


def test_a_refusal_of_another_form_is_no_answer_with_how_the_program_exited(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A refusal of another form than the program's is no answer, with how the program exited.

    Scenario: the stand-in prints a line that is not `ok` and holds no
    `error`, says `panicked` on its error stream, and exits `1`.

    Expected behavior:
    - `Refused` is raised, its reason `no_answer`, its details holding the
      status `1` and `panicked`.
    """
    stand_in(tmp_path / "bin", {"format_version": 1, "ok": False}, None, status=1)
    recorded(monkeypatch, tmp_path / "site", tmp_path / "bin" / SCRIPT)

    with pytest.raises(Refused) as raised:
        Graph.open()

    assert raised.value.reason == "no_answer"
    assert raised.value.details == {"status": 1, "said": "panicked"}


def test_an_answer_that_wrote_no_file_is_no_answer(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, workspace_version: str
) -> None:
    """An answer of the package's version that wrote no file is no answer, not the system's error.

    Scenario: the stand-in answers a profile of the workspace's version,
    writes no file, says `panicked` on its error stream and exits `0`.

    Expected behavior:
    - `Refused` is raised, its reason `no_answer`, its details holding the
      status `0` and `panicked`.
    """
    stand_in(tmp_path / "bin", profiled(workspace_version, {"working": {}}), None)
    recorded(monkeypatch, tmp_path / "site", tmp_path / "bin" / SCRIPT)

    with pytest.raises(Refused) as raised:
        Graph.open()

    assert raised.value.reason == "no_answer"
    assert raised.value.details == {"status": 0, "said": "panicked"}


def test_the_extension_module_is_loaded_at_the_first_graph_opened(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    workspace_version: str,
    fresh: Callable[[str, Path], str],
) -> None:
    """The extension module is loaded at the first graph opened, and not before.

    Scenario: the stand-in answers a profile from a program of the
    workspace's version, and writes the shop's snapshot; a fresh interpreter
    takes `Graph` from the package, then opens the graph of `shop`.

    Expected behavior:
    - `ordy._native` is not loaded once `Graph` is taken, and is once the
      graph is opened;
    - the graph's files are `app.py` and `lib.py`.
    """
    stand_in(tmp_path / "bin", profiled(workspace_version, {"working": {}}), SHOP)
    recorded(monkeypatch, tmp_path / "site", tmp_path / "bin" / SCRIPT)
    code = (
        "import json, sys\n"
        "from ordy import Graph\n"
        "taken = 'ordy._native' in sys.modules\n"
        "files = Graph.open('shop').files()\n"
        "print(json.dumps([taken, 'ordy._native' in sys.modules, files]))\n"
    )

    printed = json.loads(fresh(code, tmp_path))

    assert printed == [False, True, ["app.py", "lib.py"]]


def test_the_first_graph_opened_refuses_an_extension_module_of_another_version(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    workspace_version: str,
    fresh: Callable[[str, Path], str],
) -> None:
    """The first graph opened holds the extension module to the package's version as it loads it.

    Scenario: the stand-in answers a profile from a program of the
    workspace's version, and writes the shop's snapshot; a fresh interpreter
    takes `Graph` from the package, then states the package's version as
    `9.9.9`, so that the extension module, built from the workspace's, is of
    another version, and opens the graph of `shop`.

    Expected behavior:
    - opening raises `ImportError`, whose message names the workspace's
      version and `9.9.9`, and says what to do.
    """
    stand_in(tmp_path / "bin", profiled(workspace_version, {"working": {}}), SHOP)
    recorded(monkeypatch, tmp_path / "site", tmp_path / "bin" / SCRIPT)
    code = (
        "from ordy import Graph, version\n"
        "version.VERSION = '9.9.9'\n"
        "try:\n"
        "    Graph.open('shop')\n"
        "except ImportError as error:\n"
        "    print(error)\n"
    )

    printed = fresh(code, tmp_path)

    assert printed == (
        f"The extension module was built from version `{workspace_version}`, and the package "
        "is version `9.9.9`. Install the two from one build.\n"
    )


Opened = Callable[[dict[str, str]], Path]
"""Commits files in the repository that the current folder is the top of (`conftest.py`)."""

STORE: Final = {
    "app.py": (
        "import store.cart\n"
        "from typing import TYPE_CHECKING\n"
        "\n"
        "if TYPE_CHECKING:\n"
        "    import store.words\n"
        "\n"
        "\n"
        "def pay():\n"
        "    import store.tax\n"
    ),
    "store/__init__.py": "",
    "store/cart.py": 'import httpx\n\nPLUGINS = ["store.gift"]\n',
    "store/gift.py": "",
    "store/tax.py": "",
    "store/words.py": "",
    "tests/conftest.py": "import store.gift\n",
    "tests/test_app.py": "import app\n",
}
"""A repository with an edge of each hop word, a possible one, and one that keeps no line.

`app.py` imports `store/cart.py` at import, `store/words.py` for types only
and `store/tax.py` later; `store/cart.py` imports the package `httpx`, and a
string of it names `store/gift.py`, which it may load; and pytest loads
`tests/conftest.py`, which imports `store/gift.py`, for `tests/test_app.py`.
"""


Asking = tuple[str, tuple[str, ...], dict[str, str]]
"""A question: its leaf, its sets, and its other parts by their names."""


def asked(asking: Asking) -> dict[str, object]:
    """Returns the line that the program prints of the question `asking`, at the current folder."""
    leaf, sets, parts = asking
    to = [f"--to={sets[1]}"] if leaf == "why" else []
    options = [f"--{part}={value}" for part, value in parts.items()]
    # The program is the tree's own, and each word the test's.
    ran = subprocess.run(  # noqa: S603
        [program(), leaf, sets[0], *to, *options],
        capture_output=True,
        check=False,
        encoding="utf-8",
    )
    line: dict[str, object] = json.loads(ran.stdout)
    return line


def spelled(answer: object) -> object:
    """Returns an answer as JSON writes the command's result: a field that is `None` left out."""
    if isinstance(answer, tuple):
        return [spelled(each) for each in cast("tuple[object, ...]", answer)]
    if not dataclasses.is_dataclass(answer):
        return answer
    held = {field.name: getattr(answer, field.name) for field in dataclasses.fields(answer)}
    return {name.rstrip("_"): spelled(value) for name, value in held.items() if value is not None}


@pytest.mark.parametrize(
    "asking",
    [
        ("why", ("app.py", "ext:httpx"), {}),
        ("why", ("app.py", "store/gift.py"), {}),
        ("why", ("app.py", "store/words.py"), {"when": "loaded"}),
        ("why", ("tests/test_app.py", "store"), {"avoiding": "app.py", "exclude": "store/cart.py"}),
        ("why", ("tests", "store/gift.py"), {"avoiding": "app.py"}),
        ("why", ("app.py", "app.py union store"), {"only": "app.py"}),
        ("reach", ("app.py",), {}),
        ("reach", ("app.py",), {"when": "at-import", "exclude": "ext:httpx"}),
        ("reach", ("tests/test_app.py",), {"avoiding": "app.py", "only": "store union kind:test"}),
        ("dependents", ("store/gift.py",), {}),
        ("dependents", ("ext:httpx",), {"when": "mentioned", "only": "kind:test"}),
    ],
)
def test_a_question_is_answered_as_its_command_answers_it(opened: Opened, asking: Asking) -> None:
    """A question of a graph is answered field for field as its command answers it.

    Scenario: on the store, each question is asked of the graph and of the
    program: witnesses certain and possible, of each hop word, with a hop that
    keeps no line, of no hop and of none; and sets with each option.

    Expected behavior:
    - the answer holds the result's fields, each under its name, but for the
      three that say what wrote a line and of which files, the two that say
      how a line cut a list, and the count of the calls left unchecked.
    """
    opened(STORE)
    leaf, sets, parts = asking
    result = cast("dict[str, dict[str, object]]", asked(asking)["result"])
    for writer in ("format_version", "producer", "revision"):
        del result[writer]
    # The calls that the program leaves unchecked, which an answer does not count.
    del result["unresolved"]
    for sort in ("files", "packages"):
        if sort in result:
            # How a line cuts its list, which an answer does not.
            del result[sort]["count"], result[sort]["truncated"]

    answer = getattr(Graph.open(), leaf)(*sets, **parts)

    assert spelled(answer) == result


@pytest.mark.parametrize(
    "asking",
    [
        ("why", ("app.py", "ext:httpx"), {}),
        ("reach", ("app.py",), {"when": "at-import"}),
        ("dependents", ("store/cart.py",), {"only": "kind:source"}),
    ],
)
def test_a_graph_at_a_revision_is_answered_as_its_command_answers_at_it(
    opened: Opened, git: Callable[..., str], asking: Asking
) -> None:
    """A question of a graph opened at a revision is answered as its command answers it there.

    Scenario: the store is committed, and then `app.py`, written to import
    nothing, is committed again; each question is asked of the graph opened at
    `HEAD~1` and of the program with `--at HEAD~1`, and of the graph opened as
    the files stand.

    Expected behavior:
    - the program's line says the commit `HEAD~1` by its id;
    - the answer at `HEAD~1` holds the result's fields, each under its name, but
      for the three that say what wrote a line and of which files, the two
      that say how a line cut a list, and the count of the calls left
      unchecked;
    - it is not the answer of the files as they stand, where `app.py` imports
      nothing.
    """
    repository = opened(STORE)
    (repository / "app.py").write_text("x = 1\n", encoding="utf-8")
    git(repository, "commit", "--quiet", "--all", "--message", "two")
    leaf, sets, parts = asking
    result = cast("dict[str, object]", asked((leaf, sets, {**parts, "at": "HEAD~1"}))["result"])
    revision = result.pop("revision")
    for writer in ("format_version", "producer"):
        del result[writer]
    # The calls that the program leaves unchecked, which an answer does not count.
    del result["unresolved"]
    for sort in ("files", "packages"):
        if sort in result:
            # How a line cuts its list, which an answer does not.
            del cast("dict[str, object]", result[sort])["count"]
            del cast("dict[str, object]", result[sort])["truncated"]

    answer = getattr(Graph.open(at="HEAD~1"), leaf)(*sets, **parts)
    standing = getattr(Graph.open(), leaf)(*sets, **parts)

    assert revision == {"fixed": {"id": git(repository, "rev-parse", "HEAD~1").strip()}}
    assert spelled(answer) == result
    assert spelled(standing) != result


def test_the_digest_and_the_calls_not_worked_out_are_those_of_the_program_s_profile(
    opened: Opened,
) -> None:
    """A repository's graph gives the digest and the calls not worked out of the program's profile.

    Scenario: the store, with `store/plugins.py`, which loads a module by a
    name that it makes as it runs, and a test that loads it, is committed;
    the graph is opened as the files stand and at `HEAD`, and the program
    profiles the current folder.

    Expected behavior:
    - both graphs give the digest of the program's line;
    - `unresolved()` holds the line's one call, reached by its one test.
    """
    plugins = "import importlib\n\nloaded = importlib.import_module(name())\n"
    opened(
        {**STORE, "store/plugins.py": plugins, "tests/test_plugins.py": "import store.plugins\n"}
    )
    # The program is the tree's own, and each word the test's.
    ran = subprocess.run(  # noqa: S603
        [program(), "profile"], capture_output=True, check=False, encoding="utf-8"
    )
    result = cast("dict[str, object]", json.loads(ran.stdout)["result"])

    graph, at_head = Graph.open(), Graph.open(at="HEAD")

    assert graph.digest == at_head.digest == result["digest"]
    call = UnresolvedCall("store/plugins.py", 3, "importlib.import_module", 1)
    assert graph.unresolved() == Unresolved(1, (call,))
    assert (
        spelled(graph.unresolved().calls)
        == cast("dict[str, object]", result["unresolved"])["calls"]
    )


def test_why_answers_the_chain_hop_by_hop(opened: Opened) -> None:
    """`why` answers the witness from the first set to the second, hop by hop, or none.

    Scenario: on the store, from `app.py` to `store/gift.py`, then back.

    Expected behavior:
    - the first is possible, since the string's edge is, at import to
      `store/cart.py` on line 1 and then by a string on line 3;
    - the second has no witness.
    """
    opened(STORE)
    graph = Graph.open()

    chain = graph.why("app.py", "store/gift.py")
    back = graph.why("store/gift.py", "app.py")

    assert chain == Chain(
        from_="//app.py",
        to="//store/gift.py",
        when="mentioned",
        avoiding=None,
        witness=Witness(
            certainty="possible",
            weakest="at import",
            start="app.py",
            end="store/gift.py",
            hops=(
                Hop("app.py", 1, "store/cart.py", "certain", "at import", "import statement"),
                Hop("store/cart.py", 3, "store/gift.py", "possible", "at import", "string"),
            ),
        ),
    )
    assert back.witness is None


def test_reach_and_dependents_answer_a_set_each_member_with_how_surely(opened: Opened) -> None:
    """`reach` and `dependents` answer a set, its files and packages, each certain or possible.

    Scenario: on the store, what `store/cart.py` reaches, and what reaches
    `store/gift.py` among the tests.

    Expected behavior:
    - the reach holds `store/cart.py` certainly, `store/gift.py` possibly,
      and the package `httpx`;
    - the dependents hold the test that pytest loads the `conftest.py` for,
      and that file, both certainly, under the selector that narrows them.
    """
    opened(STORE)
    graph = Graph.open()

    reach = graph.reach("store/cart.py")
    tests = graph.dependents("store/gift.py", only="kind:test")

    files = (File("store/cart.py", "certain"), File("store/gift.py", "possible"))
    assert reach == Set(
        selector="reach(//store/cart.py)",
        when="mentioned",
        files=Members(total=2, certain=1, members=files),
        packages=Members(total=1, certain=1, members=(Package("httpx", "certain"),)),
    )
    assert tests.selector == "dependents(//store/gift.py) intersect kind:test"
    assert tests.files.members == (
        File("tests/conftest.py", "certain"),
        File("tests/test_app.py", "certain"),
    )


def test_select_answers_the_set_that_a_selector_names(opened: Opened) -> None:
    """`select` answers the set that a selector names, each member certain or possible.

    Scenario: on the store, a folder less a file; the reach of
    `store/cart.py`, written as a selector; and what is left of the store
    once that reach is taken away.

    Expected behavior:
    - the first lists the folder's other files, certain, under its canonical
      form and the point `mentioned`;
    - the second is what `reach` answers, member for member;
    - the third lists `store/gift.py` possibly, since the reach that it is
      taken from may not hold it, and never `store/cart.py`.
    """
    opened(STORE)
    graph = Graph.open()

    folder = graph.select("store except store/cart.py")
    reach = graph.select("reach(store/cart.py)")
    left = graph.select("store except reach(store/cart.py)")

    others = ("store/__init__.py", "store/gift.py", "store/tax.py", "store/words.py")
    assert (folder.selector, folder.when) == ("//store except //store/cart.py", "mentioned")
    assert folder.files.members == tuple(File(path, "certain") for path in others)
    assert reach == graph.reach("store/cart.py")
    assert left.files.members == (
        File("store/__init__.py", "certain"),
        File("store/gift.py", "possible"),
        File("store/tax.py", "certain"),
        File("store/words.py", "certain"),
    )


SELECTED: Final[list[tuple[str, str | None]]] = [
    ("store except store/cart.py", None),
    ("reach(store/cart.py, when=at-import)", None),
    ("reach(tests/test_app.py) except reach(store/cart.py)", None),
    ("tag:core union units(app.py)", "invalid_selector"),
    ("units(app.py)", "holds_units"),
    ("files(units(app.py))", "holds_units"),
    ("units(missing:)", "holds_units"),
    ("missing:", "holds_missing"),
    ("reach(missing:gone)", "holds_missing"),
    ("store/crat.py union missing:", "holds_missing"),
    ("store/crat.py", "names_nothing"),
]
"""Each selector selected, with the reason that it is refused for, in the order of 7.6, or none."""


@pytest.mark.parametrize(("selector", "reason"), SELECTED)
def test_select_is_answered_and_refused_as_query_answers_it(
    opened: Opened, selector: str, reason: str | None
) -> None:
    """`select` answers a selector field for field as `ordy query` does, and refuses it as it does.

    Scenario: on the store, each selector is selected of the graph and
    queried of the program: a folder less a file, a reach with a point, a
    reach less a reach; a set that no selector writes beside units; units
    alone, inside `files(...)` and beside missing names; missing names
    alone, inside a call and beside a name that names nothing; and a path
    that names nothing.

    Expected behavior:
    - where the line is a result, the answer holds its fields, each under its
      name, but for the three that say what wrote it and the two that say how
      it cut a list;
    - where it is a refusal, `select` raises it with the line's reason, code,
      message, details and fix, in the order `invalid_selector`,
      `holds_units`, `holds_missing`, `names_nothing`, where several hold.
    """
    opened(STORE)
    graph = Graph.open()
    line = asked(("query", (selector,), {}))

    if "error" in line:
        with pytest.raises(Refused) as raised:
            graph.select(selector)
        refused = raised.value
        assert refused.reason == reason
        assert line["error"] == {
            "code": refused.code,
            "reason": refused.reason,
            "message": refused.message,
            "details": refused.details,
        }
        assert line["fix"] == refused.fix
        return
    assert reason is None
    result = cast("dict[str, dict[str, object]]", line["result"])
    for writer in ("format_version", "producer", "revision"):
        del result[writer]
    for sort in ("files", "packages"):
        del result[sort]["count"], result[sort]["truncated"]
    assert spelled(graph.select(selector)) == result


def test_one_selector_gives_each_member_one_certainty_whichever_question_lists_it(
    opened: Opened,
) -> None:
    """A member is as sure in a reach as in the set that the reach's selector names.

    Scenario: on the store, where `tests/test_app.py` loads `store/gift.py`
    surely through its conftest and `store/cart.py` names it in a string that
    it may load, the reach of `tests/test_app.py` less the reach of
    `store/cart.py` is asked of the graph and of the program, and its
    selector is selected.

    Expected behavior:
    - the selector is `reach(//tests/test_app.py) except reach(//store/cart.py)`;
    - the reach lists `store/gift.py` possibly, since the set taken away may
      hold it, and so do the program's line and the set selected;
    - the set selected lists the reach's files and packages, each as surely.
    """
    opened(STORE)
    graph = Graph.open()

    reach = graph.reach("tests/test_app.py", exclude="reach(store/cart.py)")
    line = asked(("reach", ("tests/test_app.py",), {"exclude": "reach(store/cart.py)"}))
    chosen = graph.select(reach.selector)

    assert reach.selector == "reach(//tests/test_app.py) except reach(//store/cart.py)"
    assert File("store/gift.py", "possible") in reach.files.members
    result = cast("dict[str, dict[str, object]]", line["result"])
    assert result["files"]["members"] == spelled(reach.files.members)
    assert (chosen.files, chosen.packages) == (reach.files, reach.packages)


def test_a_set_of_more_than_a_hundred_files_lists_every_one(opened: Opened) -> None:
    """A set lists every member of it, where the command's line lists the first 100.

    Scenario: `app.py` imports 101 modules; what it reaches is asked of the
    graph and of the program, and so is the set of every file.

    Expected behavior:
    - the line lists 100 of 102 files, and they are the first of the answer's;
    - the answer lists all 102, each certain, and counts as many;
    - the set selected is the same.
    """
    modules = [f"m{number:03}" for number in range(101)]
    texts = {f"{module}.py": "" for module in modules}
    opened({**texts, "app.py": "".join(f"import {module}\n" for module in modules)})
    result = cast("dict[str, dict[str, object]]", asked(("reach", ("app.py",), {}))["result"])
    line = result["files"]
    graph = Graph.open()

    reach = graph.reach("app.py").files

    assert (line["count"], line["total"], line["truncated"]) == (100, 102, True)
    assert spelled(reach.members[:100]) == line["members"]
    assert (reach.total, reach.certain) == (102, 102)
    assert reach.members == tuple(File(path, "certain") for path in graph.files())
    assert graph.select("**/*.py").files == reach


REFUSED: Final[list[tuple[Asking, str, str]]] = [
    (("why", ("app.py", "store/crat.py"), {}), "names_nothing", "--to"),
    (("why", ("nothing/*.py", "store"), {"when": "loaded"}), "names_nothing", "<from>"),
    (("why", ("app.py", "../out.py"), {}), "invalid_selector", "--to"),
    (("reach", ("app.py",), {"when": "soon", "only": "self"}), "invalid_point", "--when"),
    (("reach", ("app.py",), {"avoiding": "ext:httpq"}), "names_nothing", "--avoiding"),
    (("reach", ("ap.py union app.py",), {"only": "store/cart.q"}), "names_nothing", "<from>"),
    (("dependents", ("reach(",), {}), "invalid_selector", "<to>"),
    (("dependents", ("app.py",), {"exclude": "siblings(self)"}), "invalid_selector", "--exclude"),
    (("dependents", ("app.py",), {"only": "tsets"}), "names_nothing", "--only"),
]
"""Each question refused, with the reason and the part that it is refused for."""


@pytest.mark.parametrize(("asking", "reason", "option"), REFUSED)
def test_a_question_refused_is_refused_as_its_command_refuses_it(
    opened: Opened, asking: Asking, reason: str, option: str
) -> None:
    """A question refused raises the refusal of its command's line, with the sets offered instead.

    Scenario: on the store, each question is asked of the graph and of the
    program: a point that is none, before a set that no selector writes; a set
    that no selector writes, or that names the member in hand; and a name
    that names nothing, as each part, beside another such name too.

    Expected behavior:
    - the refusal's reason is the one expected, of the part expected;
    - its reason, code, message, details and fix are the line's;
    - its `nearest` are the sets that the line's next actions ask the same
      question of, in their order.
    """
    opened(STORE)
    leaf, sets, parts = asking
    line = asked(asking)
    actions = cast("list[dict[str, str]]", line["next_actions"])
    commands = [shlex.split(action["command"]) for action in actions]

    with pytest.raises(Refused) as raised:
        getattr(Graph.open(), leaf)(*sets, **parts)

    refused = raised.value
    assert (refused.reason, refused.details["option"]) == (reason, option)
    assert line["error"] == {
        "code": refused.code,
        "reason": refused.reason,
        "message": refused.message,
        "details": refused.details,
    }
    assert line["fix"] == refused.fix
    # The set of a leaf's own words stands after its name, and an option's after the option.
    assert list(refused.nearest) == [
        words[2 if option.startswith("<") else words.index(option) + 1]
        for words in commands
        if words[1] == leaf
    ]


def test_a_near_name_that_no_command_line_carries_is_among_the_nearest(opened: Opened) -> None:
    """A set that the command offers on no line, for a control character in it, is still offered.

    Scenario: a repository holds `alone.py` and a file whose name is `new`, a
    line feed and `line.py`; `newline.py` is asked of the graph and of the
    program, and so is `alon.py` with that file to avoid.

    Expected behavior:
    - the nearest of the first is that file, then `alone.py`, and the
      program offers `alone.py` alone; asked of again, it is the file;
    - the nearest of the second is `alone.py`, and the program offers none.
    """
    opened({"alone.py": "", "new\nline.py": ""})
    graph = Graph.open()
    avoided = {"avoiding": '"new\nline.py"'}

    def offered(asking: Asking) -> list[str]:
        actions = cast("list[dict[str, str]]", asked(asking)["next_actions"])
        return [action["command"] for action in actions]

    with pytest.raises(Refused, match="names_nothing") as near:
        graph.reach("newline.py")
    with pytest.raises(Refused, match="names_nothing") as beside:
        graph.reach("alon.py", **avoided)

    described = ["ordy describe reach", "ordy describe"]
    assert near.value.nearest == ('"//new\nline.py"', "//alone.py")
    assert offered(("reach", ("newline.py",), {})) == ["ordy reach //alone.py", *described]
    assert graph.select(near.value.nearest[0]).files.members == (File("new\nline.py", "certain"),)
    assert beside.value.nearest[0] == "//alone.py"
    assert offered(("reach", ("alon.py",), avoided)) == described


EMPTY: Final[list[tuple[Asking, str, str, str]]] = [
    (("reach", ("",), {}), "invalid_selector", "<from>", "missing_option"),
    (("dependents", ("",), {}), "invalid_selector", "<to>", "missing_option"),
    (("why", ("app.py", ""), {}), "invalid_selector", "--to", "invalid_option_use"),
    (("reach", ("app.py",), {"when": ""}), "invalid_point", "--when", "invalid_option_use"),
    (
        ("reach", ("app.py",), {"avoiding": ""}),
        "invalid_selector",
        "--avoiding",
        "invalid_option_use",
    ),
    (("reach", ("app.py",), {"only": ""}), "invalid_selector", "--only", "invalid_option_use"),
    (
        ("reach", ("app.py",), {"exclude": ""}),
        "invalid_selector",
        "--exclude",
        "invalid_option_use",
    ),
]
"""Each question given an empty text, with its reason, its part, and the reason of its line."""


@pytest.mark.parametrize(("asking", "reason", "option", "said"), EMPTY)
def test_an_empty_text_is_a_set_or_a_point_that_reads_as_nothing(
    opened: Opened, asking: Asking, reason: str, option: str, said: str
) -> None:
    """An empty text is refused as what it is given for, where a command line has no value there.

    Scenario: on the store, an empty text is given as each set, as the point,
    and as each keyword that takes a set, to the graph and to the program.

    Expected behavior:
    - the graph refuses it as a set that no selector writes, or as a point
      that is none, of the part that it was given for;
    - the program refuses the same part as one given no value, or not given.
    """
    opened(STORE)
    leaf, sets, parts = asking

    with pytest.raises(Refused) as raised:
        getattr(Graph.open(), leaf)(*sets, **parts)

    error = cast("dict[str, object]", asked(asking)["error"])
    details = cast("dict[str, str]", error["details"])
    assert (raised.value.reason, raised.value.details["option"]) == (reason, option)
    assert (error["reason"], details["option"]) == (said, option)


def test_a_text_that_opens_with_a_dash_is_a_set_as_any_other(opened: Opened) -> None:
    """A set that opens with `-` is a path as any other, where a command line has an option there.

    Scenario: on the store, `-y.py`, which is no file of it, is reached from,
    in the graph and by the program.

    Expected behavior:
    - the graph refuses it as a name that names nothing;
    - the program refuses it as an option that it does not know.
    """
    opened(STORE)

    with pytest.raises(Refused, match="names_nothing") as raised:
        Graph.open().reach("-y.py")

    error = cast("dict[str, object]", asked(("reach", ("-y.py",), {}))["error"])
    assert raised.value.details["name"] == "//-y.py"
    assert (error["reason"], error["details"]) == ("unknown_option", {"option": "-y.py"})


def test_a_name_that_names_nothing_is_refused_with_the_nearest_names(opened: Opened) -> None:
    """A selector whose name names nothing is refused with the sets nearest to it.

    Scenario: on the store, `store/crat.py union app.py` is selected; then a
    folder that is not there; then a quote that is not closed.

    Expected behavior:
    - the first is `names_nothing` of `<selector>`, naming the path, and
      offers the set with `//store/cart.py` in its place first;
    - the second offers at most three;
    - the third is `invalid_selector` at its byte 0, and offers none.
    """
    opened(STORE)
    graph = Graph.open()

    with pytest.raises(Refused, match="names_nothing") as nothing:
        graph.select("store/crat.py union app.py")
    with pytest.raises(Refused, match="names_nothing") as folder:
        graph.select("stroe")
    with pytest.raises(Refused, match="invalid_selector") as unread:
        graph.select('"app.py')

    assert nothing.value.details == {
        "option": "<selector>",
        "selector": "//store/crat.py union //app.py",
        "name": "//store/crat.py",
    }
    assert nothing.value.nearest[0] == "//store/cart.py union //app.py"
    assert 0 < len(folder.value.nearest) <= 3
    assert (unread.value.details["option"], unread.value.details["at"]) == ("<selector>", "0")
    assert unread.value.nearest == ()


def test_a_relative_path_is_read_from_the_repository_s_top(
    opened: Opened, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A selector's relative path is read from the repository's top, whatever the current folder.

    Scenario: the store is opened from its folder `store`, by the path of
    its top, and `store/cart.py` is asked.

    Expected behavior:
    - the set is the file at that path from the top.
    """
    repository = opened(STORE)
    monkeypatch.chdir(repository / "store")

    graph = Graph.open(repository)

    assert graph.select("store/cart.py").files.members == (File("store/cart.py", "certain"),)


def test_a_text_that_is_no_text_raises_python_s_own_error(opened: Opened) -> None:
    """A value that is no text, or a text that no bytes of UTF-8 write, raises Python's error.

    Scenario: on the store, a lone surrogate is given as a set and as an
    option, and a whole number as an option.

    Expected behavior:
    - the surrogate raises `UnicodeEncodeError`, and no refusal;
    - the number raises `TypeError`, which names the option.
    """
    opened(STORE)
    graph = Graph.open()

    with pytest.raises(UnicodeEncodeError, match="surrogates not allowed"):
        graph.select("\ud800")
    with pytest.raises(UnicodeEncodeError, match="surrogates not allowed"):
        graph.why("app.py", "store", avoiding="store/\ud800.py")
    with pytest.raises(TypeError, match="only"):
        # The signature takes a text: the test gives a number to see it refused.
        graph.reach("app.py", only=1)  # pyright: ignore[reportArgumentType]


def test_the_files_of_a_module_are_those_that_bear_its_name(opened: Opened) -> None:
    """A module's files are those whose module name it is, and a file with none is unnamed.

    Scenario: two projects each hold a module `tool`; a package `space`
    with no `__init__.py` holds `inner.py`; and `my-scripts/run.py` stands in
    a folder that no name of Python's writes.

    Expected behavior:
    - `tool` has both files, in their order, and `space.inner` one;
    - `space` has none, and nor has a name that no file bears, the name of
      `my-scripts/run.py` as a path reads among them;
    - `my-scripts/run.py` alone is unnamed.
    """
    project = '[project]\nname = "{}"\nversion = "1"\n'
    opened(
        {
            "one/pyproject.toml": project.format("one"),
            "one/tool.py": "",
            "two/pyproject.toml": project.format("two"),
            "two/tool.py": "",
            "space/inner.py": "",
            "my-scripts/run.py": "",
        }
    )

    graph = Graph.open()

    assert graph.files("tool") == ("one/tool.py", "two/tool.py")
    assert graph.files("space.inner") == ("space/inner.py",)
    assert [graph.files(name) for name in ("space", "nothing", "my-scripts.run", "")] == [()] * 4
    assert graph.unnamed() == ("my-scripts/run.py",)


@pytest.mark.parametrize(
    ("place", "opening", "statements"),
    [
        (("docs", "spec", "python.md"), "In a repository", 8),
        (("python", "README.md"), "In a git repository, run at its top,", 5),
    ],
    ids=["python.md", "README.md"],
)
def test_the_page_s_example_runs_as_it_is_written(
    opened: Opened, place: tuple[str, ...], opening: str, statements: int
) -> None:
    """The example of `docs/spec/python.md`, and the package's page's, run as each is written.

    Scenario: the repository that the pages describe is committed, and each
    statement of the example of a page, `docs/spec/python.md` or the
    package's page on Python's index, `python/README.md`, is run in it, in
    order.

    Expected behavior:
    - each page sets its example up with the sentence that says the tree
      committed here, so that the two cannot part;
    - `python.md` holds eight statements, the package's page five, and each
      prints what its page shows.
    """
    page = Path(__file__).resolve().parents[2].joinpath(*place)
    text = page.read_text(encoding="utf-8")
    opened(
        {
            "app.py": "import shop.cart\n",
            "shop/cart.py": "import httpx\n",
            "my-scripts/run.py": "import app\n",
        }
    )
    example = doctest.DocTestParser().get_doctest(text, {}, page.name, str(page), 0)
    said: list[str] = []

    ran = doctest.DocTestRunner(verbose=False).run(example, out=said.append)

    tree = (
        "whose `app.py` imports `shop.cart` on its line 1, `shop/cart.py` the package"
        " `httpx` on its line 1, and `my-scripts/run.py` `app`:"
    )
    assert f"{opening} {tree}" in text
    assert ("".join(said), ran.failed, ran.attempted) == ("", 0, statements)
