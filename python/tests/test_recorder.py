# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of `ordy.recorder`: each runs a suite of its own, recorded."""

import builtins
import importlib
import json
import os
import subprocess
import tempfile
import warnings
from collections.abc import Callable
from pathlib import Path
from typing import Final

import pytest

from ordy import _child

pytestmark = pytest.mark.timeout(60)
"""A test of this file has a minute, which ends one that hangs, and not the member's 4 seconds.

It starts about ten programs, git, a pytest and Pythons of its own: half a
second's work on an idle machine, and on a busy one as long as the machine
takes to start them. The limit is an alarm in this process: where it goes off
in a suite that the test runs here, that suite's test fails, though nothing is
wrong in it.
"""

Commit = Callable[[Path, dict[str, str]], str]
"""The fixture that commits files in a new repository."""

Uses = dict[str, dict[str, list[str]]]
"""Each path of a recording, with who made each use of it."""

PASSES = "def test_one():\n    pass\n"
"""A test module whose one test passes."""

CACHED = """\
from functools import cache
from pathlib import Path


@cache
def table():
    return Path(__file__).with_name("table.txt").read_text()
"""
"""A module that reads a file beside it once, on the first call."""


OPTIONS: Final = ("-p", "ordy.recorder", "--ordy-recording=out/recording.jsonl")
"""The words that record a run, into a folder that does not exist."""


def record(pytester: pytest.Pytester, *words: str) -> pytest.RunResult:
    """Runs the suite under the recorder in this process, with `words` after its own options."""
    return pytester.runpytest_inprocess(*OPTIONS, *words)


def assert_ran(run: pytest.RunResult, **outcomes: int) -> None:
    """Asserts that the suite that a test ran ended with `outcomes`, counted as pytest counts them.

    Else the test fails, and the first line of its failure, the one that
    `verify` shows, holds the first error of that suite's tests; or, where the
    run ended before it ran one, the last line of it that names an error. The
    test's own output holds the rest.
    """
    try:
        run.assert_outcomes(**outcomes)
    except (AssertionError, ValueError) as unlike:
        printed = [*run.outlines, *run.errlines]
        raised = [line.removeprefix("E").strip() for line in printed if line.startswith("E  ")]
        ended = [line for line in printed if "error: " in line or "INTERNALERROR> " in line]
        said = "".join(raised[:1] or ended[-1:])
        pytest.fail(f"The inner suite ended with {run.ret:d}: {said}\n{unlike}")


def read(folder: Path, name: str = "recording.jsonl") -> tuple[dict[str, object], list[str], Uses]:
    """Returns the recording's first line, the tests that it names, and its uses by their actors."""
    text = (folder / "out" / name).read_text(encoding="utf-8")
    head, *rest = (json.loads(line) for line in text.splitlines())
    names = ["run" if "run" in a else next(iter(a.values())) for a in head["actors"]]
    tests = [actor["test"] for actor in head["actors"] if "test" in actor]
    uses = {
        line.pop("path"): {use: [names[place] for place in by] for use, by in line.items()}
        for line in rest
    }
    return head, tests, uses


def test_a_suite_that_fails_inside_a_test_is_named_by_its_first_error(
    pytester: pytest.Pytester,
) -> None:
    """A suite that a test ran and that ended otherwise says why in the failure's first line.

    Scenario: a suite whose one test fails is run, and its run asserted to
    have passed one; and so is a run whose option pytest does not know, which
    ends with no line of counts.

    Expected behavior:
    - the first line of the first failure holds the status `1` and the error
      of the suite's own test;
    - that of the second holds the status `4` and what pytest says of the
      option.
    """
    pytester.makepyfile(test_a="def test_one():\n    raise ValueError('of the suite')\n")
    failed = pytester.runpytest_inprocess()
    refused = pytester.runpytest_inprocess("--tyop")

    with pytest.raises(pytest.fail.Exception) as first:
        assert_ran(failed, passed=1)
    with pytest.raises(pytest.fail.Exception) as second:
        assert_ran(refused, passed=1)

    assert [str(found.value).splitlines()[0] for found in (first, second)] == [
        "The inner suite ended with 1: ValueError: of the suite",
        "The inner suite ended with 4: pytest.main(): error: unrecognized arguments: --tyop",
    ]


def test_a_run_writes_a_recording_of_its_commit(pytester: pytest.Pytester, commit: Commit) -> None:
    """A run under the recorder writes a recording of the commit that is checked out.

    Scenario: a suite of one test module that opens a data file is committed,
    and run in a process of its own, as a person runs one.

    Expected behavior:
    - the first line states version `1`, the commit's full id and a whole run;
    - it names the one test module, which opened the data file;
    - the run says how many test modules it recorded.
    """
    body = "def test_one():\n    open('data.txt').close()\n"
    made = commit(pytester.path, {"test_a.py": body, "data.txt": "x"})

    run = pytester.runpytest_subprocess(*OPTIONS)
    head, tests, uses = read(pytester.path)

    assert_ran(run, passed=1)
    assert (head["format_version"], head["commit"], head["whole"]) == (1, made, True)
    assert tests == ["test_a.py"]
    assert uses == {"data.txt": {"opened": ["test_a.py"]}}
    run.stdout.fnmatch_lines(["*= ordy =*", "Test modules recorded in *recording.jsonl`: 1."])


def test_two_runs_at_one_commit_write_the_same_bytes(
    pytester: pytest.Pytester, commit: Commit
) -> None:
    """A run writes over the recording that stood there, and the same bytes where nothing changed.

    Scenario: a suite whose test opens a data file is recorded twice.

    Expected behavior:
    - the second recording holds the bytes of the first.
    """
    body = "def test_one():\n    open('data.txt').close()\n"
    commit(pytester.path, {"test_a.py": body, "data.txt": "x", ".gitignore": "out\n"})

    record(pytester)
    first = (pytester.path / "out" / "recording.jsonl").read_bytes()
    record(pytester)

    assert (pytester.path / "out" / "recording.jsonl").read_bytes() == first


def test_without_its_option_the_recorder_does_nothing(pytester: pytest.Pytester) -> None:
    """The recorder does nothing without its option.

    Scenario: a suite that is in no repository is run with the plugin loaded,
    and with no `--ordy-recording`.

    Expected behavior:
    - the test passes, and the run has no section `ordy`, nor a line that
      names a recording.
    """
    pytester.makepyfile(test_a=PASSES)

    run = pytester.runpytest_inprocess("-p", "ordy.recorder")

    assert_ran(run, passed=1)
    run.stdout.no_fnmatch_line("*= ordy =*")
    run.stdout.no_fnmatch_line("*recording*")


def test_a_tree_that_is_no_commit_is_refused(pytester: pytest.Pytester, commit: Commit) -> None:
    """A run is refused where no commit states the files that it would use.

    Scenario: a suite is run under the recorder in no repository, and then in
    one whose tracked data file was edited since the commit.

    Expected behavior:
    - each run exits with `4`, runs no test and writes nothing;
    - the second names the file that differs.
    """
    pytester.makepyfile(test_a=PASSES)
    outside = record(pytester)
    commit(pytester.path, {"data.txt": "x"})
    (pytester.path / "data.txt").write_text("y", encoding="utf-8")
    edited = record(pytester)

    assert (outside.ret, edited.ret) == (4, 4)
    edited.stderr.fnmatch_lines(["*`data.txt`*Commit or stash*"])
    assert not (pytester.path / "out").exists()


def test_the_option_as_two_words_is_refused(pytester: pytest.Pytester, commit: Commit) -> None:
    """The option and its file are one word, since pytest may take a word alone for a path.

    Scenario: a suite whose configuration chooses one of its two tests is
    recorded into a file that stands outside the repository, once with the
    option as one word and once as two.

    Expected behavior:
    - the first run reads the configuration, and runs the one test;
    - the second exits with `4`, and says to write one word.
    """
    ini = "[pytest]\naddopts = -k one\n"
    suite = pytester.mkdir("suite")
    commit(suite, {"pytest.ini": ini, "test_a.py": PASSES + "def test_two():\n    pass\n"})
    target = pytester.mkdir("outside") / "recording.jsonl"
    target.touch()

    with pytest.MonkeyPatch.context() as patch:
        patch.chdir(suite)
        joined = pytester.runpytest_inprocess("-p", "ordy.recorder", f"--ordy-recording={target}")
        parted = pytester.runpytest_inprocess(
            "-p", "ordy.recorder", "--ordy-recording", str(target)
        )

    assert_ran(joined, passed=1, deselected=1)
    assert parted.ret == 4
    parted.stderr.fnmatch_lines(["*Write `--ordy-recording=*"])


def test_a_run_over_several_processes_is_refused(pytester: pytest.Pytester, commit: Commit) -> None:
    """A run whose tests other processes would run is refused.

    Scenario: the suite is run under `pytest-xdist`, which pytest loads by
    its entry point, with two processes and then with none.

    Expected behavior:
    - the first exits with `4`, and says to add `-n 0`;
    - the second is recorded.
    """
    commit(pytester.path, {"test_a.py": PASSES})

    spread = record(pytester, "-n", "2")
    alone = record(pytester, "-n", "0")

    assert spread.ret == 4
    spread.stderr.fnmatch_lines(["*Add `-n 0`*"])
    assert_ran(alone, passed=1)
    assert read(pytester.path)[1] == ["test_a.py"]


@pytest.mark.parametrize(
    ("files", "words"),
    [
        ({"test_b.py": "import missing\n"}, ()),
        ({"test_b.py": "import pytest\ndef test_b():\n    pytest.exit('enough')\n"}, ()),
        ({"test_b.py": "def test_b():\n    assert False\n"}, ("-x",)),
    ],
    ids=["a file that fails as it is collected", "an interrupt", "a stop at the first failure"],
)
def test_a_run_that_is_cut_short_is_not_recorded(
    pytester: pytest.Pytester, commit: Commit, files: dict[str, str], words: tuple[str, ...]
) -> None:
    """A run that does not come to its end writes nothing.

    Scenario: beside a module whose test passes, a file fails as it is
    collected; a test interrupts the run; and a test fails under `-x`. The
    folder holds a recording of an earlier run.

    Expected behavior:
    - the earlier recording is left as it was.
    """
    commit(pytester.path, {"test_a.py": PASSES, ".gitignore": "out\n", **files})
    earlier = pytester.path / "out" / "recording.jsonl"
    earlier.parent.mkdir()
    earlier.write_text("earlier", encoding="utf-8")

    run = record(pytester, *words)

    run.stdout.fnmatch_lines(["Nothing is recorded*"])
    assert earlier.read_text(encoding="utf-8") == "earlier"


def test_a_run_that_goes_on_past_a_file_that_fails_as_it_is_collected_is_recorded(
    pytester: pytest.Pytester, commit: Commit
) -> None:
    """A run that goes on past a file that fails as it is collected records the other modules.

    Scenario: beside a module whose test passes, a file fails as it is
    collected, under `--continue-on-collection-errors`.

    Expected behavior:
    - the recording is whole, and names the module whose test passed;
    - the run says that the file that failed is left out.
    """
    commit(pytester.path, {"test_a.py": PASSES, "test_b.py": "import missing\n"})

    run = record(pytester, "--continue-on-collection-errors")
    head, tests, _ = read(pytester.path)

    assert (head["whole"], tests) == (True, ["test_a.py"])
    run.stdout.fnmatch_lines(["Left out*: test_b.py."])


def test_a_module_that_did_not_run_whole_is_left_out(
    pytester: pytest.Pytester, commit: Commit
) -> None:
    """A test module is named only where each of its tests ran, one passed and none failed.

    Scenario: one module's test passes; one's fails as it is expected to; one
    skips a test and passes another; one fails a test and passes another; one
    skips each of its tests; and one is run in part, by `-k`. Each opens a
    data file of its own as it is loaded.

    Expected behavior:
    - the first three are named, and their files have a line;
    - the last three are not, and their files have none;
    - the recording is whole, though the run was given part of the suite.
    """
    opens = "import pytest\nopen(__file__.replace('.py', '.json')).close()\n"
    skip = "@pytest.mark.skip\ndef test_skip():\n    pass\n"
    bodies = {
        "passes": PASSES,
        "xfails": "@pytest.mark.xfail\ndef test_one():\n    assert False\n",
        "skips": skip + PASSES,
        "fails": PASSES + "def test_two():\n    assert False\n",
        "skipped": skip,
        "part": PASSES + "def test_unchosen():\n    pass\n",
    }
    files = {f"test_{name}.py": opens + body for name, body in bodies.items()}
    commit(pytester.path, files | {path.replace(".py", ".json"): "" for path in files})

    run = record(pytester, "-k", "not unchosen")
    head, tests, uses = read(pytester.path)

    assert tests == ["test_passes.py", "test_skips.py", "test_xfails.py"]
    assert sorted(uses) == ["test_passes.json", "test_skips.json", "test_xfails.json"]
    assert head["whole"] is True
    run.stdout.fnmatch_lines(["Left out*: test_fails.py, test_part.py, test_skipped.py."])


def test_what_a_file_keeps_is_credited_to_the_file(
    pytester: pytest.Pytester, commit: Commit
) -> None:
    """A use is credited to each file of the repository whose code was running.

    Scenario: two modules call a function that reads a file once and keeps
    it; and a conftest's fixture of the scope
    `session` reads another file for the first module.

    Expected behavior:
    - the first file is opened by the module that asked first, and by the
      file that keeps it;
    - the second by the module that asked first, and by the conftest;
    - nobody loaded the conftest, which is an edge of the graph.
    """
    conftest = (
        "import pytest\n@pytest.fixture(scope='session', autouse=True)\n"
        "def kept():\n    open('kept.txt').close()\n"
    )
    commit(
        pytester.path,
        {
            "conftest.py": conftest,
            "kept.txt": "",
            "shop.py": CACHED,
            "table.txt": "",
            "test_a.py": "import shop\ndef test_one():\n    shop.table()\n",
            "test_b.py": "import shop\ndef test_one():\n    shop.table()\n",
        },
    )

    assert_ran(record(pytester), passed=2)
    _, _, uses = read(pytester.path)

    assert uses["table.txt"] == {"opened": ["shop.py", "test_a.py"]}
    assert uses["kept.txt"] == {"opened": ["conftest.py", "test_a.py"]}
    assert "conftest.py" not in uses


def test_what_no_test_did_is_credited_to_the_run(pytester: pytest.Pytester, commit: Commit) -> None:
    """A use that no test made is credited to the run, save what loading a file used.

    Scenario: a conftest opens a file as it is loaded, and another in a hook
    that pytest calls as it starts; and a doctest of a module opens a third.

    Expected behavior:
    - the first file is opened by the conftest alone;
    - the second by the conftest and the run;
    - the third by the run alone, whose test no module of tests holds.
    """
    conftest = (
        "open('load.txt').close()\ndef pytest_sessionstart():\n    open('hook.txt').close()\n"
    )
    commit(
        pytester.path,
        {
            "conftest.py": conftest,
            "shop.py": '"""\n>>> open("doc.txt").close()\n"""\n',
            "test_a.py": PASSES,
            **dict.fromkeys(("load.txt", "hook.txt", "doc.txt"), ""),
        },
    )

    assert_ran(record(pytester, "--doctest-modules"), passed=2)
    _, _, uses = read(pytester.path)

    assert uses["load.txt"] == {"opened": ["conftest.py"]}
    assert uses["hook.txt"] == {"opened": ["conftest.py", "run"]}
    assert uses["doc.txt"] == {"opened": ["run"]}


def test_a_fixture_that_a_plugin_keeps_is_credited_to_the_run(
    pytester: pytest.Pytester, commit: Commit, monkeypatch: pytest.MonkeyPatch
) -> None:
    """What a plugin's fixture of the scope `session` uses is credited to the run.

    Scenario: a plugin from outside the repository holds a fixture of the
    scope `session`, which opens one file, and one of the scope `function`,
    which opens another. One module asks for both.

    Expected behavior:
    - the first file is opened by the module and the run;
    - the second by the module alone.
    """
    plugin = (
        "import pytest\n"
        "@pytest.fixture(scope='session')\ndef wide():\n    open('wide.txt').close()\n"
        "@pytest.fixture\ndef narrow():\n    open('narrow.txt').close()\n"
    )
    outside = pytester.mkdir("outside")
    (outside / "outer.py").write_text(plugin, encoding="utf-8")
    inside = pytester.mkdir("inside")
    commit(
        inside,
        {
            "test_a.py": "def test_one(wide, narrow):\n    pass\n",
            "wide.txt": "",
            "narrow.txt": "",
        },
    )
    pytester.syspathinsert(outside)
    monkeypatch.chdir(inside)

    assert_ran(record(pytester, "-p", "outer"), passed=1)
    _, _, uses = read(inside)

    assert uses["wide.txt"] == {"opened": ["run", "test_a.py"]}
    assert uses["narrow.txt"] == {"opened": ["test_a.py"]}


WORK = """\
from pathlib import Path


def read():
    return (Path(__file__).parent / "data.txt").read_text().strip()
"""
"""A module whose function reads a data file beside it."""

POOL = """\
import multiprocessing
from concurrent.futures import ProcessPoolExecutor

from shop import work


def test_in_a_child():
    context = multiprocessing.get_context("forkserver")
    with ProcessPoolExecutor(1, mp_context=context) as pool:
        assert pool.submit(work.read).result() == "1"
"""
"""A test module that reads the data file in a process that the forkserver forks."""


def test_each_module_that_starts_a_process_through_the_forkserver_opened_every_file(
    pytester: pytest.Pytester, commit: Commit
) -> None:
    """Each test module that starts a process through the forkserver is credited with every file.

    Scenario: two test modules each start a pool through the forkserver,
    whose process reads a data file; the first starts the forkserver too,
    and the second finds it running. A third module reads the file itself,
    while the forkserver lives on. The suite runs in a process of its own.

    Expected behavior:
    - the three modules opened the data file;
    - the two that started a process listed the whole tree, and so did the
      third, which ran while a process that the first started lived.
    """
    here = "def test_here():\n    assert open('shop/data.txt').read().strip() == '1'\n"
    commit(
        pytester.path,
        {
            "shop/__init__.py": "",
            "shop/work.py": WORK,
            "shop/data.txt": "1\n",
            "test_a.py": POOL,
            "test_b.py": POOL,
            "test_c.py": here,
        },
    )

    assert_ran(pytester.runpytest_subprocess(*OPTIONS), passed=3)
    _, _, uses = read(pytester.path)

    assert uses["shop/data.txt"] == {"opened": ["test_a.py", "test_b.py", "test_c.py"]}
    assert uses["**"] == {"listed": ["test_a.py", "test_b.py", "test_c.py"]}


EARLY = """\
import pytest

SETTING = open("shop/early.txt").read().strip()


@pytest.fixture
def setting():
    return SETTING
"""
"""A plugin of the repository that reads a data file as it is loaded."""

SUITE: Final = {
    "support/__init__.py": "",
    "support/early.py": EARLY,
    "shop/early.txt": "1\n",
    "test_a.py": "def test_setting(setting):\n    assert setting == '1'\n",
    "test_c.py": "def test_here():\n    assert open('shop/early.txt').read().strip() == '1'\n",
}
"""A suite whose first module asks for the plugin's fixture, and whose second reads its file."""

ENTRY: Final = {
    "early_plugin-1.0.dist-info/METADATA": "Metadata-Version: 2.1\nName: early\nVersion: 1.0\n",
    "early_plugin-1.0.dist-info/entry_points.txt": "[pytest11]\nearly = support.early\n",
}
"""The files of a distribution of the repository's own whose entry point names the plugin."""


@pytest.mark.parametrize(
    ("files", "plugins"),
    [
        ({"pytest.ini": "[pytest]\naddopts = -p support.early\n"}, None),
        ({"pytest.ini": "[pytest]\naddopts = -p ordy.recorder -p support.early\n"}, None),
        ({}, "support.early"),
        (ENTRY, None),
    ],
    ids=["-p", "-p after the recorder's", "PYTEST_PLUGINS", "an entry point"],
)
def test_a_plugin_of_the_repository_loaded_before_the_recorder_makes_the_run_a_starter(
    pytester: pytest.Pytester,
    commit: Commit,
    monkeypatch: pytest.MonkeyPatch,
    files: dict[str, str],
    plugins: str | None,
) -> None:
    """A module of the repository that pytest loads before the recorder starts makes a starter.

    Scenario: a plugin of the repository reads a data file as it is loaded,
    and pytest loads it before the recorder starts, as it does each plugin
    that `-p` names, before or after the recorder's own, that `PYTEST_PLUGINS`
    names, or that an entry point names. The suite runs in a process of its own.

    Expected behavior:
    - the run and the module that reads the file itself opened the data file,
      and the run listed the whole tree, so that every change owes every test;
    - the run names the plugin's modules at its end.
    """
    commit(pytester.path, SUITE | files)
    monkeypatch.delenv("PYTEST_DISABLE_PLUGIN_AUTOLOAD", raising=False)
    if plugins is not None:
        monkeypatch.setenv("PYTEST_PLUGINS", plugins)

    run = pytester.runpytest_subprocess(*OPTIONS)
    _, _, uses = read(pytester.path)

    assert_ran(run, passed=2)
    assert uses["shop/early.txt"] == {"opened": ["run", "test_c.py"]}
    assert uses["**"] == {"listed": ["run"]}
    run.stdout.fnmatch_lines(
        ["*so every change owes every test: support/__init__.py, support/early.py.*"]
    )


def test_a_plugin_that_git_does_not_track_loaded_before_the_recorder_makes_the_run_a_starter(
    pytester: pytest.Pytester, commit: Commit
) -> None:
    """A module of the repository that git does not track and pytest loads first makes a starter.

    Scenario: the plugin that reads a data file as it is loaded is written in
    the repository and not committed, and `-p` in `addopts` loads it before
    the recorder starts. The suite runs in a process of its own.

    Expected behavior:
    - the run and the module that reads the file itself opened the data file,
      and the run listed the whole tree, so that every change owes every test;
    - the run names the plugin's modules at its end.
    """
    plugin = {path: text for path, text in SUITE.items() if path.startswith("support/")}
    rest = {path: text for path, text in SUITE.items() if path not in plugin}
    commit(pytester.path, rest | {"pytest.ini": "[pytest]\naddopts = -p support.early\n"})
    for path, text in plugin.items():
        (pytester.path / path).parent.mkdir(exist_ok=True)
        (pytester.path / path).write_text(text, encoding="utf-8")

    run = pytester.runpytest_subprocess(*OPTIONS)
    _, _, uses = read(pytester.path)

    assert_ran(run, passed=2)
    assert uses["shop/early.txt"] == {"opened": ["run", "test_c.py"]}
    assert uses["**"] == {"listed": ["run"]}
    run.stdout.fnmatch_lines(
        ["*so every change owes every test: support/__init__.py, support/early.py.*"]
    )


@pytest.mark.parametrize(
    "files",
    [
        {"conftest.py": "pytest_plugins = ['support.early']\n"},
        ENTRY
        | {
            "pytest.ini": "[pytest]\naddopts = -p no:early\n",
            "conftest.py": "pytest_plugins = ['support.early']\n",
        },
    ],
    ids=["pytest_plugins", "an entry point blocked"],
)
def test_a_plugin_that_a_conftest_names_is_heard(
    pytester: pytest.Pytester,
    commit: Commit,
    monkeypatch: pytest.MonkeyPatch,
    files: dict[str, str],
) -> None:
    """A plugin of the repository that a conftest names is loaded after the recorder starts.

    Scenario: the plugin that reads a data file as it is loaded is named in
    the conftest's `pytest_plugins`; where an entry point names it too, `-p
    no:` blocks the entry point. The suite runs in a process of its own.

    Expected behavior:
    - the plugin's module and the module that reads the file itself opened
      the data file, and the run loaded the plugin, which every test reaches;
    - no line lists the whole tree, and the run names no module loaded before.
    """
    commit(pytester.path, SUITE | files)
    monkeypatch.delenv("PYTEST_DISABLE_PLUGIN_AUTOLOAD", raising=False)

    run = pytester.runpytest_subprocess(*OPTIONS)
    _, _, uses = read(pytester.path)

    assert_ran(run, passed=2)
    assert uses["shop/early.txt"] == {"opened": ["support/early.py", "test_c.py"]}
    assert uses["support/early.py"] == {"loaded": ["run"]}
    assert "**" not in uses
    run.stdout.no_fnmatch_line("*every change owes every test*")


Python = Callable[[str], Path]
"""The fixture that gives the Python of a version, where the wheel is installed."""

CLI = """\
from pathlib import Path

print(Path(__file__).with_name("data.txt").read_text().strip())
"""
"""A module of the repository that reads a data file beside it, run as a program."""

POLY = """\
#!/bin/sh
''''test "$(cat shop/data.txt)" = 1 && exec "$PY" "$0" "$@" # '''
open("shop/data.txt").read()
"""
"""A script that a shell runs first, which reads a file, and then runs it again by Python."""

SHIM = """\
#!/bin/sh
cat shop/data.txt
PATH="$(dirname "$PY"):$PATH"
export PATH
exec python3 "$@"
"""
"""A `python3` that a shell runs first, as a manager of Pythons installs one: it reads a file, puts
the Python's own folder first on the path, and runs the Python in its place."""

ENTER = """\
import os
import sys

if not os.environ.get("ENTERED"):
    open("shop/data.txt").close()
    os.environ["ENTERED"] = "1"
    os.execv(os.environ["PY"], [os.environ["PY"], *sys.argv])
"""
"""A script that reads a file, then runs itself in its own place by the environment's Python."""

CHILDREN: Final = {
    "shop/__init__.py": "",
    "shop/cli.py": CLI,
    "shop/data.txt": "1\n",
    "shop/poly": POLY,
    "shop/tool": "#!/usr/bin/env python3\nopen('shop/data.txt').close()\n",
    "shop/enter.py": ENTER,
    "shims/python3": SHIM,
}
"""A repository whose module a test runs in a child interpreter, and the scripts that it runs."""


STARTER = """\
import subprocess


def use():
    subprocess.run(["sh", "-c", ":"], check=True)
"""
"""A module of the repository that starts a program other than Python."""

ASTRAY = """\
import os
import tempfile


def use():
    back = os.getcwd()
    gone = tempfile.mkdtemp()
    os.chdir(gone)
    os.rmdir(gone)
    os.path.exists("a.txt")
    os.chdir(back)
"""
"""A module of the repository that asks for a relative path while the current folder is gone."""


@pytest.mark.parametrize("module", [STARTER, ASTRAY], ids=["a program", "a relative path"])
def test_a_run_names_each_file_that_counts_as_having_used_every_file(
    pytester: pytest.Pytester, commit: Commit, module: str
) -> None:
    """A run says at its end which files count as having used every file, and for what.

    Scenario: a test calls a module of the repository, which starts a program
    that is not heard, or asks for a relative path while the current folder is
    gone, and starts none.

    Expected behavior:
    - the test and the module listed the whole tree;
    - the run names the module, and each of the two things that count so.
    """
    test = "from shop import far\n\n\ndef test_a():\n    far.use()\n"
    commit(pytester.path, {"shop/__init__.py": "", "shop/far.py": module, "test_a.py": test})

    run = record(pytester)
    _, _, uses = read(pytester.path)

    assert_ran(run, passed=1)
    assert uses["**"] == {"listed": ["shop/far.py", "test_a.py"]}
    run.stdout.fnmatch_lines(
        [
            (
                "These count as having used every file, since each started a program or a process "
                "that is not heard, or used a relative path while the current folder was gone, so "
                "every change owes each test that reaches one of them: shop/far.py."
            )
        ]
    )


def starting(python: Path, body: str) -> str:
    """Returns a test module whose one test runs `body`, with `PYTHON` naming `python`."""
    lines = "".join(f"    {line}\n" for line in body.splitlines())
    return f"import os\nimport subprocess\n\nPYTHON = {str(python)!r}\n\n\ndef test_a():\n{lines}"


@pytest.mark.parametrize("version", ["3.11", "3.15"])
def test_what_a_python_child_uses_is_credited_to_the_test_that_started_it(
    pytester: pytest.Pytester, commit: Commit, python: Python, version: str
) -> None:
    """What a child interpreter uses is credited to the test that started it, and to its files.

    Scenario: a test runs a module of the repository as a program, by a
    Python of each version where the start-up files are installed: 3.11
    hears by the import line, and 3.15 by the `.start` file. The module
    reads a data file beside it.

    Expected behavior:
    - the test loaded the module and its package, by the child;
    - the test, and the module whose code read it, opened the data file;
    - no line lists the whole tree.
    """
    body = "subprocess.run([PYTHON, '-m', 'shop.cli'], check=True)"
    commit(pytester.path, CHILDREN | {"test_a.py": starting(python(version), body)})

    assert_ran(record(pytester), passed=1)
    _, _, uses = read(pytester.path)

    assert uses["shop/cli.py"] == {"loaded": ["test_a.py"]}
    assert uses["shop/__init__.py"] == {"loaded": ["test_a.py"]}
    assert uses["shop/data.txt"] == {"opened": ["shop/cli.py", "test_a.py"]}
    assert "**" not in uses


@pytest.mark.parametrize(
    "body",
    [
        "subprocess.run([PYTHON, '-S', '-m', 'shop.cli'], check=True)",
        "subprocess.run([PYTHON, '-m', 'shop.cli'], check=True, env={})",
        "subprocess.run(['cat', 'shop/data.txt'], check=True)",
        "subprocess.run(['sh', '-c', f'exec {PYTHON} -m shop.cli'], check=True)",
        (
            "pid = os.fork()\nif pid == 0:\n    open('shop/data.txt').close()\n    os._exit(0)\n"
            "os.waitpid(pid, 0)"
        ),
        (
            "os.chmod('shop/poly', 0o755)\n"
            "subprocess.run(['shop/poly'], check=True, env={**os.environ, 'PY': PYTHON})"
        ),
        (
            "os.chmod('shop/tool', 0o755)\nos.chmod('shims/python3', 0o755)\n"
            "path = os.path.abspath('shims') + os.pathsep + os.environ['PATH']\n"
            "environment = {**os.environ, 'PY': PYTHON, 'PATH': path}\n"
            "subprocess.run(['shop/tool'], check=True, env=environment)"
        ),
        (
            "words = [os.path.realpath(PYTHON), 'shop/enter.py']\n"
            "subprocess.run(words, check=True, env={**os.environ, 'PY': PYTHON})"
        ),
    ],
    ids=[
        "-S",
        "a cleared environment",
        "a program",
        "a shell that runs Python",
        "a fork",
        "a script whose first line names a shell",
        "a script whose first line finds a shell's script",
        "a Python that does not hear, and then one that does",
    ],
)
def test_a_child_that_is_not_heard_leaves_its_starter_wide(
    pytester: pytest.Pytester, commit: Commit, python: Python, body: str
) -> None:
    """A child whose uses are not heard leaves the test that started it one that used every file.

    Scenario: a test starts a process that does not hear itself, though the
    start-up files are installed: Python with `-S`, which reads no
    site-packages; Python with an environment that names no recording; a
    program other than Python; a shell, which runs Python in its own place
    after what it did itself; a fork; a script that a shell runs first,
    as its first line says, and that then runs itself by Python, with the
    same words; a script whose first line finds, by `env`, a shell's script
    that runs Python so; and a Python outside the environment, whose script
    runs itself so by the environment's.

    Expected behavior:
    - the test listed the whole tree.
    """
    commit(pytester.path, CHILDREN | {"test_a.py": starting(python("3.15"), body)})

    with warnings.catch_warnings():
        # A fork of a process that runs several threads is warned of.
        warnings.simplefilter("ignore", DeprecationWarning)
        assert_ran(record(pytester), passed=1)
    _, _, uses = read(pytester.path)

    assert uses["**"] == {"listed": ["test_a.py"]}


SERVE = """\
import sys
from pathlib import Path

for line in sys.stdin:
    print(Path(line.strip()).read_text().strip(), flush=True)
"""
"""A program that reads each file that it is sent the path of, and answers what it holds."""

KEPT = """\
import subprocess

import pytest

PYTHON = {python!r}


@pytest.fixture(scope="session")
def server():
    with subprocess.Popen(
        [PYTHON, "-m", "shop.serve"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True
    ) as process:
        yield process
"""
"""A conftest whose fixture keeps the program running for the whole run, as a kept pool does."""

ASKS = """\
def test_{name}(server):
    server.stdin.write("shop/{name}.txt\\n")
    server.stdin.flush()
    assert server.stdout.readline().strip() == "1"
"""
"""A test module that asks the kept program for a data file of its own."""


def test_a_process_that_a_fixture_keeps_across_tests_widens_each_later_test(
    pytester: pytest.Pytester, commit: Commit, python: Python
) -> None:
    """Each test that runs while a process that an earlier test started lives is a starter.

    Scenario: a fixture of the session starts a program in a heard child, as
    the first test asks for it, and keeps it until the run ends; the first
    two tests each send it a data file's path, which it reads, and the
    third asks for nothing.

    Expected behavior:
    - what the program read is credited to the first test, which started it,
      to the conftest whose fixture did, and to the program's module; and to
      the two later tests, as ones that opened every file;
    - for those two listed the whole tree, as ones that ran while it lived;
      the first did not, since its child was heard whole.
    """
    commit(
        pytester.path,
        {
            "shop/__init__.py": "",
            "shop/serve.py": SERVE,
            "shop/a.txt": "1\n",
            "shop/b.txt": "1\n",
            "conftest.py": KEPT.format(python=str(python("3.15"))),
            "test_a.py": ASKS.format(name="a"),
            "test_b.py": ASKS.format(name="b"),
            "test_c.py": "def test_c():\n    pass\n",
        },
    )

    assert_ran(record(pytester), passed=3)
    _, _, uses = read(pytester.path)

    by = ["conftest.py", "shop/serve.py", "test_a.py", "test_b.py", "test_c.py"]
    assert (uses["shop/a.txt"], uses["shop/b.txt"]) == ({"opened": by}, {"opened": by})
    assert uses["**"] == {"listed": ["test_b.py", "test_c.py"]}


ENDED = """\
import subprocess
import time

from shop import kept


def test_a():
    process = subprocess.Popen(["sh", "-c", "exit 3"], stdout=subprocess.PIPE)
    # It has ended once its output closes, and is left for the next test to reap.
    with process.stdout:
        process.stdout.read()
    time.sleep(0.1)
    kept.PROCESSES.append(process)
"""
"""A test module that starts a program, waits for its end and leaves its status unread."""


def test_the_recorder_reaps_no_process_and_one_that_ended_unreaped_widens(
    pytester: pytest.Pytester, commit: Commit
) -> None:
    """The recorder asks whether a process lives without reaping it: its status stays its starter's.

    Scenario: the first test starts a program, waits until it has ended with
    status 3, and leaves it unreaped; the second reaps it.

    Expected behavior:
    - the second test reads status 3, so both pass;
    - the second test, which ran while the ended process stood unreaped,
      listed the whole tree, as the first, which started a program, did.
    """
    reaps = "from shop import kept\n\n\ndef test_b():\n    assert kept.PROCESSES[0].wait() == 3\n"
    commit(
        pytester.path,
        {
            "shop/__init__.py": "",
            "shop/kept.py": "PROCESSES = []\n",
            "test_a.py": ENDED,
            "test_b.py": reaps,
        },
    )

    assert_ran(record(pytester), passed=2)
    _, _, uses = read(pytester.path)

    assert uses["**"] == {"listed": ["test_a.py", "test_b.py"]}


AGAIN = """\
import os
import sys
from pathlib import Path

Path(__file__).with_name("data.txt").read_text()
if not os.environ.get("AGAIN"):
    os.environ["AGAIN"] = "1"
    os.execv(sys.executable, sys.orig_argv)
"""
"""A module of the repository that reads a data file, then runs again in its own place, once."""


@pytest.mark.parametrize("version", ["3.11", "3.15"])
def test_a_child_that_another_program_replaces_leaves_its_starter_wide(
    pytester: pytest.Pytester, commit: Commit, python: Python, version: str
) -> None:
    """A heard child that runs another program in its own place leaves its starter wide.

    Scenario: a test runs a module of the repository by a Python of each
    version where the start-up files are installed. The module reads a data
    file, then runs the same words again in its own place by `os.execv`; the
    second time it reads the file and ends.

    Expected behavior:
    - the test listed the whole tree: what the first program used is lost
      with it, and the second does not write what it used over the first's
      file.
    """
    files = {"shop/__init__.py": "", "shop/again.py": AGAIN, "shop/data.txt": "1\n"}
    body = "subprocess.run([PYTHON, '-m', 'shop.again'], check=True)"
    commit(pytester.path, files | {"test_a.py": starting(python(version), body)})

    assert_ran(record(pytester), passed=1)
    _, _, uses = read(pytester.path)

    assert uses["**"] == {"listed": ["test_a.py"]}


def test_a_script_whose_first_line_names_the_python_is_heard(
    pytester: pytest.Pytester, commit: Commit, python: Python
) -> None:
    """A script that the system runs by the Python that its first line names is a child heard.

    Scenario: a test runs a script of the repository by its own name; its
    first line names a Python 3.15 where the start-up files are installed,
    and it reads a data file.

    Expected behavior:
    - the test, and the script whose code read it, opened the data file;
    - no line lists the whole tree.
    """
    script = f"#!{python('3.15')}\nopen('shop/data.txt').read()\n"
    body = "os.chmod('shop/run', 0o755)\nsubprocess.run(['shop/run'], check=True)"
    files = {"shop/data.txt": "1\n", "shop/run": script}
    commit(pytester.path, files | {"test_a.py": starting(python("3.15"), body)})

    assert_ran(record(pytester), passed=1)
    _, _, uses = read(pytester.path)

    assert uses["shop/data.txt"] == {"opened": ["shop/run", "test_a.py"]}
    assert "**" not in uses


REPLACING: Final = """\
import builtins
import inspect
import json
import os
import pathlib
import subprocess
import sys
import threading
import time
from pathlib import Path
from threading import get_ident


def test_a(monkeypatch):
    os.chmod("shop/tool", 0o755)
    calls, thread = [], get_ident()

    def counts(name, function):
        def counted(*args, **kwargs):
            if get_ident() == thread:
                calls.append(name)
            return function(*args, **kwargs)

        return counted

    with monkeypatch.context() as patch:
        for holder in (os, os.path, json, threading, time, pathlib.PurePath, pathlib.Path):
            for name, value in list(vars(holder).items()):
                if inspect.isbuiltin(value) or inspect.isfunction(value):
                    if not name.startswith("_"):
                        patch.setattr(holder, name, counts(f"{holder.__name__}.{name}", value))
        patch.setattr(builtins, "open", counts("open", open))
        patch.setattr(sys, "_getframe", counts("sys._getframe", lambda *_: None))
        patch.setattr(os, "environ", {})
        text = Path("shop/conf.txt").read_text()
        subprocess.run(["shop/tool"], check=True)
    assert text == "2\\n"
    Path("calls.json").write_text(json.dumps(calls))
"""
"""A test that counts each call of each function of Python's that it can put another in place of,
while it reads a file and runs a script of `env`."""


def test_the_recorder_calls_nothing_that_a_test_replaced(
    pytester: pytest.Pytester, commit: Commit, python: Python, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A test that replaces Python's functions sees the calls that it sees unrecorded.

    Scenario: a test puts a function that counts its calls in the place of
    `open` and of each public function of `os`, `os.path`, `json`,
    `threading`, `time` and `pathlib`'s paths; one that gives no frame in the
    place of `sys._getframe`; and an empty mapping in the place of
    `os.environ`. Then it reads a file by a relative path, and runs a script
    whose first line names `env` and `python3`, a Python where the start-up
    files are installed. The suite is run recorded, and then unrecorded.

    Expected behavior:
    - both runs pass, and count the same calls in the same order, the read of
      the file among them;
    - the test opened the file that it read, and, with the script, the one
      that the script read;
    - no line lists the whole tree.
    """
    monkeypatch.setenv("PATH", f"{python('3.15').parent}{os.pathsep}{os.environ['PATH']}")
    commit(pytester.path, CHILDREN | {"shop/conf.txt": "2\n", "test_a.py": REPLACING})
    counted = pytester.path / "calls.json"

    # Recorded first: a tree is refused once the test lets its script be run.
    assert_ran(record(pytester), passed=1)
    recorded = json.loads(counted.read_text(encoding="utf-8"))
    assert_ran(pytester.runpytest_inprocess(), passed=1)
    unrecorded = json.loads(counted.read_text(encoding="utf-8"))
    _, _, uses = read(pytester.path)

    assert recorded == unrecorded
    assert "Path.read_text" in unrecorded
    assert uses["shop/conf.txt"] == {"opened": ["test_a.py"]}
    assert uses["shop/data.txt"] == {"opened": ["shop/tool", "test_a.py"]}
    assert "**" not in uses


def wrapped() -> tuple[object, ...]:
    """Returns each function of Python's that the recorder wraps while it records."""
    return (
        builtins.__import__,
        importlib.import_module,
        os.stat,
        os.lstat,
        os.access,
        os.fork,
        os.posix_spawn,
        vars(subprocess.Popen)["_execute_child"],
    )


KEEPS: Final = "import os\n\n\ndef test_a():\n    os.environ = dict(os.environ)\n"
"""A test module that leaves a mapping of its own in the place of `os.environ`."""

Ending = tuple[dict[str, str], tuple[str, ...], int]
"""A suite, the words that its run is given, and the status that the run ends with."""


@pytest.mark.parametrize(
    "ending",
    [
        ({"test_a.py": PASSES}, (), 0),
        ({"test_a.py": PASSES}, ("--tyop",), 4),
        ({"test_a.py": PASSES, "conftest.py": "import not_a_module\n"}, (), 4),
        ({"test_a.py": KEEPS}, (), 0),
    ],
    ids=[
        "a run",
        "an option that pytest does not know",
        "a conftest that fails to import",
        "a test that leaves another mapping in the place of `os.environ`",
    ],
)
def test_a_run_leaves_no_folder_variable_or_wrapper_however_it_ends(
    pytester: pytest.Pytester,
    commit: Commit,
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    ending: Ending,
) -> None:
    """A recorded run leaves nothing of its own in the process or the temporary folder.

    Scenario: a suite is recorded in this process, with the temporary folder
    moved to one of the test's own: a run that passes; a run given an option
    that pytest does not know; a run whose conftest fails to import, so that
    its configuration never ends; and a run whose test puts another mapping in
    the place of `os.environ` for good.

    Expected behavior:
    - each ends with its status: 0, 4, 4 and 0;
    - the temporary folder holds nothing;
    - the variable of the children, and each function that the recorder
      wraps, are as they were.
    """
    files, words, status = ending
    commit(pytester.path, files)
    monkeypatch.setattr(tempfile, "tempdir", str(tmp_path))
    environ = os.environ
    monkeypatch.setattr(os, "environ", environ)
    variable, functions = environ.get(_child.VARIABLE), wrapped()

    run = record(pytester, *words)

    assert (run.ret, list(tmp_path.iterdir())) == (status, [])
    assert (environ.get(_child.VARIABLE), wrapped()) == (variable, functions)


INNER = """\
from pathlib import Path


def test_i():
    assert Path("inner/data.txt").read_text() == "1\\n"
"""
"""A test module of a suite that a test of another records."""

RECORDS = (
    "'-p', 'ordy.recorder', '--ordy-recording=out/inner.jsonl', '-p', 'no:cacheprovider', "
    "'inner/test_i.py'"
)
"""The words of the run that a test records inside the run that is recorded."""

OUTER: Final = {
    "**": {"listed": ["test_a.py"]},
    "inner/data.txt": {"opened": ["inner/test_i.py", "test_a.py"]},
    "inner/test_i.py": {"loaded": ["test_a.py"], "opened": ["test_a.py"]},
    "test_a.py": {"opened": ["test_a.py"]},
}
"""The recording of the run whose test records another: the inner recorder starts git, unheard."""


@pytest.mark.parametrize("version", ["3.11", "3.15"])
def test_a_run_recorded_inside_a_heard_child_is_recorded(
    pytester: pytest.Pytester, commit: Commit, python: Python, version: str
) -> None:
    """A recorded run of pytest inside a child that hears itself writes its recording.

    Scenario: a recorded test runs a suite of its own under pytest and the
    recorder, by a Python of each version where the start-up files are
    installed: two recorders hear that child, its own and the recorder that
    pytest loads there.

    Expected behavior:
    - the inner recording names its one test, which opened its data file;
    - the outer recording credits the test with what the child used, beside
      the inner test's file, and with the whole tree, since the inner
      recorder asks git, a program that is not heard.
    """
    body = f"subprocess.run([PYTHON, '-m', 'pytest', {RECORDS}], check=True)"
    files = {"inner/test_i.py": INNER, "inner/data.txt": "1\n"}
    commit(pytester.path, files | {"test_a.py": starting(python(version), body)})

    assert_ran(record(pytester, "test_a.py"), passed=1)
    _, tests, uses = read(pytester.path, "inner.jsonl")
    _, _, outer = read(pytester.path)

    assert (tests, uses) == (
        ["inner/test_i.py"],
        {"inner/data.txt": {"opened": ["inner/test_i.py"]}},
    )
    assert outer == OUTER


def test_a_run_recorded_in_the_process_of_a_recorded_test_is_recorded(
    pytester: pytest.Pytester, commit: Commit
) -> None:
    """A recorded run of pytest in the process of a recorded test writes its recording.

    Scenario: a recorded test runs a suite of its own under pytest and the
    recorder, in its own process: two recorders hear one process.

    Expected behavior:
    - the inner recording names its one test, which opened its data file,
      with the outer test's module, on the stack, and the run: that module
      was loaded before the inner recorder started, so the run listed the
      whole tree;
    - the outer recording is as where a child runs the inner suite: the
      test, with what the inner suite used, and the whole tree.
    """
    body = f"import pytest\n\n\ndef test_a():\n    assert pytest.main([{RECORDS}]) == 0\n"
    files = {"inner/test_i.py": INNER, "inner/data.txt": "1\n", "test_a.py": body}
    commit(pytester.path, files)

    assert_ran(record(pytester, "test_a.py"), passed=1)
    _, tests, uses = read(pytester.path, "inner.jsonl")
    _, _, outer = read(pytester.path)

    assert (tests, uses) == (
        ["inner/test_i.py"],
        {
            "**": {"listed": ["run"]},
            "inner/data.txt": {"opened": ["test_a.py", "run", "inner/test_i.py"]},
            "inner/test_i.py": {"loaded": ["test_a.py"], "opened": ["run"]},
            "test_a.py": {"loaded": ["run"], "opened": ["run"]},
        },
    )
    assert outer == OUTER


STRICT = """\
subprocess.run(
    [PYTHON, "-m", "pytest", "-W", "error", "-p", "no:cacheprovider", "inner"],
    check=True,
)
"""
"""A run of a suite of its own, with every warning an error, by the child's Python."""


def test_a_heard_child_that_runs_pytest_with_each_warning_an_error_passes(
    pytester: pytest.Pytester, commit: Commit, python: Python
) -> None:
    """A heard child of 3.11 that runs pytest, with every warning an error, passes.

    Scenario: a recorded test runs a suite of its own under pytest with
    `-W error`, by a Python 3.11 where the start-up files are installed.
    The child imported the package as it began to hear; pytest then marks
    the package of its plugin `ordy` to be rewritten, and warns of one
    imported before it, unless the package asks it not to.

    Expected behavior:
    - the child's run passes, and so does the test that started it.
    """
    files = {"inner/test_i.py": INNER, "inner/data.txt": "1\n"}
    commit(pytester.path, files | {"test_a.py": starting(python("3.11"), STRICT)})

    assert_ran(record(pytester, "test_a.py"), passed=1)


STATES = """\
from shop import c
lazy import shop.b


def use():
    return shop.b.VALUE + c.VALUE
"""
"""A module that imports one module at once and states a lazy import of another, which it uses."""

LAZY: Final = {
    "shop/__init__.py": "",
    "shop/b.py": "VALUE = 1\n",
    "shop/c.py": "VALUE = 2\n",
    "shop/d.py": STATES,
}
"""A repository whose module states a lazy import, of a module that a function of it uses."""

PENDING = """\
import sys

from shop import d


def test_one():
    pending = sorted(name for name in sys.lazy_modules if name.startswith("shop"))
    loaded = sorted(name for name in sys.modules if name.startswith("shop"))
    print("pending", pending, "loaded", loaded)
"""
"""A test module that imports the stating module and prints what of the repository is pending."""


def pytest_on(python: Path, folder: Path, *words: str) -> str:
    """Runs `python` in `folder` with `words`, and returns what it printed.

    The recorder's variable for children is left unset, so that a run of
    pytest is one of its own and not a child that another run hears.
    """
    environment = {name: value for name, value in os.environ.items() if name != _child.VARIABLE}
    # The interpreter is a test's own, and so are the words.
    ran = subprocess.run(  # noqa: S603
        [python, *words],
        capture_output=True,
        check=False,
        cwd=folder,
        env=environment,
        encoding="utf-8",
    )
    assert ran.returncode == 0, (ran.stdout + ran.stderr)[-2000:]
    return ran.stdout


def test_on_3_15_a_lazy_import_s_first_use_is_credited_to_the_test_in_hand_and_the_stating_file(
    pytester: pytest.Pytester, commit: Commit, python: Python
) -> None:
    """On 3.15, a lazy import is loaded at its first use, credited to the test and the stating file.

    Scenario: a recorded run of pytest on Python 3.15, where the module
    `shop/d.py` states `lazy import shop.b`. The first test module loads
    `shop/d.py`, which states the import and loads nothing by it; the
    second calls its function, which first uses `shop.b`, and Python then
    loads it.

    Expected behavior:
    - `shop/b.py` is loaded by the second test module, in hand, and by
      `shop/d.py`, whose code was running, and not by the first, whose
      load of `shop/d.py` ran the statement;
    - `shop/d.py` is loaded by the first test module alone: the second's
      import statement of it is an edge of the graph.
    """
    first = "from shop import d\n\n\ndef test_one():\n    pass\n"
    second = "from shop import d\n\n\ndef test_two():\n    assert d.use() == 3\n"
    commit(pytester.path, LAZY | {"test_t1.py": first, "test_t2.py": second})

    pytest_on(python("3.15"), pytester.path, "-m", "pytest", *OPTIONS, "-p", "no:cacheprovider")
    _, tests, uses = read(pytester.path)

    assert tests == ["test_t1.py", "test_t2.py"]
    assert uses["shop/b.py"] == {"loaded": ["shop/d.py", "test_t2.py"]}
    assert uses["shop/d.py"] == {"loaded": ["test_t1.py"]}


@pytest.mark.parametrize(
    ("mode", "printed"),
    [
        ([], "pending ['shop.b'] loaded ['shop', 'shop.c', 'shop.d']"),
        (["-X", "lazy_imports=all"], "pending ['shop.b', 'shop.c'] loaded ['shop', 'shop.d']"),
    ],
    ids=["as the module states", "every import lazy"],
)
def test_on_3_15_the_recorder_loads_no_module_that_a_lazy_import_left_pending(
    pytester: pytest.Pytester, commit: Commit, python: Python, mode: list[str], printed: str
) -> None:
    """On 3.15, the recorder loads no module that a lazy import left pending, in either mode.

    Scenario: a run of pytest on Python 3.15 whose one test prints which
    modules of the repository are pending, as `sys.lazy_modules` names
    them, and which are loaded. `shop/d.py` states `from shop import c`
    and `lazy import shop.b`, whose `shop` it never uses alone (5 of
    recorder.md). The run is as the module states, and with
    `-X lazy_imports=all`, where every import is lazy, each recorded and
    not. Each run leaves asserts as they are written, `--assert=plain`:
    where every import is lazy, pytest's rewriting of them imports in a
    cycle, recorded or not.

    Expected behavior:
    - the recorded run and the run without the recorder print the same;
    - as the module states, `shop.b` is pending, and the rest loaded;
    - with every import lazy, `shop.c` is pending too.
    """
    commit(pytester.path, LAZY | {"test_one.py": PENDING})
    runs = [*mode, "-m", "pytest", "-s", "--assert=plain", "-p", "no:cacheprovider"]
    found = python("3.15")

    recorded = pytest_on(found, pytester.path, *runs, *OPTIONS)
    plain = pytest_on(found, pytester.path, *runs)

    # Pytest prints what a test prints after the name of its module.
    said = [
        [line[line.index("pending") :] for line in out.splitlines() if "pending [" in line]
        for out in (recorded, plain)
    ]
    assert said == [[printed], [printed]]
