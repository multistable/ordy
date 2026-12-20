# SPDX-License-Identifier: MIT OR Apache-2.0
"""The extension module, as the package reads it: its version, a graph and a decision's record.

This module is the extension module's one loader, and nothing imports it
as the package is imported: the first call that needs the extension module,
`Graph.open`, or the selection given its option, imports this module, which
loads the extension module and holds it to the package's version, once. A
plugin of pytest or an interpreter's start-up that imports a module of the
package where no graph is opened and no decision is read loads no extension
module.
"""

# The one import of the extension module. Its binary is built into the wheel
# and is never in the tree, where its stub, `_native.pyi`, stands for it.
from ordy import _native  # pyright: ignore[reportMissingModuleSource]
from ordy.version import VERSION, spelled

__all__ = ["Decision", "Graph", "ModuleGraph", "agree", "built", "decision", "graph"]

Graph = _native.Graph
"""A frozen graph, as the extension module holds it."""

ModuleGraph = _native.ModuleGraph
"""grimp's graph of a graph's modules, as the extension module holds it."""

graph = _native.graph
"""Returns the graph that a snapshot's file holds, or raises `ValueError` with why not."""

Decision = _native.Decision
"""A decision's record, as the extension module holds it."""

decision = _native.decision
"""Returns the decision that a line holds, or raises `ValueError` with why not."""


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


# The package and its extension module are two halves of one build: a module
# built from another version is refused as it is loaded, before anything reads it.
agree(built())
