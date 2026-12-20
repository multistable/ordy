# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of `ordy._child`: each runs a child interpreter where the start-up files are."""

import json
import os
import subprocess
import sys
from collections.abc import Callable
from importlib import metadata
from pathlib import Path
from typing import Final

import pytest

from ordy import _child

Python = Callable[[str], Path]
"""The fixture that gives the Python of a version, where the wheel is installed."""

VERSIONS: Final = ("3.11", "3.15")
"""The oldest Python, which runs the import line of `ordy-recorder.pth`, and one that runs
`ordy-recorder.start` in its place."""

LOADED: Final = {"3.11": [], "3.15": ["ordy", "ordy._child"]}
"""The modules of the package that each version loads as it starts, where nothing asks to hear."""


def child(python: Path, code: str, folder: Path, children: Path | None) -> tuple[int, str, str]:
    """Runs `code` in `folder` by `python`, asked to hear where `children` is named.

    Returns the process's id, and what it printed and what it said of faults.
    """
    environment = {name: value for name, value in os.environ.items() if name != _child.VARIABLE}
    if children is not None:
        environment[_child.VARIABLE] = str(children)
    # The interpreter is a test's own, and so is the code.
    with subprocess.Popen(  # noqa: S603
        [python, "-c", code],
        cwd=folder,
        env=environment,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        encoding="utf-8",
    ) as process:
        out, err = process.communicate()
    assert process.returncode == 0, err
    return process.pid, out, err


def recording(tmp_path: Path) -> tuple[Path, Path]:
    """Makes the top of a repository, with a data file, and a recording's folder of children."""
    top = tmp_path / "top"
    top.mkdir()
    (top / "data.txt").write_text("1\n", encoding="utf-8")
    children = tmp_path / "children"
    children.mkdir()
    (children / _child.TOP).write_text(str(top.resolve()), encoding="utf-8")
    return top, children


@pytest.mark.parametrize("version", VERSIONS)
def test_an_interpreter_that_no_recording_asks_loads_no_extension(
    python: Python, tmp_path: Path, version: str
) -> None:
    """An interpreter where the start-up files are installed, and no recording asks, hears nothing.

    Scenario: a Python of each version where the wheel is installed starts,
    with the recorder's variable unset, and names the modules of the package
    that are loaded.

    Expected behavior:
    - 3.11 loads none, since the import line asks the variable first;
    - 3.15 loads the package and the child module, which its `.start` file
      names, and no extension.
    """
    code = "import sys; print(' '.join(sorted(m for m in sys.modules if m.startswith('ordy'))))"

    _, out, _ = child(python(version), code, tmp_path, None)

    assert out.split() == LOADED[version]


def test_the_child_module_imports_nothing_but_os_and_atexit_until_a_recording_asks(
    tmp_path: Path,
) -> None:
    """The child module, imported and called with no recording asking, imports `os` and `atexit`.

    Scenario: a fresh interpreter that reads no site-packages imports `os`,
    then the child module, from the folder where the wheel is installed, and
    calls its `start`, with the recorder's variable unset.

    Expected behavior:
    - the modules loaded since are the package, the child module and
      `atexit` at most.
    """
    site = str(metadata.distribution("ordy-api").locate_file(""))
    code = (
        f"import os, sys; sys.path.insert(0, {site!r}); before = set(sys.modules); "
        "import ordy._child; ordy._child.start(); print(*sorted(set(sys.modules) - before))"
    )

    # The interpreter is this one, and the code a test's own.
    ran = subprocess.run(  # noqa: S603
        [sys.executable, "-I", "-S", "-c", code],
        capture_output=True,
        check=True,
        cwd=tmp_path,
        encoding="utf-8",
    )

    assert {"ordy", "ordy._child"} <= set(ran.stdout.split()) <= {"atexit", "ordy", "ordy._child"}


@pytest.mark.parametrize("version", VERSIONS)
def test_a_child_that_a_recording_asks_writes_what_it_used_whole(
    python: Python, tmp_path: Path, version: str
) -> None:
    """A child that a recording asks to hear writes its uses, under its id, as it ends.

    Scenario: a Python of each version, where the wheel is installed, reads
    a file of the repository, with the recorder's variable naming a folder
    that holds the repository's top, and prints how many times it hears.

    Expected behavior:
    - it hears once, though Python's site runs the import line of a `.pth`
      file twice in an environment;
    - the folder holds one file more, named by the child's id;
    - it begins with the words that Python was given, and no file loaded
      before the child heard;
    - it says that the child opened the file, by no file of the repository's;
    - its last line says that it is whole.
    """
    top, children = recording(tmp_path)
    code = "open('data.txt').read()\nimport ordy._child\nprint(len(ordy._child.HEARD))"

    pid, out, _ = child(python(version), code, top, children)
    written = sorted(path.name for path in children.iterdir())
    head, *uses, end = (
        json.loads(line)
        for line in (children / f"{pid}.jsonl").read_text(encoding="utf-8").splitlines()
    )

    assert (out, written) == ("1\n", [f"{pid}.jsonl", _child.TOP])
    assert (head["argv"][1:], head["before"], "started" in head) == (["-c", code], [], False)
    assert uses == [{"use": "opened", "path": "data.txt", "files": []}]
    assert end == {"whole": True}


@pytest.mark.parametrize("version", VERSIONS)
def test_a_child_that_replaced_functions_of_python_s_writes_what_it_used_whole(
    python: Python, tmp_path: Path, version: str
) -> None:
    """A child ends as it would unheard, and is heard whole, whatever functions it replaced.

    Scenario: a Python of each version, which a recording asks to hear, reads
    a file of the repository, and then puts a function that raises in the
    place of `open`, `json.JSONEncoder`, `os.getpid`, `os.path.join` and
    `pathlib.Path.open`, for good, and another program, other words and
    another path in the place of `sys.executable`, of `sys.orig_argv` and of
    the variable `PATH`.

    Expected behavior:
    - it says nothing of a fault;
    - its file is whole, says that it opened the file, and names the Python
      that ran, with the words that it was given and the path that it began
      to look for programs on.
    """
    top, children = recording(tmp_path)
    code = (
        "import builtins, json, os, pathlib, sys\nopen('data.txt').read()\n"
        "def broken(*_, **__):\n    raise RuntimeError('replaced')\n"
        "builtins.open = json.JSONEncoder = os.getpid = os.path.join = broken\n"
        "pathlib.Path.open = broken\n"
        "sys.executable = 'another'\n"
        "sys.orig_argv[:] = ['another']\n"
        "os.environ['PATH'] = 'elsewhere'\n"
    )

    pid, _, err = child(python(version), code, top, children)
    head, *uses, end = (
        json.loads(line)
        for line in (children / f"{pid}.jsonl").read_text(encoding="utf-8").splitlines()
    )

    assert (err, end) == ("", {"whole": True})
    assert (head["executable"], head["argv"][1:]) == (str(python(version)), ["-c", code])
    assert head["search"] == os.environ["PATH"]
    assert uses == [{"use": "opened", "path": "data.txt", "files": []}]


def test_on_3_15_the_start_file_stands_in_for_the_import_line(
    python: Python, tmp_path: Path
) -> None:
    """On 3.15, the `.start` file of the same name sets the import line aside: the hook runs once.

    Scenario: a Python 3.15 where the wheel is installed starts, saying what
    it does as it reads its site-packages.

    Expected behavior:
    - it says that the import line of `ordy-recorder.pth` is set aside, for
      `ordy-recorder.start`.
    """
    # The interpreter is a test's own.
    said = subprocess.run(  # noqa: S603
        [python("3.15"), "-v", "-c", "pass"],
        capture_output=True,
        check=True,
        cwd=tmp_path,
        encoding="utf-8",
    )

    assert any(
        "ordy-recorder.pth are suppressed due to matching" in line and "ordy-recorder.start" in line
        for line in said.stderr.splitlines()
    ), said.stderr[-2000:]


def test_on_3_15_a_run_of_pytest_that_makes_each_warning_an_error_passes(
    python: Python, tmp_path: Path
) -> None:
    """On 3.15, pytest run with every warning an error passes, though the `.start` file ran first.

    Scenario: a Python 3.15 where the wheel is installed, whose `.start`
    file imported the package as it started, runs pytest with `-W error` on
    a folder of one passing test, with the recorder's variable unset. Pytest
    marks the package of its plugin `ordy` to be rewritten, and warns of
    one imported before it, unless the package asks it not to.

    Expected behavior:
    - the run exits 0.
    """
    (tmp_path / "test_one.py").write_text("def test_one():\n    pass\n", encoding="utf-8")
    environment = {name: value for name, value in os.environ.items() if name != _child.VARIABLE}

    # The interpreter is a test's own, and so is the folder of tests.
    ran = subprocess.run(  # noqa: S603
        [python("3.15"), "-m", "pytest", "-W", "error", "-p", "no:cacheprovider", tmp_path],
        capture_output=True,
        check=False,
        cwd=tmp_path,
        env=environment,
        encoding="utf-8",
    )

    assert ran.returncode == 0, (ran.stdout + ran.stderr)[-2000:]


def test_on_3_15_a_run_of_pytest_with_no_docstrings_warns_of_no_package_that_it_cannot_rewrite(
    python: Python, tmp_path: Path
) -> None:
    """On 3.15, under `-OO`, which keeps no docstring, the package still asks not to be rewritten.

    Scenario: a Python 3.15 where the wheel is installed, whose `.start`
    file imported the package as it started, runs pytest under `-OO` on a
    folder of one passing test, with pytest's warning of a module imported
    before it could be rewritten made an error. Pytest reads whether a
    module asks not to be rewritten in its docstring.

    Expected behavior:
    - the run exits 0.
    """
    (tmp_path / "test_one.py").write_text("def test_one():\n    pass\n", encoding="utf-8")
    environment = {name: value for name, value in os.environ.items() if name != _child.VARIABLE}
    words = ["-OO", "-m", "pytest", "-W", "error::pytest.PytestAssertRewriteWarning"]

    # The interpreter is a test's own, and so is the folder of tests.
    ran = subprocess.run(  # noqa: S603
        [python("3.15"), *words, "-p", "no:cacheprovider", tmp_path],
        capture_output=True,
        check=False,
        cwd=tmp_path,
        env=environment,
        encoding="utf-8",
    )

    assert ran.returncode == 0, (ran.stdout + ran.stderr)[-2000:]


def test_a_fork_of_a_heard_child_writes_nothing_and_leaves_its_parent_unheard(
    python: Python, tmp_path: Path
) -> None:
    """A process that a heard child forks writes nothing, and the child says it started one.

    Scenario: a heard child forks; the fork reads a file of the repository
    and ends as Python ends, and the child waits for it.

    Expected behavior:
    - the folder holds the child's file alone;
    - the child's first line says that it started a process that it did not
      hear, from no file of the repository's.
    """
    top, children = recording(tmp_path)
    code = (
        "import os\npid = os.fork()\nif pid == 0:\n    open('data.txt').read()\n"
        "    raise SystemExit(0)\nos.waitpid(pid, 0)\n"
    )

    pid, _, _ = child(python("3.15"), code, top, children)
    written = sorted(path.name for path in children.iterdir())
    head = json.loads((children / f"{pid}.jsonl").read_text(encoding="utf-8").splitlines()[0])

    assert written == [f"{pid}.jsonl", _child.TOP]
    assert head["started"] == []


def test_a_child_whose_recording_ended_hears_nothing(python: Python, tmp_path: Path) -> None:
    """A child that the variable names a folder for, which is gone, runs as it would with none.

    Scenario: a Python where the wheel is installed runs with the recorder's
    variable naming a folder that is not there, as a process that outlived a
    recording starts one.

    Expected behavior:
    - it runs, and says nothing of a fault;
    - no folder is made.
    """
    gone = tmp_path / "gone"

    _, _, err = child(python("3.15"), "pass", tmp_path, gone)

    assert err == ""
    assert not gone.exists()
