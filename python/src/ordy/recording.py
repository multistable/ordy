# SPDX-License-Identifier: MIT OR Apache-2.0
"""A recording of a run, as the format `recording.v1` writes it for `ordy impact`."""

import json
from collections import defaultdict
from collections.abc import Iterator
from collections.abc import Set as AbstractSet
from typing import Final

from ordy.checkout import Checkout
from ordy.uses import RUN, Actor, Use, Uses
from ordy.version import VERSION

FORMAT_VERSION: Final = 1
"""The version of the format that these lines are in."""

EVERY: Final = "**"
"""The whole tree, as a recording writes it for an actor that listed every path at once."""


def lines(
    checkout: Checkout, uses: Uses, tests: AbstractSet[str], early: AbstractSet[str]
) -> Iterator[str]:
    """Returns the recording's lines: what was recorded and who acted, then each path and its uses.

    `tests` are the test modules that the recording speaks for. A use that
    another test made is left out with it, since `ordy impact` owes a test
    that a recording does not name on every change but an empty one. `early`
    are the modules of the repository loaded before the recorder started, as
    `loaded_before` gives them.
    """
    made = _spoken(checkout, uses, tests)
    _start(checkout, uses, tests, made, early)
    actors = sorted(
        {("test", test) for test in tests}
        | {a for by in made.values() for u in by.values() for a in u}
    )
    places = {actor: place for place, actor in enumerate(actors)}
    yield _line(
        {
            "format_version": FORMAT_VERSION,
            "producer": f"ordy.recorder {VERSION}",
            "name": f"the run at {checkout.commit[:12]}",
            "commit": checkout.commit,
            "whole": True,
            "actors": [{kind: path or True} for kind, path in actors],
        }
    )
    for path in sorted(made):
        line: dict[str, object] = {"path": path}
        for use, by in sorted(made[path].items()):
            line[use] = sorted(places[actor] for actor in by)
        yield _line(line)


Made = defaultdict[str, defaultdict[Use, set[Actor]]]


def _spoken(checkout: Checkout, uses: Uses, tests: AbstractSet[str]) -> Made:
    """Returns each path that a commit may hold, with who used it: `tests`, files and the run."""
    made: Made = defaultdict(lambda: defaultdict(set))
    for use, paths in uses.made.items():
        for path, by in paths.items():
            actors = {actor for actor in by if actor[0] != "test" or actor[1] in tests}
            if actors and _writable(path):
                for entry in filter(_writable, checkout.held(path)):
                    made[entry][use] |= actors
    unknown = {path for path in made if path != "." and path not in checkout.files}
    for path in checkout.ignored(unknown):
        del made[path]
    for path in checkout.files & made.keys():
        # Somebody asked whether the file is there, and nobody was seen to
        # read it: who does is not known, so no line explains the file.
        if not made[path].keys() & {"opened", "loaded"}:
            del made[path]
    return made


def loaded_before(checkout: Checkout, uses: Uses) -> frozenset[str]:
    """Returns the modules of the repository that were loaded before the recorder started.

    Each is a file beneath the top that git does not ignore, whether it
    tracks it or not: what it used as it was loaded was not heard. One that
    git ignores, as a module of a virtual environment inside the repository
    is, is no commit's.
    """
    untracked = {path for path in uses.before if not checkout.held(path) & checkout.files}
    return frozenset(uses.before) - checkout.ignored(untracked)


def _start(
    checkout: Checkout, uses: Uses, tests: AbstractSet[str], made: Made, early: AbstractSet[str]
) -> None:
    """Credits each actor that started a program with every file that some line explains.

    What a program uses is not heard, so whoever started one may depend on
    any file. A file that nobody else used gains no line, save one of Python,
    which the graph explains: nothing says that the program is its one reader.
    Nor is what a module of the repository used as it was loaded before the
    recorder started: the run is then taken for one that started a program.
    """
    starters = {actor for actor in uses.starters if actor[0] != "test" or actor[1] in tests}
    if early:
        starters.add(RUN)
    if not starters:
        return
    for path in checkout.files:
        if path in made or (path.endswith(".py") and _writable(path)):
            made[path]["opened"] |= starters
    made[EVERY]["listed"] |= starters


def _writable(path: str) -> bool:
    """Says whether the format can write `path`: it is UTF-8."""
    try:
        path.encode()
    except UnicodeEncodeError:
        return False
    return True


def _line(fields: dict[str, object]) -> str:
    return json.dumps(fields, ensure_ascii=False, separators=(",", ":")) + "\n"
