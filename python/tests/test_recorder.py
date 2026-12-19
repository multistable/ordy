# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of `ordy.recorder`: each runs a suite of its own, recorded."""

import json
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
    and the second finds it running. A third module reads the file itself.
    The suite runs in a process of its own.

    Expected behavior:
    - the three modules opened the data file;
    - the two that started a process listed the whole tree.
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
    assert uses["**"] == {"listed": ["test_a.py", "test_b.py"]}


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
