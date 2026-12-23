# SPDX-License-Identifier: MIT OR Apache-2.0
"""The plugin that records a run of pytest for `ordy impact`: `pytest -p ordy.recorder`."""

import shutil
import tempfile
from collections import defaultdict
from collections.abc import Generator
from contextlib import contextmanager
from pathlib import Path
from typing import Final

import pytest

from ordy import _child, checkout, recording
from ordy._system import system
from ordy.uses import Uses

OPTION: Final = "--ordy-recording"
"""The option that names the file to write, without which the plugin does nothing."""

NAMED: Final = 10
"""The most paths that a line of the run's end names."""


def pytest_addoption(parser: pytest.Parser) -> None:
    """Adds the option that names the file of the recording."""
    parser.getgroup("ordy").addoption(
        OPTION,
        metavar="FILE",
        help="record what each test uses, and write it to FILE, for `ordy impact`; in one word",
    )


@pytest.hookimpl(wrapper=True, tryfirst=True)
def pytest_load_initial_conftests(early_config: pytest.Config, args: list[str]) -> Generator[None]:
    """Starts to record, before pytest loads the first conftest."""
    named = early_config.known_args_namespace.ordy_recording
    if named is None:
        return (yield)
    if OPTION in args:
        # Pytest looks for its configuration before it loads a plugin, and takes
        # a word that it does not know for a path of tests, where a file is there.
        message = (
            f"Write `{OPTION}={named}`, one word: pytest takes the file for a path of tests "
            "where it stands alone, and may then read another configuration."
        )
        raise pytest.UsageError(message)
    here = early_config.invocation_params.dir
    try:
        read = checkout.read(str(here))
    except checkout.CheckoutError as error:
        raise pytest.UsageError(str(error)) from error
    # The folder where each child interpreter writes what it used, with the top for them to read.
    children = tempfile.mkdtemp(prefix="ordy-children-")
    Path(children, _child.TOP).write_text(read.top, encoding="utf-8")
    recorder = Recorder(read, Uses(read.top, children), here / named, children)
    # Pytest runs this however the run ends, where its configuration fails too.
    early_config.add_cleanup(recorder.end)
    early_config.pluginmanager.register(recorder, "ordy-recorder")
    recorder.hear()
    return (yield)


class Recorder:
    """One run of pytest, recorded: the test in hand, and the tests that it speaks for."""

    def __init__(self, read: checkout.Checkout, uses: Uses, target: Path, children: str) -> None:
        """Starts with no test in hand: the recording is written to `target` as the run ends.

        `children` is the folder where the child interpreters write their uses.
        """
        self.checkout = read
        self.uses = uses
        self.target = target
        self.children = children
        self.before = system.environ.get(_child.VARIABLE)
        """The variable of the children as the run found it, which it is again once the run ends."""
        self.collected: defaultdict[str, set[str]] = defaultdict(set)
        self.ran: defaultdict[str, set[str]] = defaultdict(set)
        self.passed: set[str] = set()
        self.failed: set[str] = set()
        self.said: list[str] = []

    def hear(self) -> None:
        """Hears each use from now on, and each child interpreter's, which the variable asks for."""
        self.uses.start()
        system.environ[_child.VARIABLE] = self.children

    def stop(self) -> None:
        """Hears nothing from now on, and asks no child to hear: the variable is as it was found."""
        self.uses.stop()
        if self.before is None:
            system.environ.pop(_child.VARIABLE, None)
        else:
            system.environ[_child.VARIABLE] = self.before

    def end(self) -> None:
        """Stops, and leaves no folder of its own: however the run ended, its configuration too."""
        self.stop()
        shutil.rmtree(self.children, ignore_errors=True)

    def pytest_configure(self, config: pytest.Config) -> None:
        """Refuses a run whose tests other processes run, which are not heard."""
        if config.getoption("dist", "no") != "no":
            message = "A run over several processes is not recorded. Add `-n 0`."
            raise pytest.UsageError(message)

    @contextmanager
    def _in_hand(self, path: Path) -> Generator[str | None]:
        """Credits what the block uses to the test module at `path`, where it is one."""
        before = self.uses.test
        named = self.uses.path(path)
        self.uses.test = named if named is not None and is_test(named) else None
        try:
            yield self.uses.test
        finally:
            self.uses.test = before

    @pytest.hookimpl(wrapper=True)
    def pytest_make_collect_report(
        self, collector: pytest.Collector
    ) -> Generator[None, pytest.CollectReport, pytest.CollectReport]:
        """Credits the loading of a test module to it, and keeps each test that it holds."""
        with self._in_hand(collector.path) as test:
            report = yield
        if test is not None:
            found = {node.nodeid for node in report.result or () if isinstance(node, pytest.Item)}
            self.collected[test] |= found
        return report

    @pytest.hookimpl(wrapper=True, tryfirst=True)
    def pytest_runtest_protocol(self, item: pytest.Item) -> Generator[None, object, object]:
        """Credits a test, with its fixtures, to its module.

        A process whose id the recorder learned as an earlier test started it,
        and that lives on as this one begins, as a pool that a fixture keeps
        does, may work for it unheard: the test is then one that starts a
        program.
        """
        kept = self.uses.lives()
        with self._in_hand(item.path) as test:
            result = yield
        if test is not None:
            self.ran[test].add(item.nodeid)
            if kept:
                self.uses.starters.add(("test", test))
        return result

    # The two types in quotes are names of pytest's only from a later release than 8.0.
    @pytest.hookimpl(wrapper=True)
    def pytest_fixture_setup(
        self, fixturedef: "pytest.FixtureDef[object]"
    ) -> Generator[None, object, object]:
        """Credits a fixture that outlives a module to every test: the next ones find it made."""
        before = self.uses.shared
        self.uses.shared = fixturedef.scope in {"session", "package"}
        try:
            return (yield)
        finally:
            self.uses.shared = before

    def pytest_runtest_logreport(self, report: pytest.TestReport) -> None:
        """Keeps whether each test of the module in hand passed."""
        test = self.uses.test
        if test is None:
            return
        if hasattr(report, "wasxfail") or (report.passed and report.when == "call"):
            self.passed.add(test)
        elif not report.passed and not report.skipped:
            self.failed.add(test)

    @pytest.hookimpl(wrapper=True, tryfirst=True)
    def pytest_runtestloop(self) -> Generator[None, object, object]:
        """Hears nothing once the last test has run: what a report reads is no test's."""
        try:
            return (yield)
        finally:
            self.stop()

    def pytest_unconfigure(self) -> None:
        """Hears nothing once pytest is done, where no test ran."""
        self.stop()

    @pytest.hookimpl(trylast=True)
    def pytest_sessionfinish(self, session: pytest.Session, exitstatus: int) -> None:
        """Writes the recording, where the run came to its end."""
        ended = exitstatus in {pytest.ExitCode.OK, pytest.ExitCode.TESTS_FAILED}
        if not ended or session.shouldfail or session.shouldstop:
            self.said.append("Nothing is recorded, since the run did not come to its end.")
            return
        if self.uses.fault is not None:
            self.said.append(f"Nothing is recorded, since the recorder failed: {self.uses.fault}")
            return
        self.uses.fold()
        tests = self.tests()
        # Git is asked once a run which modules of the repository were loaded early.
        early = recording.loaded_before(self.checkout, self.uses)
        self.target.parent.mkdir(parents=True, exist_ok=True)
        beside = self.target.with_name(f"{self.target.name}.part")
        with beside.open("w", encoding="utf-8", newline="\n") as file:
            file.writelines(recording.lines(self.checkout, self.uses, tests, early))
        beside.replace(self.target)
        self._say(tests, early)

    def tests(self) -> set[str]:
        """Returns the test modules that the recording speaks for.

        Each ran whole: every test that it holds ran, one passed at least, and
        none failed. What another would have used is not known.
        """
        return {
            test for test in self.passed - self.failed if self.collected[test] <= self.ran[test]
        }

    def _say(self, tests: set[str], early: frozenset[str]) -> None:
        self.said.append(f"Test modules recorded in `{self.target}`: {len(tests)}.")
        left = sorted(self.collected.keys() - tests)
        if left:
            self.said.append(
                "Left out, since they did not run whole, or a test failed, or none passed, so "
                f"that every change but an empty one owes them: {_named(left)}."
            )
        if early:
            self.said.append(
                "What a module of the repository used as it was loaded, before the recorder heard "
                "its interpreter, is not recorded, so every change owes every test: "
                f"{_named(sorted(early))}. "
                "A plugin that a conftest names in `pytest_plugins` is loaded after it starts."
            )
        starters = sorted(path or "the run" for kind, path in self.uses.starters if kind != "test")
        if starters:
            self.said.append(
                "These count as having used every file, since each, or a child that it ran, "
                "started or tried to start a program or a process that is not heard, or used a "
                "relative path while the system did not name the current folder, so every change "
                f"owes each test that reaches one of them: {_named(starters)}."
            )

    def pytest_terminal_summary(self, terminalreporter: "pytest.TerminalReporter") -> None:
        """Says what was recorded, and what every change owes all the same."""
        terminalreporter.section("ordy")
        for line in self.said:
            terminalreporter.line(line)


def _named(paths: list[str]) -> str:
    """Returns the first paths of a list, and how many more there are."""
    more = len(paths) - NAMED
    return ", ".join(paths[:NAMED]) + (f", and {more} more" if more > 0 else "")


def is_test(path: str) -> bool:
    """Says whether `path` is a test module, by the two names that `ordy` takes for one."""
    name = path.rpartition("/")[2]
    return name.endswith(".py") and (name.startswith("test_") or name.endswith("_test.py"))
