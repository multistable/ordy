# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of `ordy.recorder`: each runs a suite of its own, recorded."""

import json
import warnings
from collections.abc import Callable
from pathlib import Path
from typing import Final

import pytest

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


def read(folder: Path) -> tuple[dict[str, object], list[str], Uses]:
    """Returns the recording's first line, the tests that it names, and its uses by their actors."""
    text = (folder / "out" / "recording.jsonl").read_text(encoding="utf-8")
    head, *rest = (json.loads(line) for line in text.splitlines())
    names = ["run" if "run" in a else next(iter(a.values())) for a in head["actors"]]
    tests = [actor["test"] for actor in head["actors"] if "test" in actor]
    uses = {
        line.pop("path"): {use: [names[place] for place in by] for use, by in line.items()}
        for line in rest
    }
    return head, tests, uses


def test_a_run_writes_a_recording_of_its_commit(pytester: pytest.Pytester, commit: Commit) -> None:
    """A run under the recorder writes a recording of the commit that is checked out.

    Scenario: a suite of one test module that opens a data file is committed,
    and run in a process of its own, as a person runs one.

    Expected behavior:
    - the first line states version `0`, the commit's full id and a whole run;
    - it names the one test module, which opened the data file;
    - the run says how many test modules it recorded.
    """
    body = "def test_one():\n    open('data.txt').close()\n"
    made = commit(pytester.path, {"test_a.py": body, "data.txt": "x"})

    run = pytester.runpytest_subprocess(*OPTIONS)
    head, tests, uses = read(pytester.path)

    assert (head["format_version"], head["commit"], head["whole"]) == (0, made, True)
    assert tests == ["test_a.py"]
    assert uses == {"data.txt": {"opened": ["test_a.py"]}}
    run.assert_outcomes(passed=1)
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
    - the test passes, and the run says nothing of `ordy`.
    """
    pytester.makepyfile(test_a=PASSES)

    run = pytester.runpytest_inprocess("-p", "ordy.recorder")

    run.assert_outcomes(passed=1)
    run.stdout.no_fnmatch_line("*ordy*")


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

    joined.assert_outcomes(passed=1, deselected=1)
    assert parted.ret == 4
    parted.stderr.fnmatch_lines(["*Write `--ordy-recording=*"])


def test_a_run_over_several_processes_is_refused(pytester: pytest.Pytester, commit: Commit) -> None:
    """A run whose tests other processes would run is refused.

    Scenario: a plugin that takes the option `--dist`, as `pytest-xdist`
    does, is loaded, and the suite is run with it set and then with `no`.

    Expected behavior:
    - the first exits with `4`, and says to add `-n 0`;
    - the second is recorded.
    """
    plugin = "def pytest_addoption(parser):\n    parser.addoption('--dist', default='no')\n"
    commit(pytester.path, {"test_a.py": PASSES, "spread.py": plugin})
    pytester.syspathinsert()

    spread = record(pytester, "-p", "spread", "--dist", "load")
    alone = record(pytester, "-p", "spread", "--dist", "no")

    assert spread.ret == 4
    spread.stderr.fnmatch_lines(["*Add `-n 0`*"])
    alone.assert_outcomes(passed=1)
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

    record(pytester).assert_outcomes(passed=2)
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

    record(pytester, "--doctest-modules").assert_outcomes(passed=2)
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

    record(pytester, "-p", "outer").assert_outcomes(passed=1)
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

    pytester.runpytest_subprocess(*OPTIONS).assert_outcomes(passed=3)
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

    run.assert_outcomes(passed=2)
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

    run.assert_outcomes(passed=2)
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

    run.assert_outcomes(passed=2)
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

CHILDREN: Final = {"shop/__init__.py": "", "shop/cli.py": CLI, "shop/data.txt": "1\n"}
"""A repository whose module a test runs in a child interpreter."""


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

    record(pytester).assert_outcomes(passed=1)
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
    ],
    ids=["-S", "a cleared environment", "a program", "a shell that runs Python", "a fork"],
)
def test_a_child_that_is_not_heard_leaves_its_starter_wide(
    pytester: pytest.Pytester, commit: Commit, python: Python, body: str
) -> None:
    """A child whose uses are not heard leaves the test that started it one that used every file.

    Scenario: a test starts a process that does not hear itself, though the
    start-up files are installed: Python with `-S`, which reads no
    site-packages; Python with an environment that names no recording; a
    program other than Python; a shell, which runs Python in its own place
    after what it did itself; and a fork.

    Expected behavior:
    - the test listed the whole tree.
    """
    commit(pytester.path, CHILDREN | {"test_a.py": starting(python("3.15"), body)})

    with warnings.catch_warnings():
        # A fork of a process that runs several threads is warned of.
        warnings.simplefilter("ignore", DeprecationWarning)
        record(pytester).assert_outcomes(passed=1)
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

    record(pytester).assert_outcomes(passed=3)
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

    record(pytester).assert_outcomes(passed=2)
    _, _, uses = read(pytester.path)

    assert uses["**"] == {"listed": ["test_a.py", "test_b.py"]}
