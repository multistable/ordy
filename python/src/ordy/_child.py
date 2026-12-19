# SPDX-License-Identifier: MIT OR Apache-2.0
"""The recorder in a child interpreter: the start-up files call `start` as each interpreter starts.

`ordy-recorder.pth` calls it on Python 3.11 to 3.14, and `ordy-recorder.start`
from 3.15, in every interpreter of an environment that holds them. So this
module imports nothing but `os`, `sys` and `atexit` until a recording asks: the
recorder sets `VARIABLE` to a folder of its own while it records, and a child
that inherits it hears what it uses from its start, with the recorder's
`Uses`, and writes that into the folder as it ends, for the recorder to read.
"""

import atexit
import os
import sys

TYPE_CHECKING = False
if TYPE_CHECKING:
    from typing import Final

    from ordy.uses import Uses

VARIABLE: "Final" = "ORDY_RECORDER_CHILDREN"
"""The variable that names the folder of a recording's children, which the recorder alone sets."""

TOP: "Final" = "top"
"""The file of that folder that holds the top of the repository, so that a child runs no git."""

HEARD: "list[Uses]" = []
"""What this interpreter hears, once it hears: site runs a `.pth` file's line twice in a venv."""


def start() -> None:
    """Hears what this interpreter uses, where a recording asks, and writes it as it ends."""
    folder = os.environ.get(VARIABLE)
    if not folder or HEARD:
        return
    # A child that a recording hears loads the recorder's modules, and no other does.
    from ordy.uses import Uses  # noqa: PLC0415

    try:
        # Read by `os`, which this module has: so is each file of the folder.
        with open(os.path.join(folder, TOP), encoding="utf-8") as file:  # noqa: PTH118, PTH123
            top = file.read()
    except OSError:
        # A recording that ended took its folder with it, and asks nothing.
        return
    uses = Uses(top, folder)
    uses.start()
    HEARD.append(uses)
    pid = os.getpid()
    atexit.register(_end, uses, folder, pid)

    def replaced(event: str, _: tuple[object, ...]) -> None:
        if event == "os.exec" and os.getpid() == pid:
            _replaced(folder, pid)

    sys.addaudithook(replaced)


def _replaced(folder: str, pid: int) -> None:
    """Leaves the file of this process made and not whole, as another program takes its place.

    What this interpreter used is lost with it, and what takes its place,
    Python too, finds the file made and writes nothing: so the process is
    not heard whole, whatever the next program does.
    """
    try:
        # Read by `os`, which this module has: so is each file of the folder.
        with open(os.path.join(folder, f"{pid}.jsonl"), "x", encoding="utf-8"):  # noqa: PTH118, PTH123
            pass
    except OSError:
        # A file made already says the same.
        return


def _end(uses: "Uses", folder: str, pid: int) -> None:
    """Writes what this interpreter used, with what its own children wrote, where it ends whole.

    A process that a fork of it made runs this too, and writes nothing: what
    it used before it was forked, it does not know.
    """
    if os.getpid() != pid:
        return
    uses.stop()
    uses.fold()
    if uses.fault is not None:
        return
    try:
        # Made anew, never added to: a file that another process of this id left stays.
        with open(os.path.join(folder, f"{pid}.jsonl"), "x", encoding="utf-8") as file:  # noqa: PTH118, PTH123
            file.writelines(uses.lines())
    except OSError:
        # A recording that ended took its folder with it: nobody reads this.
        return
