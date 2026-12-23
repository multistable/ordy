# SPDX-License-Identifier: MIT OR Apache-2.0
"""The selection: a plugin of pytest that runs, of what it collects, the tests that a decision owes.

pytest finds it in every run of an environment that holds the package, by its
entry point, `ordy`, and it does nothing until `--ordy-decision=<file>` names
a decision's record, as `ordy impact --out` writes one. Where the decision is
narrowed, says which tests it chose among and is of the checkout as it
stands, each test file that it chose among and does not owe is not collected;
otherwise every test runs, and the run says why.
"""

import hashlib
import os
from collections.abc import Mapping, Sequence
from pathlib import Path
from typing import TYPE_CHECKING, Final, Protocol, TypedDict, cast

import pytest

from ordy import checkout
from ordy.uses import beneath

if TYPE_CHECKING:
    from ordy.native import Decision

OPTION: Final = "--ordy-decision"
"""The option that names the decision's record, without which the plugin does nothing."""

KEY: Final = "ordy_selection"
"""The key under which the run's controller hands a worker what to leave out, and is told back."""

NAMED: Final = 10
"""The most paths that a line of the run's end names."""

AGAIN: Final = "Run `ordy impact --out` again."
"""What to do where the decision is not of the checkout as it stands, or does not say enough."""

UNREAD: Final = "Name the `decision.json` that `ordy impact --out` wrote."
"""What to do where the option names no decision's record."""


def pytest_addoption(parser: pytest.Parser) -> None:
    """Adds the option that names the decision's record."""
    parser.getgroup("ordy").addoption(
        OPTION,
        metavar="FILE",
        help=(
            "leave out each test file that the decision in FILE, as `ordy impact --out` "
            "writes it, chose among and does not owe; in one word"
        ),
    )


@pytest.hookimpl(tryfirst=True)
def pytest_load_initial_conftests(early_config: pytest.Config, args: list[str]) -> None:
    """Refuses the option and its file as two words, before pytest loads the first conftest."""
    named = early_config.known_args_namespace.ordy_decision
    if named is not None and OPTION in args:
        # Pytest looks for its configuration before it loads a plugin, and takes
        # a word that it does not know for a path of tests, where a file is there.
        message = (
            f"Write `{OPTION}={named}`, one word: pytest takes the file for a path of tests "
            "where it stands alone, and may then read another configuration."
        )
        raise pytest.UsageError(message)


def pytest_configure(config: pytest.Config) -> None:
    """Decides once what the run leaves out, or takes it from the controller of pytest-xdist."""
    named: str | None = config.getoption("ordy_decision")
    if named is None:
        return
    given: Mapping[str, object] | None = getattr(config, "workerinput", None)
    if given is not None:
        # A worker never reads the decision, so that every worker collects what
        # the controller decided, even where the file changes as the run goes.
        handed = cast("Handed | None", given.get(KEY))
        if handed is not None:
            narrowing = Narrowing(handed["top"], frozenset(handed["out"]))
            config.pluginmanager.register(narrowing, "ordy-narrowing")
        return
    decided = decide(config.invocation_params.dir, named)
    narrowing = decided.narrowing() if isinstance(decided, Decided) else None
    selection = Selection(named, decided, narrowing)
    config.pluginmanager.register(selection, "ordy-selection")
    if narrowing is not None:
        config.pluginmanager.register(narrowing, "ordy-narrowing")


class Handed(TypedDict):
    """What the controller hands each worker: the top, and the files left out from it."""

    top: str
    out: list[str]


class Told(TypedDict):
    """What a process collected under the decision.

    The files that it left out beneath the paths that pytest collects from,
    the tests deselected, the test files collected, and those of them that the
    decision would leave out and a conftest or another plugin kept, each by
    its path from the top.
    """

    left: int
    deselected: int
    collected: list[str]
    kept: list[str]


class Node(Protocol):
    """A worker of pytest-xdist, as its controller starts it."""

    workerinput: dict[str, object]


class Narrowing:
    """What a narrowed decision leaves out: each test file that it chose among and does not owe."""

    def __init__(self, top: str, out: frozenset[str]) -> None:
        """Leaves out each file of `out`, each by its path from `top`."""
        self.top = top
        self.out = out
        self.session: pytest.Session | None = None
        self.left: set[str] = set()
        self.deselected = 0
        self.collected: set[str] = set()
        self.kept: set[str] = set()

    def pytest_sessionstart(self, session: pytest.Session) -> None:
        """Keeps the session, which knows the paths that it collects from once it has read them."""
        self.session = session

    # The last to answer, so that a conftest that keeps or leaves out a file wins.
    @pytest.hookimpl(trylast=True)
    def pytest_ignore_collect(self, collection_path: Path) -> bool | None:
        """Leaves out a file that the decision chose among and does not owe; a folder never."""
        path = beneath(self.top, str(collection_path))
        if path is None or path not in self.out:
            return None
        # Pytest asks of each entry of the folders on its way to a path that it
        # collects from, and a file beside that way is none of the run's. It
        # alone reads its arguments: to read a name of `--pyargs` is to import
        # the packages above it.
        session = self.session
        if session is not None and any(map(session.isinitpath, collection_path.parents)):
            self.left.add(path)
        return True

    def pytest_collection_finish(self, session: pytest.Session) -> None:
        """Keeps the test files that this process collected, each by its path from the top."""
        for item in session.items:
            found = beneath(self.top, str(item.path))
            if found is None:
                continue
            self.collected.add(found)
            # Pytest asks nobody of a file that is itself a path that it collects
            # from, and of any other it asks this plugin last: so another answered
            # for it.
            if found in self.out and not session.isinitpath(item.path):
                self.kept.add(found)

    def pytest_deselected(self, items: Sequence[pytest.Item]) -> None:
        """Counts the tests that an option, as `-k` or `-m`, or a plugin deselected."""
        self.deselected += len(items)

    def told(self) -> Told:
        """Returns what this process left out, deselected and collected."""
        return {
            "left": len(self.left),
            "deselected": self.deselected,
            "collected": sorted(self.collected),
            "kept": sorted(self.kept),
        }

    def pytest_sessionfinish(self, session: pytest.Session) -> None:
        """Tells the controller of pytest-xdist, in a worker, what `told` returns."""
        output: dict[str, object] | None = getattr(session.config, "workeroutput", None)
        if output is not None:
            output[KEY] = self.told()


class Decided:
    """A narrowed decision of the checkout as it stands: the files that it owes and chose among."""

    def __init__(self, top: str, owed: frozenset[str], suite: frozenset[str]) -> None:
        """Holds the files of `owed` and of `suite`, each by its path from `top`."""
        self.top = top
        self.owed = owed
        self.suite = suite

    def narrowing(self) -> Narrowing:
        """Returns what the decision leaves out of a run."""
        return Narrowing(self.top, self.suite - self.owed)


class Selection:
    """The run's selection, in the controller or the one process: what it leaves out, and why."""

    def __init__(self, named: str, decided: "Decided | str", narrowing: Narrowing | None) -> None:
        """Leaves out what `decided` does not owe, or nothing, where `decided` says why.

        `narrowing` is what this process leaves out, where it narrows.
        """
        self.named = named
        self.decided = decided
        self.narrowing = narrowing
        self.told: list[Told | None] = []
        self.said: list[str] = []

    @pytest.hookimpl(optionalhook=True)
    def pytest_configure_node(self, node: Node) -> None:
        """Hands a worker of pytest-xdist what the run leaves out."""
        narrowing = self.narrowing
        if narrowing is not None:
            handed: Handed = {"top": narrowing.top, "out": sorted(narrowing.out)}
            node.workerinput[KEY] = handed

    @pytest.hookimpl(optionalhook=True)
    def pytest_testnodedown(self, node: Node) -> None:
        """Keeps what a worker of pytest-xdist told, or nothing where it told nothing."""
        output: dict[str, object] = getattr(node, "workeroutput", {})
        self.told.append(cast("Told | None", output.get(KEY)))

    def _all(self) -> list[Told | None]:
        """Returns what each process told: this one's, where it narrows, then each worker's."""
        return ([self.narrowing.told()] if self.narrowing is not None else []) + self.told

    def pytest_sessionfinish(self, session: pytest.Session, exitstatus: int) -> None:
        """Says what the run left out; one with no test exits 0 where `_emptied` allows it."""
        if not isinstance(self.decided, Decided):
            self.said.append(f"Every test runs, since {self.decided}")
            return
        owed, suite = self.decided.owed, self.decided.suite
        # Each test file by the path of the item, which pytest knows wherever
        # the run is rooted: never by the test's id.
        told = [one for one in self._all() if one is not None]
        collected = {path for one in told for path in one["collected"]}
        kept = {path for one in told for path in one["kept"]}
        ran, left = len(collected & owed), len(suite - owed - collected)
        self.said.append(f"Test files collected that the decision `{self.named}` owes: {ran}.")
        self.said.append(f"Test files that it chose among and does not owe, not collected: {left}.")
        if kept:
            self.said.append(
                "Test files that it chose among and does not owe, collected since your conftest, "
                f"or another plugin, told pytest to: {len(kept)}."
            )
        self.said.append(f"Test files collected that it says nothing of: {len(collected - suite)}.")
        outside = sorted(owed - collected)
        if outside:
            self.said.append(
                f"Test files that it owes and this run does not collect: {_named(outside)}."
            )
        if exitstatus == pytest.ExitCode.NO_TESTS_COLLECTED and self._emptied():
            session.exitstatus = pytest.ExitCode.OK
            # An owed file may yield no test, or stand outside what the run is given.
            why = (
                "No file that the decision owes gave this run a test"
                if outside
                else "The decision owes no test of this run"
            )
            self.said.append(
                f"{why}, so the run exits 0, where pytest exits 5 for a run with no test."
            )

    def _emptied(self) -> bool:
        """Returns whether a process left out a file of the run, and none deselected a test.

        A file of the run lies beneath a path that pytest collects from. A
        worker that told nothing, as one that crashed, may have deselected.
        """
        told = self._all()
        held = [one for one in told if one is not None]
        if len(held) < len(told):
            return False
        return any(one["left"] for one in held) and not any(one["deselected"] for one in held)

    def pytest_terminal_summary(self, terminalreporter: "pytest.TerminalReporter") -> None:
        """Says what the decision left out of the run, or why it left nothing out."""
        terminalreporter.section("ordy")
        for line in self.said:
            terminalreporter.line(line)


def decide(here: Path, named: str) -> "Decided | str":
    """Returns the decision at `named` from `here`, of the checkout as it stands, or why not."""
    # Opened as written, so that the system says whether it can be read: a
    # `Path` would drop a last `.`, which the system refuses.
    file = os.path.join(here, named)  # noqa: PTH118
    decision = _read(file, named)
    if isinstance(decision, str):
        return decision
    narrowed = _narrowed(decision)
    if isinstance(narrowed, str):
        return narrowed
    try:
        head = checkout.head(str(here))
        # The decision's own files are where the path leads, each link followed,
        # however the option writes it.
        real = Path(os.path.realpath(file))
        own = {beneath(head.top, str(path)) for path in (real, real.with_name("tests.txt"))}
        moved = _moved(head, decision, own)
    except checkout.CheckoutError as error:
        return f"the decision cannot be held to the checkout: {error}"
    if isinstance(moved, str):
        return moved
    if moved:
        more = f" and {len(moved) - 1} more paths" if len(moved) > 1 else ""
        return f"the checkout has moved since the decision, at `{moved[0]}`{more}. {AGAIN}"
    owed, suite = narrowed
    return Decided(head.top, frozenset(owed), frozenset(suite))


def _read(file: str, named: str) -> "Decision | str":
    """Returns the decision that `file` holds, read by the one reader of its format, or why not."""
    try:
        # The path as written, which a `Path` would change by dropping a last `.`.
        with open(file, encoding="utf-8") as opened:  # noqa: PTH123
            line = opened.read()
    except OSError as error:
        return f"the decision `{named}` cannot be read: {error.strerror}. {UNREAD}"
    except UnicodeDecodeError:
        return f"the decision `{named}` is not UTF-8. {UNREAD}"
    # The extension module is loaded here, at its first need: never in a run
    # that is not given the option.
    from ordy import native  # noqa: PLC0415

    try:
        return native.decision(line)
    except ValueError as error:
        return f"the decision `{named}` is not read: {error}"


def _narrowed(decision: "Decision") -> tuple[list[str], list[str]] | str:
    """Returns the files that a decision owes and those that it chose among, or why it says less."""
    tests, suite = decision.tests, decision.suite
    if tests is None:
        grounds = "; ".join(_ground(by, paths) for by, paths in decision.grounds)
        return f"the decision owes every test: {grounds}."
    if suite is None:
        return f"the decision does not say which tests it chose among. {AGAIN}"
    if decision.working and decision.digests is None:
        return (
            "the decision is of a working tree, and states no digest of its files, so a tree "
            f"that has moved since is not told from it. {AGAIN}"
        )
    return tests, suite


def _moved(head: checkout.Head, decision: "Decision", own: set[str | None]) -> "list[str] | str":
    """Returns each path at which the checkout is not what the decision decided, in their order.

    A decision of a commit is of the commit checked out, with no file that
    differs from it but the decision's own; a decision of a working tree is of
    the paths that differ from its base now, each with the bytes it read, or
    with that text at the line ends of another checkout.
    Where the commit is another, returns why.
    """
    if not decision.working:
        if decision.commit != head.commit:
            return (
                f"the decision is of the commit `{decision.commit[:12]}`, and the checkout is "
                f"at `{head.commit[:12]}`. {AGAIN}"
            )
        return [path for path in head.moved(head.commit) if path not in own]
    changed = set(decision.changed)
    digests = decision.digests or {}
    differ = {path for path in head.moved(decision.base) if path not in own | changed}
    differ |= {path for path in changed if digests.get(path) not in _digests(head.top, path)}
    return sorted(differ)


def _digests(top: str, path: str) -> set[bytes | None]:
    """Returns the SHA-256 of the bytes at `path`, in each spelling of their line ends.

    The bytes are read through a link that stays inside `top`. Git writes the
    line ends of a text anew as it checks it out, where it is told to, so that
    one text stands with LF in one checkout and with CRLF in another: of a
    text, the digests are those of its bytes, of these with each CRLF as LF,
    and of those with each LF as CRLF. A file that git holds as binary, with a
    zero byte among its first 8,000, has the one of its bytes. A path at which
    nothing is read, as a removed file, a link that leads outside `top` or a
    loop of links, has none, as a decision's record says.
    """
    try:
        real = Path(top, path).resolve(strict=True)
    except (OSError, RuntimeError):
        # Python before 3.13 raises `RuntimeError` for a loop of links.
        return {None}
    if not real.is_relative_to(top) or not real.is_file():
        return {None}
    try:
        held = real.read_bytes()
    except OSError:
        return {None}
    lf = held.replace(b"\r\n", b"\n")
    spelled = {held} if b"\0" in lf[:8000] else {held, lf, lf.replace(b"\n", b"\r\n")}
    return {hashlib.sha256(each).digest() for each in spelled}


def _ground(by: str, paths: list[str]) -> str:
    """Returns a ground's word, with the first path that it is about and how many more."""
    if not paths:
        return f"`{by}`"
    more = f", and {len(paths) - 1} more" if len(paths) > 1 else ""
    return f"`{by}` at `{paths[0]}`{more}"


def _named(paths: list[str]) -> str:
    """Returns the first paths of a list, and how many more there are."""
    more = len(paths) - NAMED
    return ", ".join(paths[:NAMED]) + (f", and {more} more" if more > 0 else "")
