# SPDX-License-Identifier: MIT OR Apache-2.0
"""The Python package of ordy.

Importing the package loads none of its modules: each name below loads its
module at its first use, since a plugin of pytest and an interpreter's
start-up may import a module of the package where nothing of it is used.

`PYTEST_DONT_REWRITE` asks pytest to leave this module as it is: pytest
rewrites the package of each plugin that a distribution names, and warns of
one imported before it started, as Python 3.15 and later import the package
at each start, by `ordy-recorder.start`.
"""

# `-OO` keeps no docstring, and pytest reads its word there.
__doc__ = __doc__ or "PYTEST_DONT_REWRITE"

# A name that type checkers read as true, and Python as false: the names
# below are declared to them, and loaded by `__getattr__` at runtime, with no
# import of `typing`. They never see `__getattr__`, which would answer for
# any name, so that they report a name that the package does not have.
TYPE_CHECKING = False
if TYPE_CHECKING:
    from ordy.graph import Graph, Unresolved, UnresolvedCall
    from ordy.questions import Chain, File, Hop, Members, Package, Set, Witness
    from ordy.refused import Refused

    __version__: str

__all__ = [
    "Chain",
    "File",
    "Graph",
    "Hop",
    "Members",
    "Package",
    "Refused",
    "Set",
    "Unresolved",
    "UnresolvedCall",
    "Witness",
    "__version__",
]


if not TYPE_CHECKING:

    def __getattr__(name: str) -> object:
        """Returns the package's name `name`, loading its module at its first use.

        `__version__` is the package's version, under the name that tools look for.

        Raises:
            AttributeError: the package has no such name.

        """
        if name in {"Graph", "Unresolved", "UnresolvedCall"}:
            # The graph's module is loaded at its first use, and not as the package is.
            from ordy import graph  # noqa: PLC0415

            return getattr(graph, name)
        if name == "Refused":
            # The refusal's module is loaded at its first use, and not as the package is.
            from ordy.refused import Refused  # noqa: PLC0415

            return Refused
        if name == "__version__":
            # The version's module is loaded at its first use, and not as the package is.
            from ordy.version import VERSION  # noqa: PLC0415

            return VERSION
        if name in __all__:
            # The answers' module, which holds the other names, is loaded at the first use of one.
            from ordy import questions  # noqa: PLC0415

            return getattr(questions, name)
        message = f"module 'ordy' has no attribute {name!r}"
        raise AttributeError(message)

    def __dir__() -> list[str]:
        """Returns the package's names, those not yet loaded among them."""
        return sorted({*globals(), *__all__})
