# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of `ordy.uses`: each makes its uses in this process, beneath a folder of its own."""

import builtins
import functools
import gc
import importlib.util
import inspect
import json
import multiprocessing
import os
import shlex
import sqlite3
import subprocess
import sys
import time
import traceback
import warnings
import weakref
from collections.abc import Callable, Generator
from concurrent.futures import ProcessPoolExecutor
from contextlib import contextmanager
from importlib.machinery import SourceFileLoader
from multiprocessing.process import BaseProcess
from pathlib import Path
from types import FunctionType, ModuleType
from typing import Final, NoReturn

import pytest

from ordy.uses import RUN, Actor, Use, Uses

TEST: Actor = ("test", "test_a.py")
"""The test that each use is credited to, where one is in hand."""


@contextmanager
def heard(top: Path, test: str | None = "test_a.py") -> Generator[Uses]:
    """Hears what the block uses beneath `top`, with `test` in hand."""
    uses = Uses(str(top.resolve()))
    uses.test = test
    uses.start()
    try:
        yield uses
    finally:
        uses.stop()
    assert uses.fault is None


def by_path(uses: Uses) -> dict[str, dict[Use, set[Actor]]]:
    """Returns the uses by their path, and then by the use."""
    made: dict[str, dict[Use, set[Actor]]] = {}
    for use, paths in uses.made.items():
        for path, actors in paths.items():
            made.setdefault(path, {})[use] = actors
    return made


def load(file: Path) -> ModuleType:
    """Runs the code of `file` as a module, as an import of it does."""
    spec = importlib.util.spec_from_file_location(file.stem, file)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def test_a_file_is_opened_where_its_text_its_time_or_its_size_is_asked(tmp_path: Path) -> None:
    """A file is opened where what it holds is asked, and not where it is written anew.

    Scenario: under a test, files are read by `open`, `os.open` and
    `pathlib`, connected to by SQLite, by a path and by an address, asked for
    their size, and looked for
    where there is none; two others are written anew and added to.

    Expected behavior:
    - the test opened each of the first, the absent one too;
    - the last two have no use.
    """
    for name in ("open", "os", "pathlib", "size"):
        (tmp_path / name).touch()

    with heard(tmp_path) as uses:
        (tmp_path / "open").open().close()
        os.close(os.open(tmp_path / "os", os.O_RDONLY))
        (tmp_path / "pathlib").read_bytes()
        sqlite3.connect(tmp_path / "sqlite").close()
        sqlite3.connect(f"file:{tmp_path}/by%20uri?mode=rwc", uri=True).close()
        # `os.path`'s own function, beside those of `pathlib`.
        os.path.getsize(tmp_path / "size")  # noqa: PTH202
        with pytest.raises(FileNotFoundError):
            (tmp_path / "absent").open()
        (tmp_path / "written").write_text("x", encoding="utf-8")
        with (tmp_path / "added").open("a", encoding="utf-8"):
            pass

    assert by_path(uses) == {
        name: {"opened": {TEST}}
        for name in ("open", "os", "pathlib", "sqlite", "by uri", "size", "absent")
    }


@pytest.mark.parametrize(
    ("mode", "reads"),
    [
        ("r", True),
        ("rb", True),
        ("r+", True),
        ("a+", True),
        ("ab+", True),
        ("a", False),
        ("ab", False),
        ("w", False),
        ("w+", False),
        ("x", False),
        ("x+", False),
    ],
)
def test_a_file_is_opened_by_each_mode_but_those_that_write_it_alone(
    tmp_path: Path, mode: str, *, reads: bool
) -> None:
    """A file is opened by each mode of `open` that may read what it holds.

    Scenario: under a test, a file is opened by one mode of `open`: to read,
    to read and write, to add to and read, to add to alone, to write anew
    and to make, as text and as bytes; a file that is made is not there before.

    Expected behavior:
    - the test opened the file where the mode reads, `a+` among them, which
      adds to the file and reads it too;
    - the file has no use where the mode writes alone: `a`, `ab`, `w`, `w+`,
      `x` and `x+`.
    """
    if "x" not in mode:
        (tmp_path / "data").write_text("1", encoding="utf-8")

    with heard(tmp_path) as uses:
        (tmp_path / "data").open(mode).close()

    assert by_path(uses) == ({"data": {"opened": {TEST}}} if reads else {})


def test_a_folder_is_listed_and_a_path_is_checked(tmp_path: Path) -> None:
    """A folder is listed by each way of listing one, and a path is checked by its existence.

    Scenario: under a test, three folders are listed by `os.listdir`, a glob
    and a walk; a path that is absent and two files that are there are asked
    for, by `exists` and by `os.access`; and a path's links are followed.

    Expected behavior:
    - each folder is listed, and the three paths are checked;
    - the path whose links are followed has no use.
    """
    for name in ("listed", "globbed", "walked"):
        (tmp_path / name).mkdir()
    (tmp_path / "there").touch()
    (tmp_path / "present").touch()

    with heard(tmp_path) as uses:
        # It is this function of `os` whose listing is asked about.
        os.listdir(tmp_path / "listed")  # noqa: PTH208
        list((tmp_path / "globbed").glob("*.txt"))
        list(os.walk(tmp_path / "walked"))
        assert not (tmp_path / "absent").exists()
        assert (tmp_path / "present").exists()
        assert os.access(tmp_path / "there", os.R_OK)
        (tmp_path / "followed").resolve()

    made = by_path(uses)
    assert [made[name]["listed"] for name in ("listed", "globbed", "walked")] == [{TEST}] * 3
    assert made["absent"] == {"checked": {TEST}}
    assert made["present"] == {"checked": {TEST}}
    assert made["there"] == {"checked": {TEST}}
    assert "followed" not in made


def test_a_module_is_loaded_where_its_code_runs_and_where_its_name_gives_it(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A module is loaded as its code runs, and again by each test that asks for it by its name.

    Scenario: one test imports a package's module, which imports another; a
    second asks for the first module by `importlib.import_module`, and opens
    the text of the other.

    Expected behavior:
    - the module and its package are loaded by both tests;
    - the module that it imports is loaded by the first test and by the module;
    - its text, read by the second, is opened, and an import opens none.
    """
    (tmp_path / "shop_").mkdir()
    (tmp_path / "shop_" / "__init__.py").touch()
    (tmp_path / "shop_" / "cart.py").write_text("import shop_.tax\n", encoding="utf-8")
    (tmp_path / "shop_" / "tax.py").touch()
    monkeypatch.setattr(sys, "path", [str(tmp_path), *sys.path])
    second: Actor = ("test", "test_b.py")

    with heard(tmp_path) as uses:
        __import__("shop_.cart")
        uses.test = second[1]
        importlib.import_module("shop_.cart")
        (tmp_path / "shop_" / "tax.py").read_text(encoding="utf-8")
    for name in ("shop_", "shop_.cart", "shop_.tax"):
        monkeypatch.delitem(sys.modules, name)

    assert by_path(uses) == {
        "shop_/__init__.py": {"loaded": {TEST, second}},
        "shop_/cart.py": {"loaded": {TEST, second}},
        "shop_/tax.py": {"loaded": {TEST, ("file", "shop_/cart.py")}, "opened": {second}},
    }


def test_a_module_loaded_before_is_credited_to_the_run(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A module that was loaded before the uses are heard is credited to the run.

    Scenario: a module of the folder is among those that Python holds as the
    uses begin to be heard, and nothing is used after.

    Expected behavior:
    - the run loaded the module, which is kept as one loaded before.
    """
    (tmp_path / "early_.py").touch()
    monkeypatch.setitem(sys.modules, "early_", load(tmp_path / "early_.py"))

    with heard(tmp_path) as uses:
        pass

    assert by_path(uses) == {"early_.py": {"loaded": {RUN}}}
    assert uses.before == {"early_.py"}


def test_what_hypothesis_reads_of_a_loaded_module_is_no_use(tmp_path: Path) -> None:
    """A module whose text Hypothesis reads, for the constants in it, is not opened by that.

    Scenario: with no test in hand, a function that bears the name of
    Hypothesis' module asks `inspect` for the file of a loaded module, reads
    it, and reads a data file; then the same function of another library does.

    Expected behavior:
    - by the first, the run opened the data file, and the module has no use;
    - by the second, the run opened the module too.
    """

    def read(module: ModuleType, data: Path) -> None:
        Path(str(inspect.getsourcefile(module))).read_bytes()
        data.read_bytes()

    (tmp_path / "shop_.py").touch()
    (tmp_path / "data.json").touch()
    shop = load(tmp_path / "shop_.py")
    names = {"Path": Path, "inspect": inspect, "str": str}
    mine = FunctionType(read.__code__, names | {"__name__": "hypothesis.internal.constants_ast"})
    other = FunctionType(read.__code__, names | {"__name__": "library"})

    with heard(tmp_path, test=None) as uses:
        mine(shop, tmp_path / "data.json")
        before = by_path(uses)
        other(shop, tmp_path / "data.json")

    assert before == {"data.json": {"opened": {RUN}}}
    assert by_path(uses)["shop_.py"] == {"checked": {RUN}, "opened": {RUN}}


def test_a_data_file_that_a_loader_reads_is_opened(tmp_path: Path) -> None:
    """A file that is read through the import system is opened, though no import asked for it.

    Scenario: under a test, the loader of a module gives the bytes of a data
    file beside it, as `pkgutil.get_data` and `importlib.resources` ask it to.

    Expected behavior:
    - the test opened the data file.
    """
    (tmp_path / "shop_.py").touch()
    (tmp_path / "data.bin").write_bytes(b"x")
    loader = SourceFileLoader("shop_", str(tmp_path / "shop_.py"))

    with heard(tmp_path) as uses:
        assert loader.get_data(str(tmp_path / "data.bin")) == b"x"

    assert by_path(uses)["data.bin"] == {"opened": {TEST}}


def test_a_use_is_credited_to_each_file_whose_code_is_running(tmp_path: Path) -> None:
    """A use is credited to the test in hand, and to each file beneath the top on the stack.

    Scenario: a module of the folder calls another, which opens a file; they
    are called under a test, with no test in hand, and as a fixture that
    outlives the test is made; and then a file is opened by no code of the
    folder, each of the three ways.

    Expected behavior:
    - under a test, the test and both modules opened the file;
    - with no test in hand, both modules and the run;
    - as the fixture is made, the test and both modules;
    - by no code of the folder: the test; the run; the test and the run.
    """
    inner = "def read(path):\n    open(path).close()\n"
    (tmp_path / "inner.py").write_text(inner, encoding="utf-8")
    (tmp_path / "outer.py").write_text("def call(f, *a):\n    f(*a)\n", encoding="utf-8")
    read = load(tmp_path / "inner.py").read
    call = load(tmp_path / "outer.py").call
    modules: set[Actor] = {("file", "inner.py"), ("file", "outer.py")}
    for name in ("a", "b", "c", "d", "e", "f"):
        (tmp_path / name).touch()

    with heard(tmp_path) as uses:
        for test, shared, through, alone in (
            (TEST[1], False, "a", "d"),
            (None, False, "b", "e"),
            (TEST[1], True, "c", "f"),
        ):
            uses.test, uses.shared = test, shared
            call(read, tmp_path / through)
            (tmp_path / alone).open().close()

    opened = uses.made["opened"]
    assert [opened[name] for name in "abc"] == [modules | {TEST}, modules | {RUN}, modules | {TEST}]
    assert [opened[name] for name in "def"] == [{TEST}, {RUN}, {TEST, RUN}]


def test_what_a_module_uses_as_it_is_loaded_is_its_own(tmp_path: Path) -> None:
    """With no test in hand, what a module uses as it is loaded is its own, and not the run's.

    Scenario: with no test in hand, a module that opens a file is run.

    Expected behavior:
    - the module opened the file, and the run did not.
    """
    (tmp_path / "conftest_.py").write_text(
        "open(__file__.replace('.py', '.txt')).close()\n", encoding="utf-8"
    )
    (tmp_path / "conftest_.txt").touch()

    with heard(tmp_path, test=None) as uses:
        load(tmp_path / "conftest_.py")

    assert uses.made["opened"] == {"conftest_.txt": {("file", "conftest_.py")}}
    assert uses.made["loaded"]["conftest_.py"] == {RUN}


@pytest.mark.parametrize(
    "start",
    [
        lambda: subprocess.run([sys.executable, "-c", ""], check=True),
        # Python starts this one by an event of its own, so it is heard here.
        lambda: os.system("true"),  # noqa: S605, S607  # pyright: ignore[reportDeprecated]
        lambda: os.waitpid(os.posix_spawn("/usr/bin/true", ["true"], {}), 0),
        lambda: os.waitpid(os.fork() or os._exit(0), 0),
    ],
    ids=["subprocess", "os.system", "os.posix_spawn", "os.fork"],
)
def test_who_starts_a_program_is_kept(tmp_path: Path, start: Callable[[], object]) -> None:
    """The test that starts a program, or forks, is kept as one whose uses are not all heard.

    Scenario: under a test, a program is started by each way that Python has;
    no child writes what it used.

    Expected behavior:
    - once the children are read, the test is the one that started a program.
    """
    with heard(tmp_path) as uses, warnings.catch_warnings():
        # A fork of a process that runs several threads is warned of.
        warnings.simplefilter("ignore", DeprecationWarning)
        start()
    uses.fold()

    assert uses.starters == {TEST}


def in_a_process(method: str) -> int:
    """Returns the id of a process that `multiprocessing` starts by `method`, as a pool does."""
    with ProcessPoolExecutor(1, mp_context=multiprocessing.get_context(method)) as pool:
        return pool.submit(os.getpid).result()


@pytest.mark.parametrize("method", ["fork", "forkserver", "spawn"])
def test_who_starts_a_process_of_multiprocessing_is_kept(tmp_path: Path, method: str) -> None:
    """The test that starts a process of `multiprocessing` is kept, by each start method.

    Scenario: a pool starts a process by one of the three start methods of
    `multiprocessing`, which for the forkserver starts the server too; then,
    under a test, a second pool starts one by the same method, which the
    forkserver forks over its socket, starting no program.

    Expected behavior:
    - each process is another than this one;
    - the test is the one that started a program.
    """
    with warnings.catch_warnings():
        # A fork of a process that runs several threads is warned of.
        warnings.simplefilter("ignore", DeprecationWarning)
        first = in_a_process(method)
        with heard(tmp_path) as uses:
            second = in_a_process(method)
    uses.fold()

    assert os.getpid() not in {first, second}
    assert uses.starters == {TEST}


def run(words: list[str], folder: Path | None = None) -> int:
    """Starts a program by `words`, in `folder` where one is given, as `subprocess` does.

    Returns its process id, once it has ended.
    """
    # The words are a test's own.
    with subprocess.Popen(words, cwd=folder) as process:  # noqa: S603
        process.wait()
    return process.pid


def started(
    tmp_path: Path, words: list[str], start: Callable[[list[str]], int] = run
) -> tuple[Uses, int]:
    """Starts a program by `words` under a test, as `start` does, and waits for its end.

    Returns the uses, with the folder of children under `tmp_path`, and the
    program's process id.
    """
    children = tmp_path / "children"
    children.mkdir()
    uses = Uses(str(tmp_path.resolve()), str(children))
    uses.test = TEST[1]
    uses.start()
    try:
        pid = start(words)
    finally:
        uses.stop()
    return uses, pid


def wrote(folder: Path, pid: int, head: dict[str, object], end: dict[str, object]) -> Path:
    """Writes what the child `pid` would write, under `folder`: that its `a.py` opened `a.txt`.

    `head` is what its first line says, with no file loaded before it heard
    and this process's path of programs where it names none, and `end` is its
    last line. Returns the file.
    """
    began: dict[str, object] = {"before": [], "search": os.environ["PATH"]}
    lines = [began | head, {"use": "opened", "path": "a.txt", "files": ["a.py"]}, end]
    file = folder / "children" / f"{pid}.jsonl"
    file.write_text("".join(json.dumps(line) + "\n" for line in lines), encoding="utf-8")
    return file


WHOLE: Final[dict[str, object]] = {"whole": True}
"""The last line that a child writes."""

WORDS: Final = [sys.executable, "-c", "pass"]
"""The words that start the child of each case below."""


@pytest.mark.parametrize(
    ("head", "end", "heard"),
    [
        ({"argv": WORDS, "executable": sys.executable}, WHOLE, True),
        ({"argv": ["python", *WORDS[1:]], "executable": sys.executable}, WHOLE, True),
        ({"argv": ["python", *WORDS[1:]], "executable": "/bin/sh"}, WHOLE, False),
        ({"argv": WORDS, "executable": "/bin/sh"}, WHOLE, False),
        ({"argv": ["python", "-c", "x"], "executable": sys.executable}, WHOLE, False),
        (
            {"argv": WORDS, "executable": sys.executable},
            {"use": "opened", "path": "b.txt", "files": []},
            False,
        ),
        ({"argv": WORDS, "executable": sys.executable, "started": ["a.py"]}, WHOLE, True),
    ],
    ids=[
        "the words given",
        "Python's own launcher",
        "another file, under another name",
        "another file, given the words",
        "other words",
        "a file not whole",
        "a child that started another",
    ],
)
def test_a_child_is_heard_where_it_ran_python_first_as_asked_and_wrote_whole(
    tmp_path: Path, head: dict[str, object], end: dict[str, object], *, heard: bool
) -> None:
    """What a child wrote is credited to its starter where Python ran first, as asked, and whole.

    Scenario: under a test, a program is started by its words; then the file
    that the child of that id writes is written in its place: with the same
    words; with another first word, where the file that Python runs as is
    the program's; with another first word and another file; with the same
    words and another file; with other words; without its last line; and
    saying that the child started a process that it did not hear, from `a.py`.

    Expected behavior:
    - where it is heard, the test and the child's file opened `a.txt`, and
      the file is read once;
    - where it is not, the test is a starter, and `a.txt` has no use;
    - a child that started what it did not hear leaves its file a starter
      beside the test.
    """
    uses, pid = started(tmp_path, WORDS)
    file = wrote(tmp_path, pid, head, end)

    uses.fold()

    assert not file.exists()
    if heard:
        assert uses.made["opened"]["a.txt"] == {TEST, ("file", "a.py")}
        assert uses.starters == ({TEST, ("file", "a.py")} if "started" in head else set())
    else:
        assert "a.txt" not in uses.made["opened"]
        assert uses.starters == {TEST}


@pytest.mark.parametrize(
    ("case", "heard"),
    [
        (("#!{python}", "found", "{script}"), True),
        (("#!{python}", "found", "{script} more"), False),
        (("#!{python} -I", "found", "-I {script}"), True),
        (("#!{python} -I -B", "found", "-I -B {script}"), True),
        (("#!{python} -I -B", "found", "'-I -B' {script}"), True),
        (("#!{python} -S", "found", "{script}"), False),
        (("#!/bin/sh", "found", "{script}"), False),
        (("#!/usr/bin/env python3", "found", "{script}"), True),
        (("#!/usr/bin/env python3", "empty:found", "{script}"), True),
        (("#!/usr/bin/env python3", "shims:found", "{script}"), False),
        (("#!/usr/bin/env python3", "plain:found", "{script}"), True),
        (("#!/usr/bin/env -S python3", "found", "{script}"), False),
        (("#!/usr/bin/env python3", "empty", "{script}"), False),
    ],
    ids=[
        "the Python that ran",
        "the Python that ran, given a word more",
        "the Python that ran, given an option",
        "the Python that ran, given two options",
        "the Python that ran, given two options as one word",
        "the Python that ran, and ran itself again without its option",
        "a shell",
        "env, and a name that finds the Python",
        "env, and a name that a later folder holds",
        "env, and a name that finds a shell's script first",
        "env, and a name that finds a file that may not run first",
        "env, given an option",
        "env, and a name that finds nothing",
    ],
)
def test_a_script_is_heard_where_its_first_line_names_the_python_that_ran(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    case: tuple[str, str, str],
    *,
    heard: bool,
) -> None:
    """A script that a child ran is heard where its first line names the Python that ran.

    Scenario: under a test, a script beneath the top is started by its own
    name, with a path of the folders `found`, where `python3` is the Python,
    `empty`, `shims`, where it is a shell's script, and `plain`, where it may
    not run. Then both scripts are gone, and the child's file says that the
    Python ran the script with those words. The script's first line names that
    Python by its path, with those words, with one more, with an option that
    the line gives it first, with two, which one system gives as one word and
    another as two, and with `-S`, which the Python of the child was not
    given; a shell; `env` and `python3`, where the path finds the Python,
    finds it past an empty folder, finds the shell's script before it, and
    finds before it a file that may not run; `env` given an option first; and
    `env` and `python3`, where the path finds nothing.

    Expected behavior:
    - where it is heard, the test and the child's file opened `a.txt`, and
      nobody opened another file: that the script was read for its first line
      is no use;
    - where it is not, the test is a starter, and no file was opened.
    """
    first, search, given = case
    for name in ("found", "empty", "shims", "plain"):
        (tmp_path / name).mkdir()
    (tmp_path / "plain" / "python3").write_text("#!/bin/sh\n", encoding="utf-8")
    ran = tmp_path / "found" / "python3"
    ran.symlink_to(sys.executable)
    shim = tmp_path / "shims" / "python3"
    shim.write_text("#!/bin/sh\n", encoding="utf-8")
    shim.chmod(0o755)
    script = tmp_path / "run"
    script.write_text(first.format(python=ran) + "\n", encoding="utf-8")
    script.chmod(0o755)
    folders = [str(tmp_path / name) for name in search.split(":")]
    monkeypatch.setenv("PATH", os.pathsep.join(folders))
    uses, pid = started(tmp_path, [str(script)])
    script.unlink()
    shim.unlink()
    argv = [str(ran), *shlex.split(given.format(script=script))]
    wrote(tmp_path, pid, {"argv": argv, "executable": str(ran)}, WHOLE)

    uses.fold()

    opened = {"a.txt": {TEST, ("file", "a.py")}} if heard else {}
    assert (uses.made["opened"], uses.starters) == (opened, set() if heard else {TEST})


def spawned(words: list[str], environment: dict[str, str] | None) -> int:
    """Starts a program by `words`, as `os.posix_spawn` does, with `environment` or this process's.

    Returns its process id, once it has ended.
    """
    pid = os.posix_spawn(words[0], words, os.environ if environment is None else environment)
    os.waitpid(pid, 0)
    return pid


def opened(words: list[str], environment: dict[str, str] | None) -> int:
    """Starts a program by `words`, as `subprocess` does, with `environment` or this process's.

    Returns its process id, once it has ended.
    """
    # The words are a test's own.
    with subprocess.Popen(words, env=environment) as process:  # noqa: S603
        process.wait()
    return process.pid


@pytest.mark.parametrize("start", [opened, spawned], ids=["subprocess", "os.posix_spawn"])
@pytest.mark.parametrize("own", [True, False], ids=["its own", "the one of this process"])
def test_a_name_that_a_script_gives_env_is_found_on_the_path_that_the_process_is_given(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    start: Callable[[list[str], dict[str, str] | None], int],
    *,
    own: bool,
) -> None:
    """`env` looks for a name on the path of the process that it runs in, which its starter gives.

    Scenario: under a test, a script whose first line names `env` and
    `python3` is started, by `subprocess` and by `os.posix_spawn`, with
    variables of its own, whose path holds the Python and this process's does
    not, or with this process's, whose path holds it. Then the child's file
    says that the Python ran the script.

    Expected behavior:
    - the child is heard: the test and the child's file opened `a.txt`.
    """
    (tmp_path / "found").mkdir()
    ran = tmp_path / "found" / "python3"
    ran.symlink_to(sys.executable)
    script = tmp_path / "run"
    script.write_text("#!/usr/bin/env python3\n", encoding="utf-8")
    script.chmod(0o755)
    holds = str(tmp_path / "found")
    monkeypatch.setenv("PATH", str(tmp_path) if own else holds)
    given = {**os.environ, "PATH": holds} if own else None
    uses, pid = started(tmp_path, [str(script)], lambda words: start(words, given))
    ended: dict[str, object] = {"argv": [str(ran), str(script)], "executable": str(ran)}
    wrote(tmp_path, pid, ended | {"search": holds}, WHOLE)

    uses.fold()

    assert (uses.made["opened"]["a.txt"], uses.starters) == ({TEST, ("file", "a.py")}, set())


@pytest.mark.parametrize(
    ("case", "heard"),
    [
        (("shims:found", "found", "mapping"), False),
        (("found", "shims:found", "mapping"), True),
        (("shims:found", "found", "putenv"), False),
    ],
    ids=[
        "another mapping, and a shell's script that only the process finds",
        "another mapping, and a shell's script that only the mapping finds",
        "`os.putenv`, and a shell's script that only the process finds",
    ],
)
def test_env_looks_on_the_path_that_the_process_got_and_not_on_the_one_that_python_sees(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, case: tuple[str, str, str], *, heard: bool
) -> None:
    """A script of `env` is heard by the path that its process got, where Python sees another.

    Scenario: under a test, a script whose first line names `env` and
    `python3` is started with none of its own variables. The folder `found`
    holds the Python, and `shims` a shell's script of its name, which may run
    it. The process gets a path that is not the one of `os.environ`: where a
    test put another mapping in its place, and where it set the path by
    `os.putenv`, which that mapping does not see. Then the child's file says
    that the Python ran the script, and names the path that it got.

    Expected behavior:
    - where the process finds the shell's script first, the test is a
      starter, and `a.txt` has no use;
    - where it finds the Python first, the test and the child's file opened
      `a.txt`.
    """
    given, seen, by = case
    for name in ("found", "shims"):
        (tmp_path / name).mkdir()
    ran = tmp_path / "found" / "python3"
    ran.symlink_to(sys.executable)
    script = tmp_path / "run"
    for file, first in (
        (tmp_path / "shims" / "python3", "#!/bin/sh"),
        (script, "#!/usr/bin/env python3"),
    ):
        file.write_text(first + "\n", encoding="utf-8")
        file.chmod(0o755)
    got, shown = (
        os.pathsep.join(str(tmp_path / name) for name in names.split(":"))
        for names in (given, seen)
    )
    if by == "putenv":
        monkeypatch.setenv("PATH", shown)
        os.putenv("PATH", got)
    else:
        monkeypatch.setenv("PATH", got)
        monkeypatch.setattr(os, "environ", {"PATH": shown})

    uses, pid = started(tmp_path, [str(script)])
    ended: dict[str, object] = {"argv": [str(ran), str(script)], "executable": str(ran)}
    wrote(tmp_path, pid, ended | {"search": got}, WHOLE)
    uses.fold()

    assert ("a.txt" in uses.made["opened"], uses.starters) == (heard, set() if heard else {TEST})


@pytest.mark.parametrize("first", ["#!found/python3", "#!/usr/bin/env found/python3"])
def test_a_path_that_a_first_line_names_is_one_from_the_folder_that_the_script_begins_in(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, first: str
) -> None:
    """A relative path in a script's first line leads from the folder that its process begins in.

    Scenario: under a test, a script is started in the folder `in`, named by
    a relative path. Its first line names `found/python3`, itself and by
    `env`: a path that leads to the Python from that folder alone. The
    current folder is another once the script has ended, and the child's file
    says that the Python ran it.

    Expected behavior:
    - the child is heard: the test and the child's file opened `a.txt`.
    """
    folder = tmp_path / "in"
    (folder / "found").mkdir(parents=True)
    ran = folder / "found" / "python3"
    ran.symlink_to(sys.executable)
    (folder / "run").write_text(first + "\n", encoding="utf-8")
    (folder / "run").chmod(0o755)
    monkeypatch.chdir(tmp_path)

    uses, pid = started(tmp_path, ["./run"], lambda words: run(words, Path("in")))
    monkeypatch.chdir(tmp_path / "children")
    wrote(tmp_path, pid, {"argv": [str(ran), "./run"], "executable": str(ran)}, WHOLE)
    uses.fold()

    assert (uses.made["opened"]["a.txt"], uses.starters) == ({TEST, ("file", "a.py")}, set())


@pytest.mark.parametrize(
    ("named", "heard"),
    [
        ("env/python", True),
        ("env/python3", True),
        ("linked/python3", True),
        ("base/python", False),
        ("env/sh", False),
    ],
    ids=[
        "its own name",
        "a link beside it",
        "a link to its folder",
        "a link in another folder",
        "another program in its folder",
    ],
)
def test_a_child_is_heard_where_the_python_that_was_started_is_the_one_that_ran(
    tmp_path: Path, named: str, *, heard: bool
) -> None:
    """A Python is heard where it was started itself, and not where another ran it in its place.

    Scenario: the folders `env` and `base` each hold a link to one Python, as
    a virtual environment and what it was made from do. Under a test, a Python
    is started: the one of `env`, by its own name, by a link beside it and
    through a link to the folder; and the one of `base`. Or a shell is, that
    stands in `env` too. Then the child's file says that the Python of `env`
    ran with those words.

    Expected behavior:
    - where the Python of `env` was started, the test and the child's file
      opened `a.txt`;
    - where the one of `base` was, or the shell, which may have run the other
      in its own place, unheard, the test is a starter, and `a.txt` has no
      use.
    """
    for folder in ("env", "base"):
        (tmp_path / folder).mkdir()
        (tmp_path / folder / "python").symlink_to(sys.executable)
    (tmp_path / "env" / "python3").symlink_to("python")
    (tmp_path / "env" / "sh").symlink_to("/bin/sh")
    (tmp_path / "linked").symlink_to("env", target_is_directory=True)
    words = [str(tmp_path / named), "-c", "pass"]
    uses, pid = started(tmp_path, words)
    head: dict[str, object] = {"argv": words, "executable": str(tmp_path / "env" / "python")}
    wrote(tmp_path, pid, head, WHOLE)

    uses.fold()

    if heard:
        assert (uses.made["opened"]["a.txt"], uses.starters) == ({TEST, ("file", "a.py")}, set())
    else:
        assert ("a.txt" in uses.made["opened"], uses.starters) == (False, {TEST})


@pytest.mark.parametrize("named", ["python3", "tool"])
@pytest.mark.parametrize(
    ("mode", "heard"),
    [(0o755, False), (0o644, True)],
    ids=["a file that may run", "a file that may not"],
)
def test_a_child_is_heard_where_the_first_file_on_the_path_that_may_run_is_the_one_heard(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, named: str, mode: int, *, heard: bool
) -> None:
    """A program found on the path is heard by the first file there that may run, and no later one.

    Scenario: under a test, a program is started by its name, which stands in
    two folders of the path: in the second, as `python3`, the Python itself,
    and as `tool`, a script whose first line names it; in the first, a
    shell's script that runs the second in its own place, which may be run or
    may not. The first folder's file is gone once the program ends, and the
    child's file says that Python ran with the words that each gives it.

    Expected behavior:
    - where the first may be run, what its shell did is not heard: the test
      is a starter, and `a.txt` has no use;
    - where it may not, the second ran: the test and the child's file opened
      `a.txt`.
    """
    first, second = tmp_path / "first", tmp_path / "second"
    first.mkdir()
    second.mkdir()
    (second / "python3").symlink_to(sys.executable)
    (second / "tool").write_text(f"#!{sys.executable}\n", encoding="utf-8")
    (second / "tool").chmod(0o755)
    (first / named).write_text(f'#!/bin/sh\nexec "{second / named}" "$@"\n', encoding="utf-8")
    (first / named).chmod(mode)
    monkeypatch.setenv("PATH", f"{first}{os.pathsep}{second}")
    uses, pid = started(tmp_path, [named, "-c", "pass"])
    (first / named).unlink()
    ran = str(second / named) if named == "python3" else sys.executable
    argv = [named] if named == "python3" else [ran, str(second / named)]
    wrote(tmp_path, pid, {"argv": [*argv, "-c", "pass"], "executable": ran}, WHOLE)

    uses.fold()

    if heard:
        assert (uses.made["opened"]["a.txt"], uses.starters) == ({TEST, ("file", "a.py")}, set())
    else:
        assert ("a.txt" in uses.made["opened"], uses.starters) == (False, {TEST})


@pytest.mark.parametrize("script", ["", "run"], ids=["the Python itself", "a script"])
def test_a_child_is_heard_from_a_whole_folder_while_the_current_folder_is_gone(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, script: str
) -> None:
    """A child given a whole folder to begin in is heard, though its starter's folder is gone.

    Scenario: the current folder is removed. Under a test, the Python is
    started, and then a script whose first line names the Python, each by its
    whole path and in the top, named by its whole path too. The child's file
    says that the Python ran it.

    Expected behavior:
    - the child is heard: the test and the child's file opened `a.txt`.
    """
    (tmp_path / "run").write_text(f"#!{sys.executable}\n", encoding="utf-8")
    (tmp_path / "run").chmod(0o755)
    gone = tmp_path / "gone"
    gone.mkdir()
    monkeypatch.chdir(gone)
    gone.rmdir()
    words = [str(tmp_path / script)] if script else WORDS

    uses, pid = started(tmp_path, words, lambda words: run(words, tmp_path))
    argv = [sys.executable, *words] if script else words
    wrote(tmp_path, pid, {"argv": argv, "executable": sys.executable}, WHOLE)
    uses.fold()

    assert (uses.made["opened"]["a.txt"], uses.starters) == ({TEST, ("file", "a.py")}, set())


def test_a_program_is_looked_for_from_the_folder_that_it_begins_in(tmp_path: Path) -> None:
    """A program named by a relative path is the one that it leads to from the child's folder.

    Scenario: under a test, the script `./tool`, whose first line names the
    Python, is started in the folder that holds it, which is not the current
    one, and the child's file says that the Python ran it there.

    Expected behavior:
    - the child is heard: the test and the child's file opened `a.txt`.
    """
    folder = tmp_path / "in"
    folder.mkdir()
    (folder / "tool").write_text(f"#!{sys.executable}\n", encoding="utf-8")
    (folder / "tool").chmod(0o755)

    uses, pid = started(tmp_path, ["./tool"], lambda words: run(words, folder))
    argv = [sys.executable, "./tool"]
    wrote(tmp_path, pid, {"argv": argv, "executable": sys.executable}, WHOLE)
    uses.fold()

    assert (uses.made["opened"]["a.txt"], uses.starters) == ({TEST, ("file", "a.py")}, set())


@pytest.mark.parametrize(("named", "heard"), [("python3", False), ("./python3", True)])
def test_a_program_that_the_system_looks_for_on_the_path_is_not_heard(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, named: str, *, heard: bool
) -> None:
    """A program that `os.posix_spawnp` finds on the path is not heard, since it says no more of it.

    Scenario: under a test, the Python is started by its name alone, which the
    path holds, and the current folder too, where the system does not look;
    and by a path from the current folder. The child's file says that the
    Python of that folder ran with those words.

    Expected behavior:
    - by its name, the test is a starter, and `a.txt` has no use;
    - by its path, the test and the child's file opened `a.txt`.
    """
    (tmp_path / "python3").symlink_to(sys.executable)
    monkeypatch.setenv("PATH", str(tmp_path))
    monkeypatch.chdir(tmp_path)
    words = [named, "-c", "pass"]

    def spawn(words: list[str]) -> int:
        pid = os.posix_spawnp(words[0], words, os.environ)
        os.waitpid(pid, 0)
        return pid

    uses, pid = started(tmp_path, words, spawn)
    wrote(tmp_path, pid, {"argv": words, "executable": str(tmp_path / "python3")}, WHOLE)

    uses.fold()

    assert ("a.txt" in uses.made["opened"], uses.starters) == (heard, set() if heard else {TEST})


def test_a_module_that_a_child_loaded_before_it_heard_is_one_loaded_before(tmp_path: Path) -> None:
    """A module of the repository that a heard child loaded before it heard is loaded before.

    Scenario: under a test, a program is started by its words; then the file
    that its child writes says, whole and with the same words, that it loaded
    `b.py` before it heard.

    Expected behavior:
    - `b.py` is among the modules loaded before the uses were heard.
    """
    uses, pid = started(tmp_path, WORDS)
    wrote(tmp_path, pid, {"argv": WORDS, "executable": sys.executable, "before": ["b.py"]}, WHOLE)

    uses.fold()

    assert uses.before == {"b.py"}


def test_a_process_is_asked_whether_it_lives_and_never_reaped(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A process that was started lives, to the recorder, until whoever started it reaps it.

    Scenario: under a test, a program is started, and waited for until it
    ends without being reaped; the uses are asked whether a process lives,
    before and after the program is reaped, while `os.kill` is a function
    that a test put there, which finds no process.

    Expected behavior:
    - it lives while it stands unreaped, and the asking reaps nothing: its
      status stays to be read;
    - once reaped, it is forgotten.
    """
    with heard(tmp_path) as uses:
        # The shell on the path is the one that the test runs.
        process = subprocess.Popen(["sh", "-c", "exit 3"], stdout=subprocess.PIPE)  # noqa: S607
    # It has ended once its output closes, and is left unreaped.
    assert process.stdout is not None
    with process.stdout:
        process.stdout.read()
    time.sleep(0.1)

    def kill(*_: object) -> None:
        raise ProcessLookupError

    monkeypatch.setattr(os, "kill", kill)

    lived = uses.lives()
    status = process.wait()

    assert (lived, status, uses.lives(), uses.processes) == (True, 3, False, set())


def test_a_path_outside_the_folder_or_inside_git_is_no_use(tmp_path: Path) -> None:
    """A path that no commit of the repository can hold has no use.

    Scenario: under a test, a file outside the folder is opened, one under
    `.git`, one under `__pycache__`, one whose name begins as the folder's
    does, and a file by its number.

    Expected behavior:
    - none has a use.
    """
    top = tmp_path / "top"
    files = [tmp_path / "out", tmp_path / "topmost", top / ".git" / "a", top / "__pycache__" / "a"]
    for file in files:
        file.parent.mkdir(parents=True, exist_ok=True)
        file.touch()

    with heard(top) as uses:
        for file in files:
            file.open().close()
        with (tmp_path / "out").open() as opened, open(opened.fileno(), closefd=False):
            pass

    assert by_path(uses) == {}


def test_a_path_that_holds_a_null_character_is_no_use(tmp_path: Path) -> None:
    """A path that holds a null character, which no system has a file for, is no use and no fault.

    Scenario: under a test, two such paths are asked whether they are there,
    as a test of a path that a user gives asks: one beneath the folder, that
    ends in the character, and one outside it.

    Expected behavior:
    - neither is there, and neither has a use.
    """
    top = tmp_path / "top"
    top.mkdir()

    with heard(top) as uses:
        there = [(top / "a\0").exists(), (tmp_path / "out\0b").exists()]

    assert there == [False, False]
    assert by_path(uses) == {}


def test_a_path_that_the_system_cannot_name_is_no_use(tmp_path: Path) -> None:
    """A path that no file can have is no use and no fault, and the uses are heard on.

    Scenario: under a test, a path outside the folder that holds a lone
    surrogate, which no file system's text does, is asked whether it is
    there; and then a file beneath the top is opened.

    Expected behavior:
    - the first is not there, and has no use;
    - the second was opened.
    """
    top = tmp_path / "top"
    top.mkdir()
    (top / "a.txt").touch()

    with heard(top) as uses:
        there = (tmp_path / "a\ud800").exists()
        (top / "a.txt").read_text(encoding="utf-8")

    assert there is False
    assert by_path(uses) == {"a.txt": {"opened": {TEST}}}


@pytest.mark.parametrize(
    "use",
    [
        lambda: Path("../top/a.txt").read_text(encoding="utf-8"),
        lambda: Path("../top/a.txt").exists(),
        # A test lists a folder so too, and not by `pathlib` alone.
        lambda: os.listdir("../top"),  # noqa: PTH208
        # The code is the test's own, an empty module's.
        lambda: exec(compile("", "../top/a.py", "exec")),  # noqa: S102
        # The shell on the path is the one that the test runs.
        lambda: subprocess.run(["sh", "-c", ":"], check=True),  # noqa: S607
    ],
    ids=["opened", "checked", "listed", "loaded", "a program"],
)
def test_who_uses_a_relative_path_while_the_current_folder_is_gone_is_a_starter(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, use: Callable[[], object]
) -> None:
    """A relative path may lead to any file while the current folder is gone, and is every file's.

    Scenario: the current folder is removed, beside the top. Under a test, a
    path that leads from it into the top, as the system still finds it, is
    opened, asked for, listed, and run as a module's code; and a program is
    started. Then a file beneath the top is opened by its whole path.

    Expected behavior:
    - nothing is raised into the test, and no fault is kept;
    - the test is a starter, which is credited with every file;
    - the last was opened.
    """
    top, gone = tmp_path / "top", tmp_path / "gone"
    top.mkdir()
    gone.mkdir()
    (top / "a.txt").touch()
    monkeypatch.chdir(gone)
    gone.rmdir()

    with heard(top) as uses:
        use()
        (top / "a.txt").read_text(encoding="utf-8")
    uses.fold()

    assert uses.starters == {TEST}
    assert by_path(uses) == {"a.txt": {"opened": {TEST}}}


def test_a_path_is_told_whatever_a_test_put_in_the_place_of_the_functions_of_paths(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A use is credited by its own path where a test replaced the functions that tell of paths.

    Scenario: a link outside the top leads to a file of it. Under a test,
    `os.getcwd`, `os.readlink`, `os.path.abspath` and `os.path.realpath` are
    replaced by functions that name a folder elsewhere; and one file is
    opened by a relative path, and the other through the link.

    Expected behavior:
    - the test opened both.
    """
    top = tmp_path / "top"
    top.mkdir()
    (top / "a.txt").touch()
    (top / "b.txt").touch()
    (tmp_path / "link").symlink_to("top", target_is_directory=True)
    monkeypatch.chdir(top)

    def elsewhere(*_: object, **__: object) -> str:
        return "/elsewhere"

    with heard(top) as uses, monkeypatch.context() as patch:
        for name in ("os.getcwd", "os.readlink", "os.path.abspath", "os.path.realpath"):
            patch.setattr(name, elsewhere)
        Path("a.txt").read_text(encoding="utf-8")
        (tmp_path / "link" / "b.txt").read_text(encoding="utf-8")

    assert by_path(uses) == {"a.txt": {"opened": {TEST}}, "b.txt": {"opened": {TEST}}}


def test_a_path_that_leads_into_the_folder_by_a_link_is_one_beneath_it(tmp_path: Path) -> None:
    """A path outside the folder that a link leads into it is the path that it leads to.

    Scenario: a link beside the folder leads to it, and under a test a file
    of the folder is opened, and an absent one looked for, through the link.

    Expected behavior:
    - the test opened the one and checked the other, each by its path from
      the folder.
    """
    top = tmp_path / "top"
    top.mkdir()
    (top / "a").touch()
    (tmp_path / "link").symlink_to(top, target_is_directory=True)

    with heard(top) as uses:
        (tmp_path / "link" / "a").open().close()
        assert not (tmp_path / "link" / "b").exists()

    assert by_path(uses) == {"a": {"opened": {TEST}}, "b": {"checked": {TEST}}}


def test_once_stopped_each_function_is_python_s_own(tmp_path: Path) -> None:
    """Once it is stopped, nothing is heard, and each function that was wrapped is as it was.

    Scenario: the uses are heard and stopped, and a file is then opened.

    Expected behavior:
    - `__import__`, `import_module`, `stat`, `lstat` and `access` are the
      functions that they were before;
    - the file has no use.
    """

    def functions() -> list[object]:
        return [__import__, importlib.import_module, os.stat, os.lstat, os.access]

    before = functions()
    with heard(tmp_path) as uses:
        assert functions() != before
    (tmp_path / "a").touch()
    (tmp_path / "a").open().close()

    assert functions() == before
    assert by_path(uses) == {}


def test_a_fault_is_kept_and_does_not_reach_the_code_that_is_heard(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A fault of the recorder is kept, and the code that it hears goes on.

    Scenario: crediting a use is made to raise, and under a test a file that
    is there is opened and asked for.

    Expected behavior:
    - both give what they give unheard;
    - the fault is kept.
    """

    def credit(*_: object) -> None:
        message = "broken"
        raise RuntimeError(message)

    monkeypatch.setattr(Uses, "credit", credit)
    (tmp_path / "a").write_text("x", encoding="utf-8")
    uses = Uses(str(tmp_path.resolve()))
    uses.start()
    try:
        read, there = (tmp_path / "a").read_text(encoding="utf-8"), (tmp_path / "a").exists()
    finally:
        uses.stop()

    assert (read, there) == ("x", True)
    assert uses.fault == "RuntimeError('broken')"


def test_what_the_code_that_is_heard_holds_is_freed_as_before(tmp_path: Path) -> None:
    """What a function holds is freed as it returns, though a use that it made was heard.

    Scenario: with the collector of garbage off, a function that holds an
    object opens a file, asks for another and imports a module.

    Expected behavior:
    - once the function has returned, the object is gone.
    """
    (tmp_path / "a").touch()

    def use() -> weakref.ref[set[str]]:
        held = {"held"}
        (tmp_path / "a").open().close()
        (tmp_path / "b").exists()
        importlib.import_module("json")
        return weakref.ref(held)

    gc.disable()
    try:
        with heard(tmp_path):
            assert use()() is None
    finally:
        gc.enable()


def test_a_warning_names_the_line_that_it_named_before(tmp_path: Path) -> None:
    """A warning that a module gives of its importer still names the importer's line.

    Scenario: a module warns at the stack level `2` as it is loaded, and a
    second module imports it, while uses are heard.

    Expected behavior:
    - the warning names the second module's file and its line.
    """
    old = "import warnings\nwarnings.warn('old', DeprecationWarning, stacklevel=2)\n"
    (tmp_path / "old_.py").write_text(old, encoding="utf-8")
    (tmp_path / "new_.py").write_text("\nimport old_\n", encoding="utf-8")
    with pytest.MonkeyPatch.context() as patch, heard(tmp_path):
        patch.setattr(sys, "path", [str(tmp_path), *sys.path])
        with pytest.warns(DeprecationWarning, match="old") as caught:
            load(tmp_path / "new_.py")
        del sys.modules["old_"]

    assert [(Path(w.filename).name, w.lineno) for w in caught] == [("new_.py", 2)]


MISSING: Final = "no_such_module_of_the_test"
"""A module that no folder holds."""

ABSENT: Final = "/no/such/path/of/the/test"
"""A path that names nothing."""


def called(holder: object, name: str, *args: object) -> object:
    """Calls what `holder` holds under `name` as the call is made, with `args`."""
    return getattr(holder, name)(*args)


def closed() -> BaseProcess:
    """Returns a process of `multiprocessing` that was closed before it started."""
    process = multiprocessing.get_context("spawn").Process()
    process.close()
    return process


def raised_by(call: Callable[[], object]) -> tuple[str, list[tuple[str, str, int | None]]]:
    """Returns what `call` raises, its kind and words, and each frame of its traceback."""
    try:
        call()
    # Whatever it raises is what is compared.
    except Exception as error:  # noqa: BLE001
        frames = traceback.extract_tb(error.__traceback__)
        return f"{type(error).__name__}: {error}", [(f.filename, f.name, f.lineno) for f in frames]
    pytest.fail("the call raised nothing")


CASES: Final[dict[str, tuple[Callable[[], object], str]]] = {
    "builtins.__import__": (lambda: called(builtins, "__import__", MISSING), "ModuleNotFoundError"),
    "importlib.import_module": (
        lambda: called(importlib, "import_module", MISSING),
        "ModuleNotFoundError",
    ),
    "os.stat": (lambda: called(os, "stat", ABSENT), "FileNotFoundError"),
    "os.lstat": (lambda: called(os, "lstat", ABSENT), "FileNotFoundError"),
    "os.access": (lambda: called(os, "access", ABSENT, "read"), "TypeError"),
    "subprocess.Popen._execute_child": (
        lambda: called(subprocess, "Popen", [ABSENT]),
        "FileNotFoundError",
    ),
    "subprocess._fork_exec": (lambda: called(subprocess, "_fork_exec"), "TypeError"),
    "_posixsubprocess.fork_exec": (
        lambda: called(importlib.import_module("_posixsubprocess"), "fork_exec"),
        "TypeError",
    ),
    "os.posix_spawn": (lambda: called(os, "posix_spawn", ABSENT, ["x"], {}), "FileNotFoundError"),
    "os.posix_spawnp": (
        lambda: called(os, "posix_spawnp", "no-such-program", ["x"], {}),
        "FileNotFoundError",
    ),
    "os.fork": (lambda: called(os, "fork", 1), "TypeError"),
    "os.forkpty": (lambda: called(os, "forkpty", 1), "TypeError"),
    "multiprocessing.process.BaseProcess.start": (
        lambda: called(closed(), "start"),
        "ValueError",
    ),
}
"""Each function that the recorder wraps, by its holder's name and its own: a call that makes
it raise, and the kind of what it raises."""


@pytest.mark.parametrize(("call", "kind"), CASES.values(), ids=CASES.keys())
def test_a_wrapped_function_raises_with_the_traceback_that_it_gives_unheard(
    tmp_path: Path, call: Callable[[], object], kind: str
) -> None:
    """A function that the recorder wraps raises as it raises unheard, with the same traceback.

    Scenario: each function that is wrapped is called so that it raises,
    unheard and then under a test: an import of a module that is not there,
    by name and by `import_module`; a look-up of a path that is not there; an
    access asked in a mode that is no number; and a program or a process that
    cannot start, or a function that starts one given what it does not take.

    Expected behavior:
    - each raises its kind;
    - what is compared is the same in both: the kind and the words of the
      error, and each frame of its traceback with its file and its line, so
      that no frame of the recorder's is among them.
    """
    unheard = raised_by(call)
    with heard(tmp_path):
        recorded = raised_by(call)

    assert recorded == unheard
    assert recorded[0].startswith(f"{kind}: ")


def held() -> dict[str, dict[str, object]]:
    """Returns what each module that is loaded holds, and each class that one holds, by name."""
    holders: dict[str, dict[str, object]] = {}
    # What a program puts in `sys.modules` need not be a module, as the `None` that refuses one.
    loaded: list[object] = list(sys.modules.values())
    for module in loaded:
        if isinstance(module, ModuleType):
            names = dict(vars(module))
            holders.setdefault(module.__name__, names)
            for value in names.values():
                if isinstance(value, type):
                    holders.setdefault(
                        f"{value.__module__}.{value.__qualname__}", dict(vars(value))
                    )
    return holders


def test_each_function_that_the_recorder_wraps_is_a_case_of_the_test_of_tracebacks(
    tmp_path: Path,
) -> None:
    """Each function that the recorder puts another in the place of has its case of a traceback.

    Scenario: what each module that is loaded holds, and each class of one,
    is read before the uses are heard and while they are.

    Expected behavior:
    - the names under which another stands while they are heard, each by its
      holder's name and its own, are exactly the cases of the test of
      tracebacks.
    """
    before = held()
    with heard(tmp_path):
        during = held()

    wrapped = {
        f"{holder}.{name}"
        for holder, names in before.items()
        for name, value in names.items()
        if during.get(holder, names).get(name, value) is not value
    }
    assert wrapped == set(CASES)


def test_a_starter_taken_while_heard_raises_once_stopped_as_python_s_own_raises(
    tmp_path: Path,
) -> None:
    """A function that starts a program, taken while heard, raises once stopped as Python's own.

    Scenario: `posix_spawn` is taken while the uses are heard, as `from os
    import posix_spawn` takes it, and called once they are stopped, as is
    Python's own, on a program that is not there.

    Expected behavior:
    - what was taken is not Python's own;
    - both raise the same error, with the same frames: none of the recorder's.
    """
    with heard(tmp_path):
        kept = os.posix_spawn

    assert kept is not os.posix_spawn
    own = os.posix_spawn
    assert raised_by(functools.partial(kept, ABSENT, [ABSENT], {})) == raised_by(
        functools.partial(own, ABSENT, [ABSENT], {})
    )


@pytest.mark.parametrize(
    ("holder", "name"),
    [(builtins, "__import__"), (importlib, "import_module")],
    ids=["__import__", "import_module"],
)
def test_a_warning_of_a_module_that_is_imported_names_the_line_that_it_names_unheard(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, holder: object, name: str
) -> None:
    """A module that warns of who imported it names the same line, by either function that imports.

    Scenario: a module warns as it is loaded, at the stack levels `2` and
    `3`, and is imported by the function that the case names, unheard and
    then under a test.

    Expected behavior:
    - both warnings are given, and each names the same file and line in both.
    """
    warns = "import warnings\nwarnings.warn('2', UserWarning, stacklevel=2)\n"
    warns += "warnings.warn('3', UserWarning, stacklevel=3)\n"
    (tmp_path / "warns_.py").write_text(warns, encoding="utf-8")
    monkeypatch.setattr(sys, "path", [str(tmp_path), *sys.path])

    def named() -> list[tuple[str, str, int]]:
        # The module is loaded anew each time, and is gone once the test is.
        monkeypatch.delitem(sys.modules, "warns_", raising=False)
        with warnings.catch_warnings(record=True) as caught:
            warnings.simplefilter("always")
            called(holder, name, "warns_")
        return [(str(warning.message), warning.filename, warning.lineno) for warning in caught]

    unheard = named()
    with heard(tmp_path):
        recorded = named()

    assert recorded == unheard
    assert [message for message, _, _ in recorded] == ["2", "3"]


def test_an_error_raised_again_through_an_import_keeps_the_traceback_that_it_held(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """An error raised again as a module is imported keeps its traceback, with no frame of ours.

    Scenario: an error is raised and caught, and a module raises that same
    error as `__import__` imports it, unheard and then under a test, each
    time with an error of its own.

    Expected behavior:
    - both give the same frames, at the same lines: the module's, and then the
      two of the error's first raise.
    """

    def fails() -> NoReturn:
        raise ValueError(MISSING)

    def caught() -> ValueError:
        try:
            fails()
        except ValueError as error:
            return error

    (tmp_path / "again_.py").write_text(
        "from keeper_ import saved\nraise saved\n", encoding="utf-8"
    )
    monkeypatch.setattr(sys, "path", [str(tmp_path), *sys.path])

    def again() -> tuple[str, list[tuple[str, str, int | None]]]:
        keeper = ModuleType("keeper_")
        keeper.__dict__["saved"] = caught()
        monkeypatch.setitem(sys.modules, "keeper_", keeper)
        return raised_by(lambda: called(builtins, "__import__", "again_"))

    unheard = again()
    with heard(tmp_path):
        recorded = again()

    assert recorded == unheard
    assert [name for _, name, _ in recorded[1][-3:]] == ["<module>", "caught", "fails"]
