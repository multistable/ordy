# SPDX-License-Identifier: MIT OR Apache-2.0
"""What the recorder asks of the system while a test runs, by nothing that the test may replace.

A test may put a function of its own in the place of any of Python's, as of
`open` or `os.path.realpath`, and count its calls. So the recorder asks by
these names, which are Python's own as they stood when this module was loaded,
before a test ran: it calls nothing that a test put there, and no answer of
that misleads it. Nor is a function of `os` kept under another name enough,
since `os.path.realpath` calls `os.readlink` by the name that a test replaces.
"""

import genericpath
import os
import stat
import sys
from types import FunctionType, ModuleType
from typing import Final, TypeVar

Module = TypeVar("Module", bound=ModuleType)
"""A module, whose names the copy of it has too."""


def _copied(module: Module, *others: ModuleType) -> Module:
    """Returns a copy of `module`, whose functions find every name that they use in a copy.

    Each finds it in the copy of its own module: of `module`, or of one of
    `others`, which are the modules that its functions call.
    """
    copies = {id(one): ModuleType(f"ordy.{one.__name__}") for one in (module, *others)}
    names = {id(vars(one)): vars(copies[id(one)]) for one in (module, *others)}

    def own(value: object) -> object:
        if isinstance(value, FunctionType) and id(value.__globals__) in names:
            function = FunctionType(
                value.__code__,
                names[id(value.__globals__)],
                value.__name__,
                value.__defaults__,
                value.__closure__,
            )
            function.__kwdefaults__ = value.__kwdefaults__
            return function
        return copies.get(id(value), value)

    for one in (module, *others):
        for name, value in vars(one).items():
            vars(copies[id(one)]).setdefault(name, own(value))
    # It has every name that the module has.
    return copies[id(module)]  # pyright: ignore[reportReturnType]


system: Final = _copied(os, os.path, genericpath, stat)
"""`os`, with `os.path`, as Python made it: the recorder hears none of its own uses by it. Its
`environ` is the mapping that this process began with, which a child is given where none is named:
a mapping that a test puts in its place changes nothing of what the child gets."""

OPEN: Final = open
"""`open` as Python made it."""

FRAME: Final = sys._getframe  # noqa: SLF001  # pyright: ignore[reportPrivateUsage]
"""`sys._getframe` as Python made it, which Python names as its own: no public function gives a
frame further up than its caller's."""
