# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of `ordy.selection`: each runs a suite of its own, under a decision of its own."""

import hashlib
import json
import re
from collections.abc import Callable
from pathlib import Path
from typing import Final

import pytest

Commit = Callable[[Path, dict[str, str]], str]
"""The fixture that commits files in a new repository."""

Ran = Callable[..., None]
"""The fixture that asserts how a suite that a test ran ended, and names its error."""

OPTION: Final = "--ordy-decision=out/decision.json"
"""The option that names the decision, in a folder that git does not ignore."""

SUITE: Final = {f"test_{name}.py": f"def test_{name}():\n    pass\n" for name in "abc"}
"""Three test modules, each of whose one test passes and is named after it."""

COMPILED: Final = {".gitignore": "__pycache__/\n"}
"""What has git ignore the files that Python compiles, where a run writes one before it decides."""

PASSED: Final = re.compile(r"^(\S+?)::\S+ PASSED")
"""A line of a verbose run that names a test that passed."""


@pytest.fixture(autouse=True)
def autoload(monkeypatch: pytest.MonkeyPatch) -> None:
    """Lets pytest load the plugins of the environment, as it does where nothing stops it."""
    monkeypatch.delenv("PYTEST_DISABLE_PLUGIN_AUTOLOAD", raising=False)


def write(folder: Path, into: str = "out", /, base: str = "0" * 40, **fields: object) -> None:
    """Writes a decision's record, `decision.json` in `into`: a narrowed one that owes `test_a.py`.

    The decision is measured from `origin/main`, whose one merge base is
    `base`, and chose among the three modules of `SUITE`. Each of `fields`
    replaces the field of its name, and a field given `None` is left out.
    """
    owed = [{"path": "test_a.py", "by": "reached", "says": "It may reach the change."}]
    record: dict[str, object] = {
        "format_version": 1,
        "producer": "ordy 0.1.0",
        "base": {"asked": "origin/main", "from": "default", "commits": [base], "shallow": False},
        "commit": "0" * 40,
        "changed": ["shop.py"],
        "decision": "narrowed",
        "suite": sorted(SUITE),
        "tests": owed,
    }
    record.update(fields)
    line = json.dumps({name: value for name, value in record.items() if value is not None})
    (folder / into).mkdir(exist_ok=True)
    (folder / into / "decision.json").write_text(line + "\n", encoding="utf-8")


def select(pytester: pytest.Pytester, *words: str) -> tuple[pytest.RunResult, list[str]]:
    """Runs the suite in this process under the decision; returns the files whose tests passed."""
    run = pytester.runpytest_inprocess("-v", OPTION, *words)
    passed = {found.group(1) for found in map(PASSED.match, run.outlines) if found}
    return run, sorted(passed)


def test_without_its_option_the_selection_loads_no_extension_module(
    pytester: pytest.Pytester, assert_ran: Ran
) -> None:
    """Without its option the selection, found by its entry point, does nothing and loads nothing.

    Scenario: a suite in no repository is run in a process of its own, with
    no option; a conftest writes, as the run ends, whether a plugin named
    `ordy` is loaded, and whether the extension module is.

    Expected behavior:
    - the test passes, and the run has no section `ordy`;
    - the plugin is loaded, and the extension module is not.
    """
    conftest = (
        "import sys\nfrom pathlib import Path\ndef pytest_sessionfinish(session):\n"
        "    plugins = session.config.pluginmanager\n"
        "    loaded = plugins.has_plugin('ordy'), 'ordy._native' in sys.modules\n"
        "    Path('loaded.txt').write_text(repr(loaded))\n"
    )
    pytester.makepyfile(conftest=conftest, test_a=SUITE["test_a.py"])

    run = pytester.runpytest_subprocess()

    assert_ran(run, passed=1)
    run.stdout.no_fnmatch_line("*= ordy =*")
    assert (pytester.path / "loaded.txt").read_text(encoding="utf-8") == "(True, False)"


def test_the_plugin_is_named_ordy(pytester: pytest.Pytester, assert_ran: Ran) -> None:
    """The plugin's name is `ordy`, so that `-p no:ordy` blocks it.

    Scenario: a suite is run with `-p no:ordy`, and given the option.

    Expected behavior:
    - pytest does not know the option, and exits with `4`.
    """
    pytester.makepyfile(test_a=SUITE["test_a.py"])

    run = pytester.runpytest_inprocess("-p", "no:ordy", OPTION)

    assert_ran(run, 4)
    run.stderr.fnmatch_lines(["*unrecognized arguments: --ordy-decision=out/decision.json*"])


def test_a_narrowed_decision_leaves_out_the_test_files_that_it_does_not_owe(
    pytester: pytest.Pytester, commit: Commit, assert_ran: Ran
) -> None:
    """A narrowed decision of the commit leaves out each file that it chose among and does not owe.

    Scenario: of three test modules, the decision chose among all three and
    owes `test_a.py`; `test_b.py` fails as it is loaded, so that it is shown
    never to be collected. The decision is of the commit checked out, and it
    stands, with `tests.txt`, in a folder that git does not ignore; a file
    that git ignores stands beside the suite.

    Expected behavior:
    - `test_a.py` alone runs, and passes;
    - the run counts one file owed, two not collected and none unknown.
    """
    files = {**SUITE, "test_b.py": "import missing\n", "shop.py": "", ".gitignore": "*.log\n"}
    made = commit(pytester.path, files)
    write(pytester.path, commit=made)
    (pytester.path / "out" / "tests.txt").write_text("test_a.py\n", encoding="utf-8")
    (pytester.path / "run.log").touch()

    run, passed = select(pytester)

    assert_ran(run, 0, passed=1)
    assert passed == ["test_a.py"]
    run.stdout.fnmatch_lines(
        [
            "*= ordy =*",
            "Test files collected that the decision `out/decision.json` owes: 1.",
            "Test files that it chose among and does not owe, not collected: 2.",
            "Test files collected that it says nothing of: 0.",
        ]
    )


def test_a_decision_of_everything_runs_every_test_and_says_its_grounds(
    pytester: pytest.Pytester, commit: Commit, assert_ran: Ran
) -> None:
    """A decision of everything runs every test, and says on which grounds.

    Scenario: the decision of the commit checked out owes every test, on the
    ground `input` about two paths and on `unrecorded`.

    Expected behavior:
    - the three modules run;
    - the run names each ground's word, and the first of its paths.
    """
    made = commit(pytester.path, {**SUITE, "shop.py": ""})
    grounds = [
        {"by": "input", "says": "The lock file changed.", "paths": ["uv.lock", "z.toml"]},
        {"by": "unrecorded", "says": "No recording was given."},
    ]
    write(pytester.path, commit=made, decision="everything", tests=None, grounds=grounds)

    run, passed = select(pytester)

    assert_ran(run, passed=3)
    assert passed == sorted(SUITE)
    run.stdout.fnmatch_lines(
        [
            (
                "Every test runs, since the decision owes every test: "
                "`input` at `uv.lock`, and 1 more; `unrecorded`."
            )
        ]
    )


@pytest.mark.parametrize(
    ("written", "said"),
    [
        (None, "cannot be read: No such file or directory. Name the `decision.json`*"),
        (b"\xff\n", "is not UTF-8. Name the `decision.json`*"),
        (b"{\n", "is not read: The line is not JSON*"),
        (b'{"format_version":0}\n', "is not read: *`format_version` 0, and this reader reads*"),
        (b'{"format_version":"1"}\n', 'is not read: *`format_version` "1"*'),
    ],
    ids=["a missing file", "not UTF-8", "not JSON", "an unknown version", "a version as text"],
)
def test_a_decision_that_is_not_read_runs_every_test(
    pytester: pytest.Pytester, commit: Commit, written: bytes | None, said: str, assert_ran: Ran
) -> None:
    """A decision that is not read runs every test, and the run says why, in the reader's words.

    Scenario: the option names a file that is not there; one that is not
    UTF-8; one that is not JSON; and records of version `0`, the version
    that the format held before 1, and of `"1"`, which is version 1 written
    as text.

    Expected behavior:
    - the three modules run, and the run says why the decision was not read.
    """
    commit(pytester.path, SUITE)
    if written is not None:
        (pytester.path / "out").mkdir()
        (pytester.path / "out" / "decision.json").write_bytes(written)

    run, passed = select(pytester)

    assert_ran(run, passed=3)
    assert passed == sorted(SUITE)
    run.stdout.fnmatch_lines([f"Every test runs, since the decision `out/decision.json` {said}"])


@pytest.mark.parametrize(
    ("named", "said"),
    [
        ("nothing/../out/decision.json", "No such file or directory"),
        ("out/decision.json/.", "Not a directory"),
    ],
    ids=["through a folder that is not there", "with a last ."],
)
def test_a_decision_at_a_path_that_the_system_refuses_is_not_read(
    pytester: pytest.Pytester, commit: Commit, named: str, said: str, assert_ran: Ran
) -> None:
    """A decision named by a path that the system refuses is not read, and every test runs.

    Scenario: the decision of the commit, which owes `test_a.py`, stands in
    `out/`; the option names it through a folder `nothing` that is not
    there, and with a last `.` after the file.

    Expected behavior:
    - the three modules run, and the run says that the decision cannot be
      read, in the system's words.
    """
    made = commit(pytester.path, SUITE)
    write(pytester.path, commit=made)

    run = pytester.runpytest_inprocess(f"--ordy-decision={named}")

    assert_ran(run, passed=3)
    run.stdout.fnmatch_lines(
        [f"Every test runs, since the decision `{named}` cannot be read: {said}. *"]
    )


def test_a_decision_that_does_not_say_its_suite_runs_every_test(
    pytester: pytest.Pytester, commit: Commit, assert_ran: Ran
) -> None:
    """A narrowed decision that does not say which tests it chose among runs every test.

    Scenario: the decision of the commit checked out owes `test_a.py`, and
    has no `suite`, as an older producer writes it.

    Expected behavior:
    - the three modules run, and the run says why.
    """
    made = commit(pytester.path, SUITE)
    write(pytester.path, commit=made, suite=None)

    run, passed = select(pytester)

    assert_ran(run, passed=3)
    assert passed == sorted(SUITE)
    run.stdout.fnmatch_lines(
        [
            (
                "Every test runs, since the decision does not say which tests it chose among. "
                "Run `ordy impact --out` again."
            )
        ]
    )


def test_a_decision_of_another_commit_runs_every_test(
    pytester: pytest.Pytester, commit: Commit, assert_ran: Ran
) -> None:
    """A decision of a commit that is not the one checked out runs every test.

    Scenario: the decision is of the first commit, and a second is checked out.

    Expected behavior:
    - the three modules run, and the run names both commits.
    """
    first = commit(pytester.path, SUITE)
    second = commit(pytester.path, {"shop.py": ""})
    write(pytester.path, commit=first)

    run, passed = select(pytester)

    assert_ran(run, passed=3)
    assert passed == sorted(SUITE)
    run.stdout.fnmatch_lines(
        [
            (
                f"Every test runs, since the decision is of the commit `{first[:12]}`, and the "
                f"checkout is at `{second[:12]}`. Run `ordy impact --out` again."
            )
        ]
    )


@pytest.mark.parametrize(
    ("path", "text"),
    [("shop.py", "x = 2\n"), ("new.py", "")],
    ids=["a tracked file edited", "a file that git does not track or ignore"],
)
def test_a_checkout_that_moved_since_a_decision_of_its_commit_runs_every_test(
    pytester: pytest.Pytester, commit: Commit, path: str, text: str, assert_ran: Ran
) -> None:
    """A decision of the commit runs every test where a file differs from the commit now.

    Scenario: the decision is of the commit checked out; then a tracked file
    is edited, or a file that git neither tracks nor ignores is written.

    Expected behavior:
    - the three modules run, and the run names the file.
    """
    made = commit(pytester.path, {**SUITE, "shop.py": "x = 1\n"})
    write(pytester.path, commit=made)
    (pytester.path / path).write_text(text, encoding="utf-8")

    run, passed = select(pytester)

    assert_ran(run, passed=3)
    assert passed == sorted(SUITE)
    run.stdout.fnmatch_lines(
        [
            (
                f"Every test runs, since the checkout has moved since the decision, at `{path}`. "
                "Run `ordy impact --out` again."
            )
        ]
    )


def working(folder: Path, commit: Commit) -> str:
    """Commits the suite with `shop.py` and `gone.py`, then edits the one and removes the other.

    Returns the commit, the base of a decision of the working tree.
    """
    made = commit(folder, {**SUITE, "shop.py": "x = 1\n", "gone.py": ""})
    (folder / "shop.py").write_text("x = 2\n", encoding="utf-8")
    (folder / "gone.py").unlink()
    return made


def test_a_decision_of_the_working_tree_narrows_while_the_tree_is_as_it_decided(
    pytester: pytest.Pytester, commit: Commit, assert_ran: Ran
) -> None:
    """A decision of the working tree narrows while each path is as it decided.

    Scenario: since the commit, a file is edited and another removed; the
    decision of the working tree names both changed, and the digest of the
    edited file's bytes; the removed file, which reads nothing, has none.

    Expected behavior:
    - `test_a.py` alone runs.
    """
    made = working(pytester.path, commit)
    digest = hashlib.sha256(b"x = 2\n").hexdigest()
    fields = {"changed": ["gone.py", "shop.py"], "digests": {"shop.py": digest}}
    write(pytester.path, base=made, commit=made, working=True, **fields)

    run, passed = select(pytester)

    assert_ran(run, 0, passed=1)
    assert passed == ["test_a.py"]


@pytest.mark.parametrize(
    ("texts", "ran"),
    [
        ((b"x = 2\ny = 3\n", b"x = 2\r\ny = 3\r\n"), ["test_a.py"]),
        ((b"x = 2\r\ny = 3\r\n", b"x = 2\ny = 3\n"), ["test_a.py"]),
        ((b"x = 2\ny = 3\n", b"x = 2\r\ny = 4\r\n"), sorted(SUITE)),
        ((b"x = 2\r\ny = 3\n", b"x = 2\ny = 3\n"), sorted(SUITE)),
        ((b"\0x\n", b"\0x\r\n"), sorted(SUITE)),
    ],
    ids=["LF read at CRLF", "CRLF read at LF", "an edit beside", "mixed ends", "a binary file"],
)
def test_a_decision_of_the_working_tree_is_read_in_a_checkout_of_other_line_ends(
    pytester: pytest.Pytester,
    commit: Commit,
    texts: tuple[bytes, bytes],
    ran: list[str],
    assert_ran: Ran,
) -> None:
    """A decision made where git writes LF narrows where it writes CRLF, and the reverse.

    Scenario: the decision of a working tree states the digest of an edited
    file's bytes; the checkout that reads it holds the same edit at the other
    line ends, each way round; another edit beside them; the edit at LF where
    the decision read one line end as CRLF and one as LF; and a file with a
    zero byte, whose one LF is a CRLF.

    Expected behavior:
    - each way round, `test_a.py` alone runs;
    - of the three others, the three modules run, and the run names the file.
    """
    decided, held = texts
    made = working(pytester.path, commit)
    digests = {"shop.py": hashlib.sha256(decided).hexdigest()}
    fields = {"changed": ["gone.py", "shop.py"], "digests": digests}
    write(pytester.path, base=made, commit=made, working=True, **fields)
    (pytester.path / "shop.py").write_bytes(held)

    run, passed = select(pytester)

    assert_ran(run, passed=len(ran))
    assert passed == ran
    moved = "the checkout has moved since the decision, at `shop.py`." in run.stdout.str()
    assert moved == (ran == sorted(SUITE))


@pytest.mark.parametrize("owed", [["test_b.py"], []], ids=["one test", "none"])
def test_a_decision_of_an_empty_change_runs_what_the_policy_owes_alone(
    pytester: pytest.Pytester, commit: Commit, owed: list[str], assert_ran: Ran
) -> None:
    """A decision of a working tree in which nothing changed runs what the policy owes, no more.

    Scenario: nothing moved since the commit; the decision of the working
    tree names no path changed and holds no digest, `digests` there and
    empty; it owes one test by a stage of the policy, and then none.

    Expected behavior:
    - the test owed alone runs, and none where none is owed; each run exits
      with `0`, and counts the others as not collected.
    """
    made = commit(pytester.path, {**SUITE, "shop.py": "x = 1\n"})
    tests = [{"path": path, "by": "stage", "says": "The policy owes it."} for path in owed]
    folder = pytester.path
    write(folder, base=made, commit=made, working=True, changed=[], digests={}, tests=tests)

    run, passed = select(pytester)

    assert_ran(run, 0)
    assert passed == owed
    left = len(SUITE) - len(owed)
    run.stdout.fnmatch_lines(
        [f"Test files that it chose among and does not owe, not collected: {left}."]
    )


@pytest.mark.parametrize(
    ("moved", "said"),
    [
        ({"shop.py": "x = 3\n"}, "the checkout has moved since the decision, at `shop.py`."),
        ({"new.py": ""}, "the checkout has moved since the decision, at `new.py`."),
        ({"gone.py": "", "new.py": ""}, "*at `gone.py` and 1 more paths."),
        ({}, "the decision is of a working tree, and states no digest of its files*"),
    ],
    ids=["an edited file", "a new file", "two", "no digests"],
)
def test_a_working_tree_that_moved_since_its_decision_runs_every_test(
    pytester: pytest.Pytester, commit: Commit, moved: dict[str, str], said: str, assert_ran: Ran
) -> None:
    """A decision of the working tree runs every test where the tree moved since, or may have.

    Scenario: since a decision of the working tree, the edited file is
    edited again; a file is written that it did not name; the removed file
    comes back beside that one; and, of the tree as it decided, the record
    states no digests.

    Expected behavior:
    - the three modules run, and the run names the first path, or says why.
    """
    made = working(pytester.path, commit)
    digests = {"shop.py": hashlib.sha256(b"x = 2\n").hexdigest()} if moved else None
    fields = {"changed": ["gone.py", "shop.py"], "digests": digests}
    write(pytester.path, base=made, commit=made, working=True, **fields)
    for path, text in moved.items():
        (pytester.path / path).write_text(text, encoding="utf-8")

    run, passed = select(pytester)

    assert_ran(run, passed=3)
    assert passed == sorted(SUITE)
    run.stdout.fnmatch_lines([f"Every test runs, since {said}*"])


@pytest.mark.parametrize(
    ("folder", "said"),
    [("no repository", "`git rev-parse` failed"), ("a repository", "`git diff` failed")],
    ids=["no repository", "a base that the repository does not hold"],
)
def test_a_decision_that_cannot_be_held_to_the_checkout_runs_every_test(
    pytester: pytest.Pytester, commit: Commit, folder: str, said: str, assert_ran: Ran
) -> None:
    """A decision that cannot be held to a checkout runs every test, and says git's failure.

    Scenario: a decision is given in a folder of no repository; and one of
    the working tree, whose base the repository does not hold, in one.

    Expected behavior:
    - the three modules run, and the run says what git refused.
    """
    if folder == "a repository":
        made = commit(pytester.path, SUITE)
        digests = {"shop.py": "0" * 64}
        write(pytester.path, base="f" * 40, commit=made, working=True, digests=digests)
    else:
        pytester.makepyfile(**{name.removesuffix(".py"): text for name, text in SUITE.items()})
        write(pytester.path)

    run, passed = select(pytester)

    assert_ran(run, passed=3)
    assert passed == sorted(SUITE)
    run.stdout.fnmatch_lines(
        [f"Every test runs, since the decision cannot be held to the checkout: {said}*"]
    )


def test_a_test_file_that_the_decision_says_nothing_of_runs(
    pytester: pytest.Pytester, commit: Commit, assert_ran: Ran
) -> None:
    """A test file that the decision did not choose among runs.

    Scenario: beside the three modules that the decision chose among, a
    fourth stands that it says nothing of, as a file outside a policy's suite
    does.

    Expected behavior:
    - the owed module and the fourth run;
    - the run counts the fourth.
    """
    made = commit(pytester.path, {**SUITE, "test_d.py": "def test_d():\n    pass\n"})
    write(pytester.path, commit=made)

    run, passed = select(pytester)

    assert_ran(run, passed=2)
    assert passed == ["test_a.py", "test_d.py"]
    run.stdout.fnmatch_lines(["Test files collected that it says nothing of: 1."])


def test_a_file_named_on_the_command_line_is_never_left_out(
    pytester: pytest.Pytester, commit: Commit, assert_ran: Ran
) -> None:
    """A test file named on the command line runs, whatever the decision.

    Scenario: the run names `test_b.py`, which the decision chose among and
    does not owe.

    Expected behavior:
    - `test_b.py` runs;
    - the run says that `test_a.py`, owed, is not collected, and not that a
      conftest or another plugin had `test_b.py` collected.
    """
    made = commit(pytester.path, SUITE)
    write(pytester.path, commit=made)

    run, passed = select(pytester, "test_b.py")

    assert_ran(run, passed=1)
    assert passed == ["test_b.py"]
    run.stdout.fnmatch_lines(["Test files that it owes and this run does not collect: test_a.py."])
    run.stdout.no_fnmatch_line("*told pytest to*")


@pytest.mark.parametrize(
    ("words", "ran"),
    [
        (["-o", "testpaths=tests/test_b.py"], ["tests/test_b.py"]),
        (["-o", "testpaths=tests/test_[ab].py"], ["tests/test_a.py", "tests/test_b.py"]),
        (["tests", "tests/test_b.py"], ["tests/test_a.py"]),
    ],
    ids=["testpaths names it", "a pattern of testpaths finds it", "given beside its folder"],
)
def test_a_file_is_left_out_unless_it_is_itself_a_path_that_pytest_collects_from(
    pytester: pytest.Pytester, commit: Commit, words: list[str], ran: list[str], assert_ran: Ran
) -> None:
    """A test file that is itself a path that pytest collects from runs, whoever gives the path.

    Scenario: the decision chose among the three modules of `tests`, and owes
    `tests/test_a.py`. `tests/test_b.py` is given by the `testpaths` of
    pytest's configuration, by its name and by a pattern that finds
    `tests/test_a.py` too; and on the command line, beside `tests`, which
    holds it, where pytest 9 collects from `tests` alone.

    Expected behavior:
    - given by `testpaths`, `tests/test_b.py` runs, though not owed;
    - given beside its folder, it is left out;
    - the run narrows: it counts `tests/test_a.py`, where it collects it, as
      owed;
    - it never says that a conftest or another plugin had `tests/test_b.py`
      collected.
    """
    suite = {f"tests/{name}": text for name, text in SUITE.items()}
    made = commit(pytester.path, {**suite, "pyproject.toml": "[tool.pytest.ini_options]\n"})
    owed = [{"path": "tests/test_a.py", "by": "reached", "says": "It may reach the change."}]
    write(pytester.path, commit=made, suite=sorted(suite), tests=owed)

    run, passed = select(pytester, *words)

    assert_ran(run, passed=len(ran))
    assert passed == ran
    owed_and_collected = ran.count("tests/test_a.py")
    run.stdout.fnmatch_lines(
        [f"Test files collected that the decision `out/decision.json` owes: {owed_and_collected}."]
    )
    run.stdout.no_fnmatch_line("*told pytest to*")


def test_the_files_owed_outside_the_run_are_counted_and_the_first_named(
    pytester: pytest.Pytester, commit: Commit, assert_ran: Ran
) -> None:
    """The files that the decision owes and the run does not collect are named, ten at most.

    Scenario: the decision chose among a module of `one` and twelve of
    `two`, and owes all thirteen; the run is given `one` alone.

    Expected behavior:
    - the module of `one` runs;
    - the run names the first ten of `two`, and says how many more.
    """
    others = [f"two/test_{number:02}.py" for number in range(12)]
    files = dict.fromkeys(["one/test_a.py", *others], "def test_one():\n    pass\n")
    made = commit(pytester.path, files)
    owed = [{"path": path, "by": "reached", "says": "It may reach it."} for path in sorted(files)]
    write(pytester.path, commit=made, suite=sorted(files), tests=owed)

    run, passed = select(pytester, "one")

    assert_ran(run, passed=1)
    assert passed == ["one/test_a.py"]
    named = ", ".join(others[:10])
    run.stdout.fnmatch_lines(
        [f"Test files that it owes and this run does not collect: {named}, and 2 more."]
    )


@pytest.mark.parametrize("words", [[], ["-n", "2"]], ids=["one process", "two workers"])
def test_a_narrowed_decision_that_leaves_no_test_exits_0(
    pytester: pytest.Pytester, commit: Commit, words: list[str], assert_ran: Ran
) -> None:
    """A run in which a narrowed decision leaves no test exits 0, where pytest exits 5.

    Scenario: the decision chose among the three modules, and owes none; the
    run is in one process, and over two workers of pytest-xdist.

    Expected behavior:
    - no test runs, and the run exits with `0`;
    - it says that the decision owes no test of the run.
    """
    made = commit(pytester.path, SUITE)
    write(pytester.path, commit=made, tests=[])

    run, passed = select(pytester, *words)

    assert_ran(run, 0)
    assert passed == []
    run.stdout.fnmatch_lines(
        [
            (
                "The decision owes no test of this run, so the run exits 0, where pytest exits 5 "
                "for a run with no test."
            )
        ]
    )


@pytest.mark.parametrize("words", [[], ["-n", "2"]], ids=["one process", "two workers"])
@pytest.mark.parametrize("chosen", [["-k", "nothing"], ["-m", "slow"]], ids=["-k", "-m"])
def test_a_narrowed_run_that_an_option_leaves_with_no_test_exits_5(
    pytester: pytest.Pytester, commit: Commit, chosen: list[str], words: list[str], assert_ran: Ran
) -> None:
    """A narrowed run that `-k` or `-m` leaves with no test exits 5, as pytest does.

    Scenario: the decision owes `test_a.py`, and leaves out the two others;
    `-k` or `-m` deselects the one test left. The run is in one process, and
    over two workers of pytest-xdist.

    Expected behavior:
    - no test runs, and the run exits with `5`;
    - it does not say that the decision owes no test of the run.
    """
    made = commit(pytester.path, SUITE)
    write(pytester.path, commit=made)

    run, passed = select(pytester, *chosen, *words)

    assert_ran(run, 5)
    assert passed == []
    run.stdout.no_fnmatch_line("*owes no test of this run*")
    run.stdout.fnmatch_lines(["Test files that it chose among and does not owe, not collected: 2."])


@pytest.mark.parametrize("words", [[], ["-n", "2"]], ids=["one process", "two workers"])
@pytest.mark.parametrize(
    "case",
    [
        ("import pytest\n\npytest.importorskip('not_a_module')\n", []),
        ("", []),
        (SUITE["test_a.py"], ["--ignore=one"]),
        (SUITE["test_a.py"], ["two"]),
    ],
    ids=["it skips itself as it loads", "it holds none", "`--ignore` drops it", "it is not given"],
)
def test_a_run_to_which_no_owed_file_gives_a_test_exits_0_and_says_so(
    pytester: pytest.Pytester,
    commit: Commit,
    case: tuple[str, list[str]],
    words: list[str],
    assert_ran: Ran,
) -> None:
    """A run left with no test says that the decision owes none of it only where it owes none.

    Scenario: the decision chose among `one/test_a.py` and the two modules of
    `two`, and owes the first, which gives the run no test: it skips itself
    as it loads, holds no test, is dropped by `--ignore`, or stands outside
    `two`, which the run is given. The run is in one process, and over two
    workers of pytest-xdist.

    Expected behavior:
    - no test runs, and the run exits with `0`;
    - it names `one/test_a.py` as owed and not collected, and then says that
      no file that the decision owes gave it a test;
    - it does not say that the decision owes no test of the run.
    """
    module, chosen = case
    files = {"one/test_a.py": module}
    files |= {f"two/{name}": text for name, text in SUITE.items() if name != "test_a.py"}
    made = commit(pytester.path, files)
    owed = [{"path": "one/test_a.py", "by": "reached", "says": "It may reach the change."}]
    write(pytester.path, commit=made, suite=sorted(files), tests=owed)

    run, passed = select(pytester, *chosen, *words)

    assert_ran(run, 0)
    assert passed == []
    run.stdout.fnmatch_lines(
        [
            "Test files that it owes and this run does not collect: one/test_a.py.",
            (
                "No file that the decision owes gave this run a test, so the run exits 0, where "
                "pytest exits 5 for a run with no test."
            ),
        ],
        consecutive=True,
    )
    run.stdout.no_fnmatch_line("*owes no test of this run*")


@pytest.mark.parametrize("words", [[], ["-n", "2"]], ids=["one process", "two workers"])
@pytest.mark.parametrize(
    "case",
    [("tests/pkg", 5), ("shop", 5), ("tests", 0)],
    ids=["a folder beside files left out", "a folder of no test", "a folder of files left out"],
)
def test_a_file_left_out_counts_only_beneath_a_path_that_the_run_is_given(
    pytester: pytest.Pytester,
    commit: Commit,
    case: tuple[str, int],
    words: list[str],
    assert_ran: Ran,
) -> None:
    """A run given a folder exits 0 only where the decision left out a file beneath it.

    Scenario: the decision chose among the three modules of `tests`, and owes
    none; `tests/pkg` is a package that holds no test module, and so is
    `shop`. The run is given `tests/pkg`, on whose way pytest walks past the
    three modules, `shop`, or `tests`, in one process and over two workers
    of pytest-xdist.

    Expected behavior:
    - no test runs;
    - given `tests/pkg` or `shop`, the run exits with `5`, as pytest does, and
      does not say that the decision owes no test of it;
    - given `tests`, it exits with `0`, and says so.
    """
    given, status = case
    suite = {f"tests/{name}": text for name, text in SUITE.items()}
    made = commit(pytester.path, {**suite, "tests/pkg/__init__.py": "", "shop/__init__.py": ""})
    write(pytester.path, commit=made, suite=sorted(suite), tests=[])

    run, passed = select(pytester, given, *words)

    assert_ran(run, status)
    said = "owes no test of this run" in run.stdout.str()
    assert (passed, said) == ([], status == 0)


@pytest.mark.parametrize("words", [[], ["-n", "2"]], ids=["one process", "two workers"])
@pytest.mark.parametrize(
    "case",
    [
        (".", ["-o", "testpaths=tests/empty"], 5),
        ("tests/empty", [], 5),
        (".", ["-o", "testpaths=tests"], 0),
    ],
    ids=["testpaths of no test", "started in a folder of no test", "testpaths of files left out"],
)
def test_a_run_given_no_path_counts_a_file_left_out_beneath_what_pytest_collects_from(
    pytester: pytest.Pytester,
    commit: Commit,
    case: tuple[str, list[str], int],
    words: list[str],
    assert_ran: Ran,
) -> None:
    """A run given no path exits 0 only where the decision left out a file beneath its paths.

    Scenario: pytest's configuration stands at the top; the decision chose
    among the three modules of `tests`, and owes none; `tests/empty` is a
    package that holds no test module. The run is given no path, with the
    `testpaths` `tests/empty` or `tests`, or is started in `tests/empty`;
    pytest walks past the three modules on its way to `tests/empty`. It
    runs in one process and over two workers of pytest-xdist.

    Expected behavior:
    - with the `testpaths` `tests/empty`, or started there, the run exits
      with `5`, as pytest does, and does not say that the decision owes no
      test of it;
    - with the `testpaths` `tests`, it exits with `0`, and says so.
    """
    start, chosen, status = case
    suite = {f"tests/{name}": text for name, text in SUITE.items()}
    configuration = {"tests/empty/__init__.py": "", "pyproject.toml": "[tool.pytest.ini_options]\n"}
    made = commit(pytester.path, {**suite, **configuration})
    write(pytester.path, commit=made, suite=sorted(suite), tests=[])
    decision = pytester.path / "out" / "decision.json"

    with pytest.MonkeyPatch.context() as patch:
        patch.chdir(pytester.path / start)
        run = pytester.runpytest_inprocess(f"--ordy-decision={decision}", *chosen, *words)

    assert_ran(run, status)
    assert ("owes no test of this run" in run.stdout.str()) == (status == 0)


@pytest.mark.parametrize("words", [[], ["-n", "2"]], ids=["one process", "two workers"])
@pytest.mark.parametrize(
    "case",
    [("shop.tests", 0), ("shop.empty", 5)],
    ids=["a package of files left out", "a package of no test"],
)
def test_a_package_that_pyargs_names_stands_for_its_folder(
    pytester: pytest.Pytester,
    commit: Commit,
    case: tuple[str, int],
    words: list[str],
    assert_ran: Ran,
) -> None:
    """Under `--pyargs`, a package that Python finds stands for its folder, as pytest finds it.

    Scenario: the package `shop` holds the module `test_top.py` and two
    packages, `tests`, of the module `test_inner.py`, and `empty`, of no
    test module; the decision chose among the two modules, and owes none.
    Python finds `shop` from the top, which pytest's configuration puts on
    Python's path. The run is given `--pyargs shop.tests`
    or, on whose way pytest walks past `test_top.py`, `--pyargs shop.empty`,
    in one process and over two workers of pytest-xdist.

    Expected behavior:
    - no test runs;
    - given `shop.tests`, the run exits with `0`, and says that the decision
      owes no test of it;
    - given `shop.empty`, it exits with `5`, as pytest does, and does not.
    """
    name, status = case
    suite = {
        "shop/test_top.py": "def test_top():\n    pass\n",
        "shop/tests/test_inner.py": "def test_inner():\n    pass\n",
    }
    packages = dict.fromkeys(
        ["shop/__init__.py", "shop/tests/__init__.py", "shop/empty/__init__.py"], ""
    )
    configuration = {"pyproject.toml": '[tool.pytest.ini_options]\npythonpath = ["."]\n'}
    made = commit(pytester.path, {**suite, **packages, **configuration})
    write(pytester.path, commit=made, suite=sorted(suite), tests=[])

    run, passed = select(pytester, "--pyargs", name, *words)

    assert_ran(run, status)
    said = "owes no test of this run" in run.stdout.str()
    assert (passed, said) == ([], status == 0)


@pytest.mark.parametrize("words", [[], ["-n", "2"]], ids=["one process", "two workers"])
@pytest.mark.parametrize(
    "rooted", [["-c", "member/pyproject.toml"], ["--rootdir=tests"]], ids=["-c", "--rootdir"]
)
def test_a_test_file_outside_the_folder_the_run_is_rooted_in_is_counted_by_its_path(
    pytester: pytest.Pytester, commit: Commit, rooted: list[str], words: list[str], assert_ran: Ran
) -> None:
    """A test file collected outside the folder that the run is rooted in is counted by its path.

    Scenario: the decision chose among `tests/test_tax.py`, `tests/test_misc.py`
    and `member/tests/test_mtax.py`, and owes the first and the last; the
    member holds a configuration of pytest of its own. pytest starts at the
    top, rooted in `member` by `-c member/pyproject.toml`, or in `tests` by
    `--rootdir=tests`, so that one owed file lies outside that folder; the
    run is in one process and over two workers of pytest-xdist.

    Expected behavior:
    - the two owed files' tests pass;
    - the run counts two files owed, one not collected and none that the
      decision says nothing of, and names no owed file as not collected.
    """
    suite = {
        path: f"def test_{Path(path).stem}():\n    pass\n"
        for path in ["tests/test_tax.py", "tests/test_misc.py", "member/tests/test_mtax.py"]
    }
    made = commit(pytester.path, {**suite, "member/pyproject.toml": "[tool.pytest.ini_options]\n"})
    owed = [
        {"path": path, "by": "reached", "says": "It may reach the change."}
        for path in ["member/tests/test_mtax.py", "tests/test_tax.py"]
    ]
    write(pytester.path, commit=made, suite=sorted(suite), tests=owed)

    run, _ = select(pytester, *rooted, *words)

    assert_ran(run, passed=2)
    run.stdout.fnmatch_lines(
        [
            "Test files collected that the decision `out/decision.json` owes: 2.",
            "Test files that it chose among and does not owe, not collected: 1.",
            "Test files collected that it says nothing of: 0.",
        ]
    )
    run.stdout.no_fnmatch_line("*owes and this run does not collect*")


def test_a_worker_that_tells_nothing_keeps_pytest_s_exit(
    pytester: pytest.Pytester, commit: Commit, assert_ran: Ran
) -> None:
    """A run of no test exits 5, as pytest does, where a worker of pytest-xdist told nothing.

    Scenario: the decision chose among the three modules, and owes none; the
    run is over two workers of pytest-xdist, and a conftest takes out what
    the first worker would tell, as that worker ends.

    Expected behavior:
    - no test runs, and the run exits with `5`;
    - it does not say that the decision owes no test of the run.
    """
    drop = (
        "import pytest\n@pytest.hookimpl(trylast=True)\ndef pytest_sessionfinish(session):\n"
        "    config = session.config\n"
        "    if getattr(config, 'workerinput', {}).get('workerid') == 'gw0':\n"
        "        config.workeroutput.pop('ordy_selection')\n"
    )
    made = commit(pytester.path, {**SUITE, **COMPILED, "conftest.py": drop})
    write(pytester.path, commit=made, tests=[])

    run, passed = select(pytester, "-n", "2")

    assert_ran(run, 5)
    assert passed == []
    run.stdout.no_fnmatch_line("*owes no test of this run*")


def test_a_run_of_no_test_from_which_the_decision_left_nothing_out_keeps_pytest_s_exit(
    pytester: pytest.Pytester, commit: Commit, assert_ran: Ran
) -> None:
    """A narrowed run that ends with no test exits 5, as pytest does, where nothing was left out.

    Scenario: the repository holds no test file, and its decision of the
    commit chose among none and owes none; the run is in one process.

    Expected behavior:
    - no test runs, and the run exits with `5`;
    - it counts no file left out, and does not say that the decision owes no
      test of the run.
    """
    made = commit(pytester.path, {"shop.py": ""})
    write(pytester.path, commit=made, suite=[], tests=[])

    run, passed = select(pytester)

    assert_ran(run, 5)
    assert passed == []
    run.stdout.fnmatch_lines(["Test files that it chose among and does not owe, not collected: 0."])
    run.stdout.no_fnmatch_line("*owes no test of this run*")


def test_a_decision_named_through_a_link_narrows_as_its_own_path_does(
    pytester: pytest.Pytester,
    commit: Commit,
    tmp_path_factory: pytest.TempPathFactory,
    assert_ran: Ran,
) -> None:
    """A decision named through a link narrows the run as the same decision named by its path.

    Scenario: the decision of the commit owes `test_a.py`, and stands with
    its `tests.txt` in `.ordy/`, which git does not ignore. It is named
    through a link in a folder outside the repository, to the file; through
    one in `links/`, which git ignores, to the file; and through one there to
    `.ordy/`.

    Expected behavior:
    - each run passes one test, and says that it left two files out.
    """
    made = commit(pytester.path, {**SUITE, ".gitignore": "links/\n__pycache__/\n"})
    write(pytester.path, ".ordy", commit=made)
    (pytester.path / ".ordy" / "tests.txt").write_text("test_a.py\n", encoding="utf-8")
    outside = tmp_path_factory.mktemp("outside") / "decision.json"
    outside.symlink_to(pytester.path / ".ordy" / "decision.json")
    (pytester.path / "links").mkdir()
    (pytester.path / "links" / "decision.json").symlink_to(Path("..", ".ordy", "decision.json"))
    (pytester.path / "links" / "ordy").symlink_to(Path("..", ".ordy"), target_is_directory=True)

    for named in [str(outside), "links/decision.json", "links/ordy/decision.json"]:
        run = pytester.runpytest_inprocess(f"--ordy-decision={named}")

        assert_ran(run, passed=1)
        run.stdout.fnmatch_lines(
            ["Test files that it chose among and does not owe, not collected: 2."]
        )


@pytest.mark.parametrize(
    "case",
    [("tests", "pyproject.toml"), ("member", "member/pyproject.toml")],
    ids=["a folder of the top's project", "a project of its own"],
)
def test_a_decision_named_through_the_folder_above_narrows_as_one_named_whole(
    pytester: pytest.Pytester,
    commit: Commit,
    monkeypatch: pytest.MonkeyPatch,
    case: tuple[str, str],
    assert_ran: Ran,
) -> None:
    """A decision named through `..` narrows the run as the same decision named by its whole path.

    Scenario: the three modules stand in a folder below the top, with
    pytest's configuration at the top, or in that folder, as a project of
    its own. The decision of the commit owes the folder's `test_a.py`, and
    stands in `.ordy/`, which git does not ignore. pytest starts in the
    folder, and is given the decision as `../.ordy/decision.json`, then by
    its whole path.

    Expected behavior:
    - each run passes one test, and says that it left two files out.
    """
    place, configuration = case
    files = {f"{place}/{name}": text for name, text in SUITE.items()}
    configured = {configuration: "[tool.pytest.ini_options]\n"}
    made = commit(pytester.path, {**files, **COMPILED, **configured})
    owed = [{"path": f"{place}/test_a.py", "by": "reached", "says": "It may reach the change."}]
    write(pytester.path, ".ordy", commit=made, suite=sorted(files), tests=owed)
    monkeypatch.chdir(pytester.path / place)

    for named in ["../.ordy/decision.json", str(pytester.path / ".ordy" / "decision.json")]:
        run = pytester.runpytest_inprocess(f"--ordy-decision={named}")

        assert_ran(run, passed=1)
        run.stdout.fnmatch_lines(
            ["Test files that it chose among and does not owe, not collected: 2."]
        )


def test_the_option_as_two_words_is_refused(
    pytester: pytest.Pytester, commit: Commit, assert_ran: Ran
) -> None:
    """The option and its file are one word, since pytest may take a word alone for a path.

    Scenario: a fresh decision is named with the option and its file as two words.

    Expected behavior:
    - the run exits with `4`, and says to write one word.
    """
    made = commit(pytester.path, SUITE)
    write(pytester.path, commit=made)

    run = pytester.runpytest_inprocess("--ordy-decision", "out/decision.json")

    assert_ran(run, 4)
    run.stderr.fnmatch_lines(["*Write `--ordy-decision=out/decision.json`, one word*"])


def test_a_conftest_that_keeps_a_file_wins(
    pytester: pytest.Pytester, commit: Commit, assert_ran: Ran
) -> None:
    """A conftest that keeps a file answers before the selection, and the file runs.

    Scenario: a conftest keeps `test_b.py`, which the decision chose among
    and does not owe.

    Expected behavior:
    - `test_a.py` and `test_b.py` run, and `test_c.py` does not.
    """
    conftest = (
        "def pytest_ignore_collect(collection_path):\n"
        "    return False if collection_path.name == 'test_b.py' else None\n"
    )
    made = commit(pytester.path, {**SUITE, **COMPILED, "conftest.py": conftest})
    write(pytester.path, commit=made)

    run, passed = select(pytester)

    assert_ran(run, passed=2)
    assert passed == ["test_a.py", "test_b.py"]


def test_every_worker_collects_what_the_controller_decided(
    pytester: pytest.Pytester, commit: Commit, assert_ran: Ran
) -> None:
    """Under pytest-xdist, every worker collects what the controller decided, whatever the file.

    Scenario: a conftest writes, in each worker of pytest-xdist and before it
    collects, a decision that owes `test_b.py` over the one that owes
    `test_a.py`, whole at once, so that no worker reads what another has half
    written; the suite is run with `-n 0` and then with `-n 2`.

    Expected behavior:
    - each run passes `test_a.py`'s test alone.
    """
    rewrite = (
        "def pytest_configure(config):\n"
        "    if hasattr(config, 'workerinput'):\n"
        "        file = config.invocation_params.dir / 'out' / 'decision.json'\n"
        '        owed = file.read_text().replace(\'"path": "test_a.py\', \'"path": "test_b.py\')\n'
        "        own = file.with_name(config.workerinput['workerid'])\n"
        "        own.write_text(owed)\n"
        "        own.replace(file)\n"
    )
    made = commit(pytester.path, {**SUITE, **COMPILED, "conftest.py": rewrite})
    write(pytester.path, commit=made)

    alone = pytester.runpytest_inprocess(OPTION, "-rp", "-n", "0")
    spread = pytester.runpytest_inprocess(OPTION, "-rp", "-n", "2")

    for run in (alone, spread):
        assert_ran(run, passed=1)
        run.stdout.fnmatch_lines(["PASSED test_a.py::test_a"])
    rewritten = (pytester.path / "out" / "decision.json").read_text(encoding="utf-8")
    assert '"path": "test_b.py"' in rewritten


SHOP: Final = {f"shop/tests/test_{name}.py": f"def test_{name}():\n    pass\n" for name in "abc"}
"""Three test modules of a folder `tests` inside a folder `shop`, each of one test that passes."""


@pytest.mark.parametrize("spread", [([], 1), (["-n", "2"], 3)], ids=["one process", "two workers"])
@pytest.mark.parametrize("decision", ["everything", "narrowed"])
def test_a_package_that_pyargs_names_is_loaded_no_earlier_than_pytest_loads_it(
    pytester: pytest.Pytester,
    commit: Commit,
    decision: str,
    spread: tuple[list[str], int],
    assert_ran: Ran,
) -> None:
    """Under `--pyargs`, the selection loads no package, so that pytest loads it as it collects.

    Scenario: the run is given `--pyargs shop.tests`, under a decision that
    owes every test and under one that owes `test_a.py` of three; a conftest
    writes, as the session starts in each process, whether `shop` is loaded.
    The run is in one process and over two workers of pytest-xdist.

    Expected behavior:
    - no process has loaded `shop` as its session starts;
    - the tests that the decision owes pass.
    """
    words, processes = spread
    says = (
        "import sys\nfrom pathlib import Path\ndef pytest_sessionstart():\n"
        "    with Path('loaded.txt').open('a') as file:\n"
        "        print('shop' in sys.modules, file=file)\n"
    )
    packages = {"shop/__init__.py": "", "shop/tests/__init__.py": "", "conftest.py": says}
    configuration = {"pyproject.toml": '[tool.pytest.ini_options]\npythonpath = ["."]\n'}
    made = commit(pytester.path, {**SHOP, **COMPILED, **packages, **configuration})
    suite = sorted(SHOP)
    if decision == "narrowed":
        owed = [{"path": suite[0], "by": "reached", "says": "It may reach the change."}]
        write(pytester.path, commit=made, suite=suite, tests=owed)
    else:
        write(pytester.path, commit=made, suite=suite, decision=decision, tests=None, grounds=[])

    run, _ = select(pytester, "--pyargs", "shop.tests", *words)

    assert_ran(run, passed=3 if decision == "everything" else 1)
    loaded = (pytester.path / "loaded.txt").read_text(encoding="utf-8").split()
    assert loaded == ["False"] * processes


@pytest.mark.parametrize("words", [[], ["-n", "2"]], ids=["one process", "two workers"])
@pytest.mark.parametrize(
    "case",
    [
        ("shop.tests", [], 'pythonpath = ["."]\nconsider_namespace_packages = true\n'),
        ("shop", ["shop/__init__.py", "shop/tests/__init__.py"], 'pythonpath = ["shop/.."]\n'),
    ],
    ids=["a package with no `__init__.py`", "a package found through `..`"],
)
def test_a_name_that_pyargs_gives_stands_for_the_folder_that_pytest_finds(
    pytester: pytest.Pytester,
    commit: Commit,
    case: tuple[str, list[str], str],
    words: list[str],
    assert_ran: Ran,
) -> None:
    """Under `--pyargs`, a package stands for the folder that pytest collects from, however found.

    Scenario: the decision chose among the three modules of `shop.tests`, and
    owes none. The run is given `--pyargs shop.tests`, where neither folder
    holds an `__init__.py` and pytest is told to consider such packages, and
    `--pyargs shop`, the package above, where Python's path names the top as
    `shop/..`; in one process and over two workers of pytest-xdist.

    Expected behavior:
    - no test runs, and the run exits with `0`, as one given the folder does;
    - it counts the three files left out.
    """
    name, packages, options = case
    configuration = {"pyproject.toml": f"[tool.pytest.ini_options]\n{options}"}
    made = commit(pytester.path, {**SHOP, **dict.fromkeys(packages, ""), **configuration})
    write(pytester.path, commit=made, suite=sorted(SHOP), tests=[])

    run, passed = select(pytester, "--pyargs", name, *words)

    assert_ran(run, 0)
    assert passed == []
    run.stdout.fnmatch_lines(["Test files that it chose among and does not owe, not collected: 3."])


def test_a_decision_of_the_working_tree_is_held_to_the_first_of_its_base_s_commits(
    pytester: pytest.Pytester, commit: Commit, assert_ran: Ran
) -> None:
    """A decision of the working tree is of what differs from the first commit of its base.

    Scenario: a second commit adds `new.py` to the first, and `shop.py` is
    edited in the tree; the decision names `shop.py` changed, with its
    digest, and its base holds the second commit and then the first, from
    which `new.py` differs too, as a history with two merge bases has it.

    Expected behavior:
    - `test_a.py` alone runs.
    """
    first = commit(pytester.path, {**SUITE, "shop.py": "x = 1\n"})
    second = commit(pytester.path, {"new.py": ""})
    (pytester.path / "shop.py").write_text("x = 2\n", encoding="utf-8")
    digests = {"shop.py": hashlib.sha256(b"x = 2\n").hexdigest()}
    write(pytester.path, base=second, commit=second, working=True, digests=digests)
    decision = pytester.path / "out" / "decision.json"
    record = json.loads(decision.read_text(encoding="utf-8"))
    record["base"]["commits"] = [second, first]
    decision.write_text(json.dumps(record) + "\n", encoding="utf-8")

    run, passed = select(pytester)

    assert_ran(run, 0, passed=1)
    assert passed == ["test_a.py"]


@pytest.mark.parametrize("words", [[], ["-n", "2"]], ids=["one process", "two workers"])
def test_a_run_says_how_many_files_a_conftest_keeps_that_the_decision_does_not_owe(
    pytester: pytest.Pytester, commit: Commit, words: list[str], assert_ran: Ran
) -> None:
    """A run whose conftest keeps files that the decision does not owe says so, and how many.

    Scenario: a conftest answers `False` for every file that pytest asks
    whether to leave out; the decision chose among the three modules, and owes
    `test_a.py`. The run is in one process, and over two workers of
    pytest-xdist, each of which collects every file.

    Expected behavior:
    - the three modules run;
    - the run counts one file owed, none left out, and two that the conftest
      or another plugin had collected, each once.
    """
    conftest = "def pytest_ignore_collect():\n    return False\n"
    made = commit(pytester.path, {**SUITE, **COMPILED, "conftest.py": conftest})
    write(pytester.path, commit=made)

    run, _ = select(pytester, *words)

    assert_ran(run, passed=3)
    run.stdout.fnmatch_lines(
        [
            "Test files collected that the decision `out/decision.json` owes: 1.",
            "Test files that it chose among and does not owe, not collected: 0.",
            (
                "Test files that it chose among and does not owe, collected since your conftest, "
                "or another plugin, told pytest to: 2."
            ),
            "Test files collected that it says nothing of: 0.",
        ],
        consecutive=True,
    )
