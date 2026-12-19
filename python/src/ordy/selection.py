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
import importlib.util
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
            narrowing = Narrowing(handed["top"], frozenset(handed["out"]), handed["within"])
            config.pluginmanager.register(narrowing, "ordy-narrowing")
        return
    decided = decide(config.invocation_params.dir, named)
    within = _within(config)
    narrowing = decided.narrowing(within) if isinstance(decided, Decided) else None
    selection = Selection(named, decided, narrowing)
    config.pluginmanager.register(selection, "ordy-selection")
    if narrowing is not None:
        config.pluginmanager.register(narrowing, "ordy-narrowing")


class Handed(TypedDict):
    """What the controller hands each worker: the top, the files left out from it, the arguments."""

    top: str
    out: list[str]
    within: list[str]


class Told(TypedDict):
    """What a process collected under the decision.

    The files that it left out beneath the run's arguments, the tests
    deselected, and the test files collected, each by its path from the top.
    """

    left: int
    deselected: int
    collected: list[str]


class Node(Protocol):
    """A worker of pytest-xdist, as its controller starts it."""

    workerinput: dict[str, object]


class Narrowing:
    """What a narrowed decision leaves out: each test file that it chose among and does not owe."""

    def __init__(self, top: str, out: frozenset[str], within: list[str]) -> None:
        """Leaves out each file of `out`, each by its path from `top`.

        `within` holds the paths that pytest collects from: a file left out
        counts only beneath one of them.
        """
        self.top = top
        self.out = out
        self.within = within
        self.left: set[str] = set()
        self.deselected = 0
        self.collected: set[str] = set()

    # The last to answer, so that a conftest that keeps or leaves out a file wins.
    @pytest.hookimpl(trylast=True)
    def pytest_ignore_collect(self, collection_path: Path) -> bool | None:
        """Leaves out a file that the decision chose among and does not owe; a folder never."""
        path = beneath(self.top, str(collection_path))
        if path is None or path not in self.out:
            return None
        # Pytest asks of each entry of the folders on its way to an argument,
        # and a file beside that way is none of the run's.
        if any(_under(str(collection_path), one) for one in self.within):
            self.left.add(path)
        return True

    def pytest_collection_finish(self, session: pytest.Session) -> None:
        """Keeps the test files that this process collected, each by its path from the top."""
        for item in session.items:
            found = beneath(self.top, str(item.path))
            if found is not None:
                self.collected.add(found)

    def pytest_deselected(self, items: Sequence[pytest.Item]) -> None:
        """Counts the tests that an option, as `-k` or `-m`, or a plugin deselected."""
        self.deselected += len(items)

    def told(self) -> Told:
        """Returns what this process left out, deselected and collected."""
        return {
            "left": len(self.left),
            "deselected": self.deselected,
            "collected": sorted(self.collected),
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

    def narrowing(self, within: list[str]) -> Narrowing:
        """Returns what the decision leaves out of a run that collects from the paths `within`."""
        return Narrowing(self.top, self.suite - self.owed, within)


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
            handed: Handed = {
                "top": narrowing.top,
                "out": sorted(narrowing.out),
                "within": narrowing.within,
            }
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
        """Says what the run left out; a run that its decision alone left with no test exits 0."""
        if not isinstance(self.decided, Decided):
            self.said.append(f"Every test runs, since {self.decided}")
            return
        owed, suite = self.decided.owed, self.decided.suite
        # Each test file by the path of the item, which pytest knows wherever
        # the run is rooted: never by the test's id.
        collected = {path for one in self._all() if one is not None for path in one["collected"]}
        ran, left = len(collected & owed), len(suite - owed - collected)
        self.said.append(f"Test files collected that the decision `{self.named}` owes: {ran}.")
        self.said.append(f"Test files that it chose among and does not owe, not collected: {left}.")
        self.said.append(f"Test files collected that it says nothing of: {len(collected - suite)}.")
        outside = sorted(owed - collected)
        if outside:
            self.said.append(
                f"Test files that it owes and this run does not collect: {_named(outside)}."
            )
        if exitstatus == pytest.ExitCode.NO_TESTS_COLLECTED and self._emptied():
            session.exitstatus = pytest.ExitCode.OK
            self.said.append(
                "The decision owes no test of this run, so the run exits 0, where pytest exits 5 "
                "for a run with no test."
            )

    def _emptied(self) -> bool:
        """Returns whether a process left out a file of the run, and none deselected a test.

        A file of the run lies beneath a path that the run was given, or
        anywhere in a run given none. A worker that told nothing, as one that
        crashed, may have deselected.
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
    the paths that differ from its base now, each with the bytes it read.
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
    differ |= {path for path in changed if _digest(head.top, path) != digests.get(path)}
    return sorted(differ)


def _within(config: pytest.Config) -> list[str]:
    """Returns the whole path of each argument that pytest collects from.

    They are those that the run was given, or else the `testpaths` of its
    configuration, or else the folder that it starts in, as pytest decides.
    """
    here = config.invocation_params.dir
    pyargs = bool(config.option.pyargs)
    return [_path(here, arg.partition("::")[0], pyargs=pyargs) for arg in config.args]


def _path(here: Path, arg: str, *, pyargs: bool) -> str:
    """Returns the whole path that an argument names, from `here`.

    Under `--pyargs`, a module that Python finds names its file, and a
    package its folder, as pytest's `--pyargs` finds them; any other
    argument is a path.
    """
    if pyargs:
        found = _module(arg)
        if found is not None:
            return found
    return os.path.normpath(here / arg)


def _module(name: str) -> str | None:
    """Returns the file of the module `name`, the folder of a package, or none where not found."""
    try:
        spec = importlib.util.find_spec(name)
    # A name that is a file's, of no module, or no module's name at all.
    except (AttributeError, ImportError, ValueError):
        return None
    if spec is None or spec.origin is None:
        return None
    return str(Path(spec.origin).parent) if spec.submodule_search_locations else spec.origin


def _under(path: str, folder: str) -> bool:
    """Says whether `path` is `folder`, or lies beneath it, each a whole path."""
    return Path(path).is_relative_to(folder)


def _digest(top: str, path: str) -> bytes | None:
    """Returns the SHA-256 of the bytes at `path`, read through a link that stays inside `top`.

    A path at which nothing is read, as a removed file, a link that leads
    outside `top` or a loop of links, has none, as a decision's record says.
    """
    try:
        real = Path(top, path).resolve(strict=True)
    except (OSError, RuntimeError):
        # Python before 3.13 raises `RuntimeError` for a loop of links.
        return None
    if not real.is_relative_to(top) or not real.is_file():
        return None
    try:
        held = real.read_bytes()
    except OSError:
        return None
    return hashlib.sha256(held).digest()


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
