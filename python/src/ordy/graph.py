# SPDX-License-Identifier: MIT OR Apache-2.0
"""A frozen graph of a repository's files, read-only, from the snapshot that the program writes.

The package builds no graph: `Graph.open` asks the program `ordy`, of the
package's own version, to profile the folder and write the graph's snapshot
to a file of the package's own, then reads that file whole and lets it go.
Nothing that the package gives changes the graph, which the extension module
asks each question that the package is asked. That module is loaded at the
first graph opened, and not as this one is imported.
"""

import json
import os
import subprocess
import tempfile
from collections.abc import Mapping
from dataclasses import dataclass
from importlib import metadata
from pathlib import Path
from typing import TYPE_CHECKING, Final, Self, cast

from ordy.questions import Chain, Set, refused
from ordy.refused import Refused, fields
from ordy.version import VERSION, spelled

if TYPE_CHECKING:
    from ordy import native

PROGRAM: Final = "ordy"
"""The name of the program that writes the graph, and of the distribution that installs it."""

SCRIPT: Final = f"{PROGRAM}.exe" if os.name == "nt" else PROGRAM
"""The name of the program's file, as its distribution installs it on this system."""

CACHE: Final = "ORDY_CACHE_DIR"
"""The variable that names the folder that the program keeps its graphs in."""


def program() -> str:
    """Returns the program `ordy` that the package runs, by its whole path.

    It is the file that the distribution `ordy` installed, as the
    distribution's own record names it, found from the folder that holds
    the distribution, wherever it was installed: never one that a search
    finds, in the current folder or on `PATH`. It is held to the package's
    version by what it answers.

    Raises:
        Refused: `no_program`, where no distribution `ordy` is installed, or
            its record names no such file that the user may run.

    """
    try:
        installed = metadata.distribution(PROGRAM)
    except metadata.PackageNotFoundError:
        raise Refused.no_program() from None
    for listed in installed.files or ():
        if listed.name == SCRIPT:
            found = Path(str(installed.locate_file(listed))).resolve()
            if found.is_file() and os.access(found, os.X_OK):
                return str(found)
    raise Refused.no_program()


def answered(printed: str, status: int, said: str) -> Mapping[str, object]:
    """Returns the answer that the program printed: its one line of JSON, an object.

    Raises:
        Refused: `no_answer`, where what it printed is no such line, with
            `status`, how it exited, and `said`, the last line of its error
            stream.

    """
    try:
        line = fields(json.loads(printed))
    except ValueError:
        line = None
    if line is None:
        raise Refused.no_answer(status, said)
    return line


def revision(result: Mapping[str, object]) -> str | None:
    """Returns the id of the revision that `result`, a profile, was read at; none for the files."""
    read = fields(result.get("revision")) or {}
    fixed = fields(read.get("fixed")) or {}
    found = fixed.get("id")
    return found if isinstance(found, str) else None


@dataclass(frozen=True, slots=True)
class UnresolvedCall:
    """A call that loads a module whose name its file does not work out, as the profile names it."""

    path: str
    """The path of the file that writes the call, from the repository's top."""

    line: int
    """The line that the call starts on."""

    called: str
    """What is called, as written."""

    tests: int
    """How many tests reach the file: owed by each change that leaves it alone, but an empty one."""


@dataclass(frozen=True, slots=True)
class Unresolved:
    """The calls whose names their files do not work out, as the profile lists them."""

    total: int
    """How many such calls the graph holds."""

    calls: tuple[UnresolvedCall, ...]
    """The first 100 at most, by path, then line, then what is called, as the profile lists them."""


def read_digest(result: Mapping[str, object]) -> str | None:
    """Returns the digest of the graph that `result`, a profile, counts; none where it has none."""
    found = result.get("digest")
    return found if isinstance(found, str) else None


def read_unresolved(result: Mapping[str, object]) -> Unresolved | None:
    """Returns the calls that `result`, a profile, lists as not worked out.

    None where it lists none as its format writes them.
    """
    listed = fields(result.get("unresolved")) or {}
    total, calls = listed.get("total"), listed.get("calls")
    if not isinstance(total, int) or not isinstance(calls, list):
        return None
    read: list[UnresolvedCall] = []
    for each in cast("list[object]", calls):
        call = fields(each) or {}
        path, line = call.get("path"), call.get("line")
        called, tests = call.get("called"), call.get("tests")
        if not (
            isinstance(path, str)
            and isinstance(line, int)
            and isinstance(called, str)
            and isinstance(tests, int)
        ):
            return None
        read.append(UnresolvedCall(path, line, called, tests))
    return Unresolved(total, tuple(read))


def profiled(
    folder: str | os.PathLike[str],
    at: str | None = None,
    cache: str | os.PathLike[str] | None = None,
) -> "tuple[native.Graph, Mapping[str, object]]":
    """Returns the graph of the files of the repository at `folder`, and the profile of them.

    The program profiles `folder`, at `at` where it is given, and writes the
    graph's snapshot to a file of the call's own, which is read whole and
    removed before this returns. A profile that gives no digest, or no list
    of the calls not worked out, is no answer. Where `cache` is given, it is the folder
    that the program keeps its graphs in for this run, as `ORDY_CACHE_DIR`
    names one; else the program's own.

    Raises:
        Refused: the program's refusal, with its reason, as `no_repository`
            or `no_such_revision`; or `no_program`, `no_answer`,
            `other_version` or `invalid_snapshot`, the package's own.

    """
    ordy = program()
    environment = None if cache is None else {**os.environ, CACHE: os.fspath(cache)}
    with tempfile.TemporaryDirectory(prefix="ordy-graph-") as room:
        file = Path(room) / "snapshot"
        revision_words = [] if at is None else ["--at", at]
        words = [ordy, "profile", os.fspath(folder), *revision_words, "--snapshot", str(file)]
        # The words are the program found above and the caller's own folder and revision.
        ran = subprocess.run(  # noqa: S603
            words,
            capture_output=True,
            check=False,
            encoding="utf-8",
            errors="replace",
            env=environment,
        )
        said = ran.stderr.strip().rpartition("\n")[2]
        line = answered(ran.stdout, ran.returncode, said)
        if line.get("ok") is not True:
            raise Refused.of(line, status=ran.returncode, said=said)
        result = fields(line.get("result"))
        if result is None:
            raise Refused.no_answer(ran.returncode, said)
        producer = str(result.get("producer", ""))
        if spelled(producer.removeprefix(f"{PROGRAM} ")) != VERSION:
            raise Refused.other_version(producer)
        if read_digest(result) is None or read_unresolved(result) is None:
            raise Refused.no_answer(ran.returncode, said)
        # The extension module's loader, imported at the first graph opened.
        from ordy import native  # noqa: PLC0415

        try:
            frozen = native.graph(file)
        except ValueError as error:
            why, message = error.args
            raise Refused.invalid_snapshot(str(why), str(message)) from error
        except OSError:
            raise Refused.no_answer(ran.returncode, said) from None
    return frozen, result


@dataclass(frozen=True, slots=True)
class Graph:
    """A frozen graph of a repository's files, read-only.

    It is the graph of the files as they stood, or at a revision, when it
    was opened, and it never changes: no attribute may be set, no method
    changes it, and a copy of it is itself. Open it again to read the files
    as they stand now.
    """

    frozen: "native.Graph"
    """The graph, as the extension module holds it."""

    revision: str | None
    """The id of the revision whose files were read, or `None` for the files as they stood."""

    digest: str
    """The graph's digest, as `ordy profile` gives it: one exactly where two graphs are one."""

    _unresolved: Unresolved
    """The calls whose names their files do not work out, which `unresolved` returns."""

    @classmethod
    def open(cls, folder: str | os.PathLike[str] = ".", *, at: str | None = None) -> Self:
        """Returns the graph of the files of the repository at `folder`, as they stand or at `at`.

        `folder` is the top of a repository's working tree, the current
        folder by default, as `ordy profile` reads it; `at` names a revision
        of its history, as git names one, read with no checkout.

        Raises:
            Refused: the program's refusal, with its reason, as `no_repository`
                or `no_such_revision`; or `no_program`, `no_answer`,
                `other_version` or `invalid_snapshot`, the package's own.

        """
        frozen, result = profiled(folder, at)
        # `profiled` refuses a profile that gives either as no answer.
        found = cast("str", read_digest(result))
        listed = cast("Unresolved", read_unresolved(result))
        return cls(frozen, revision(result), found, listed)

    def unresolved(self) -> Unresolved:
        """Returns the calls whose names their files do not work out, as the profile lists them.

        Each is a call that loads a module by a name that its file does not
        work out, with how many tests reach the file, which every change
        that leaves the file alone, but an empty one, owes. The list names
        the first 100 at most, in the order of their paths, then of their
        lines, then of what is called, and says how many there are.
        """
        return self._unresolved

    def __copy__(self) -> Self:
        """Returns the graph itself, which never changes."""
        return self

    def __deepcopy__(self, memo: dict[int, object]) -> Self:
        """Returns the graph itself, which never changes, whatever `memo` holds."""
        return self

    def files(self, module: str | None = None) -> tuple[str, ...]:
        """Returns the paths of the graph's files, from the repository's top, in their order.

        Where `module` is given, a dotted name, they are the files whose
        module name it is: several where several files bear it, and none
        where no file does, as for a package with no `__init__.py`.
        """
        return tuple(self.frozen.files() if module is None else self.frozen.files_of(module))

    def unnamed(self) -> tuple[str, ...]:
        """Returns the paths of the files that have no module name, in their order.

        No import statement names such a file, as one in a folder
        `my-scripts`, or one that stands under no root.
        """
        return tuple(self.frozen.unnamed())

    def select(self, selector: str) -> Set:
        """Returns the set that `selector` names, each file and package with how surely.

        `selector` is written as `docs/spec/selector.md` states, its
        relative paths read from the repository's top; it is answered as
        `ordy query` answers it.

        Raises:
            Refused: `invalid_selector`; `holds_units`, for one that holds a
                unit; `holds_missing`, for one that holds missing names; or
                `names_nothing`, with the selectors nearest to it in
                `nearest`.

        """
        try:
            return Set.read(self.frozen.select(selector))
        except ValueError as error:
            raise refused(error) from None

    # Each is a part of the question, as the command takes it.
    def why(  # noqa: PLR0913
        self,
        start: str,
        end: str,
        *,
        when: str | None = None,
        avoiding: str | None = None,
        only: str | None = None,
        exclude: str | None = None,
    ) -> Chain:
        """Returns the witness that the set `start` reaches the set `end`, as `ordy why` answers.

        Each set is a selector, as `select` takes one. `when` is the point
        that edges are followed up to, `at-import`, `loaded` or `mentioned`,
        the last where it is not given; `avoiding` a set that no route
        steps on; and `only` and `exclude` narrow `end`. Where no route joins
        the two, the answer's `witness` is `None`.

        Raises:
            Refused: `invalid_point`, or as `select` raises it.

        """
        try:
            read = self.frozen.why(
                start, end, when=when, avoiding=avoiding, only=only, exclude=exclude
            )
        except ValueError as error:
            raise refused(error) from None
        return Chain.read(read)

    def reach(
        self,
        start: str,
        *,
        when: str | None = None,
        avoiding: str | None = None,
        only: str | None = None,
        exclude: str | None = None,
    ) -> Set:
        """Returns what the set `start` reaches, itself among it, as `ordy reach` answers.

        The keywords are those of `why`; `only` and `exclude` narrow the
        answer.

        Raises:
            Refused: as `why` raises it.

        """
        try:
            read = self.frozen.reach(
                start, when=when, avoiding=avoiding, only=only, exclude=exclude
            )
        except ValueError as error:
            raise refused(error) from None
        return Set.read(read)

    def dependents(
        self,
        end: str,
        *,
        when: str | None = None,
        avoiding: str | None = None,
        only: str | None = None,
        exclude: str | None = None,
    ) -> Set:
        """Returns what reaches the set `end`, itself among it, as `ordy dependents` answers.

        The keywords are those of `why`; `only` and `exclude` narrow the
        answer.

        Raises:
            Refused: as `why` raises it.

        """
        try:
            read = self.frozen.dependents(
                end, when=when, avoiding=avoiding, only=only, exclude=exclude
            )
        except ValueError as error:
            raise refused(error) from None
        return Set.read(read)
