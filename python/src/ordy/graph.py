# SPDX-License-Identifier: MIT OR Apache-2.0
"""A frozen graph of a repository's files, read-only, from the snapshot that the program writes.

The package builds no graph: `Graph.open` asks the program `ordy`, of the
package's own version, to profile the folder and write the graph's snapshot
to a file of the package's own, then reads that file whole and lets it go.
Nothing that the package gives changes the graph.
"""

import json
import os
import shutil
import subprocess
import sysconfig
import tempfile
from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path
from typing import Final, Self

from ordy import native
from ordy.refused import Refused
from ordy.version import VERSION, spelled

PROGRAM: Final = "ordy"
"""The name of the program that writes the graph, as its distribution installs it."""


def program() -> str:
    """Returns the program `ordy` that the package runs.

    It is the one that this environment's distribution `ordy` installed,
    in the folder of the environment's scripts, and else the first on
    `PATH`. Either is held to the package's version by what it answers.

    Raises:
        Refused: `no_program`, where neither holds one.

    """
    folders = [sysconfig.get_path("scripts"), os.environ.get("PATH", "")]
    found = shutil.which(PROGRAM, path=os.pathsep.join(folders))
    if found is None:
        raise Refused.no_program()
    return found


def answered(printed: str, status: int, said: str) -> Mapping[str, object]:
    """Returns the answer that the program printed: its one line of JSON, an object.

    Raises:
        Refused: `no_answer`, where what it printed is no such line, with
            `status`, how it exited, and `said`, the last line of its error
            stream.

    """
    try:
        line: object = json.loads(printed)
    except ValueError:
        line = None
    if not isinstance(line, dict):
        raise Refused.no_answer(status, said)
    return line  # pyright: ignore[reportUnknownVariableType]


def revision(result: Mapping[str, object]) -> str | None:
    """Returns the id of the revision that `result`, a profile, was read at; none for the files."""
    read = result.get("revision")
    fixed = read.get("fixed") if isinstance(read, Mapping) else None  # pyright: ignore[reportUnknownMemberType, reportUnknownVariableType]
    found = fixed.get("id") if isinstance(fixed, Mapping) else None  # pyright: ignore[reportUnknownMemberType, reportUnknownVariableType]
    return found if isinstance(found, str) else None


@dataclass(frozen=True, slots=True)
class Graph:
    """A frozen graph of a repository's files, read-only.

    It is the graph of the files as they stood, or at a revision, when it
    was opened, and it never changes: no attribute may be set, and no
    method changes it. Open it again to read the files as they stand now.
    """

    frozen: native.Graph
    """The graph, as the extension module holds it."""

    revision: str | None
    """The id of the revision whose files were read, or `None` for the files as they stood."""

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
        ordy = program()
        with tempfile.TemporaryDirectory(prefix="ordy-graph-") as room:
            file = Path(room) / "snapshot"
            revision_words = [] if at is None else ["--at", at]
            words = [ordy, "profile", os.fspath(folder), *revision_words, "--snapshot", str(file)]
            # The words are the program found above and the caller's own folder and revision.
            ran = subprocess.run(words, capture_output=True, check=False, encoding="utf-8")  # noqa: S603
            said = ran.stderr.strip().rpartition("\n")[2]
            line = answered(ran.stdout, ran.returncode, said)
            if line.get("ok") is not True:
                raise Refused.of(line)
            result = line.get("result")
            if not isinstance(result, Mapping):
                raise Refused.no_answer(ran.returncode, said)
            producer = str(result.get("producer", ""))  # pyright: ignore[reportUnknownMemberType, reportUnknownArgumentType]
            if spelled(producer.removeprefix(f"{PROGRAM} ")) != VERSION:
                raise Refused.other_version(producer)
            try:
                frozen = native.graph(file)
            except ValueError as error:
                why, message = error.args
                raise Refused.invalid_snapshot(str(why), str(message)) from error
        return cls(frozen, revision(result))  # pyright: ignore[reportUnknownArgumentType]

    def files(self) -> tuple[str, ...]:
        """Returns the paths of the graph's files, from the repository's top, in their order."""
        return tuple(self.frozen.files())
