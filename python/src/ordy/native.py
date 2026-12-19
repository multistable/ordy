# SPDX-License-Identifier: MIT OR Apache-2.0
"""The extension module, as the package reads it: the version it was built from, and a graph."""

# The one import of the extension module. Its binary is built into the wheel
# and is never in the tree, where its stub, `_native.pyi`, stands for it.
from ordy import _native  # pyright: ignore[reportMissingModuleSource]
from ordy.version import VERSION, spelled

__all__ = ["Graph", "agree", "built", "graph"]

Graph = _native.Graph
"""A frozen graph, as the extension module holds it."""

graph = _native.graph
"""Returns the graph that a snapshot's file holds, or raises `ValueError` with why not."""


def built() -> str:
    """Returns the version of the workspace that the extension module was built from."""
    return _native.version()


def agree(module: str, package: str = VERSION) -> None:
    """Holds the version that the extension module was built from to the package's.

    The module states its version as Cargo spells it, and the package as
    Python's index spells it: the two agree when the module's, spelt as
    Python spells it, is the package's.

    Raises:
        ImportError: the extension module was built from another version.

    """
    if spelled(module) != package:
        message = (
            f"The extension module was built from version `{module}`, and the package is "
            f"version `{package}`. Install the two from one build."
        )
        raise ImportError(message)
