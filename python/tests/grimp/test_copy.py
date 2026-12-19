# SPDX-License-Identifier: MIT OR Apache-2.0
"""The reading half of grimp 3.20's `tests/unit/application/graph/test_copy.py`, drawn.

A graph never changes, so a copy of it is the graph itself. grimp's tests
that change a graph and then read its copy do not apply, as the ledger says.
"""

import copy
from collections.abc import Callable

from ordy.grimp import ImportGraph

Drawn = Callable[..., ImportGraph]
"""Draws a graph as a repository's files and opens it (`conftest.py`)."""


def test_can_mutate_import_details_externally(drawn: Drawn) -> None:
    """The details that a graph gives are the caller's to change, and the graph's stay as they were.

    Scenario: `foo` imports `bar` on line 3; its details are read and
    changed, and the graph copied deeply; the copy's details are read.

    Expected behavior:
    - the copy is the graph itself;
    - its details are the import's, at line 3, unchanged.
    """
    graph = drawn([("foo", "bar")], lines={("foo", "bar"): 3})
    [details] = graph.get_import_details(importer="foo", imported="bar")
    copied = copy.deepcopy(graph)

    details["line_number"] = 9

    assert copied is graph
    assert copied.get_import_details(importer="foo", imported="bar") == [
        {
            "importer": "foo",
            "imported": "bar",
            "line_number": 3,
            "line_contents": None,
            "is_lazy": None,
        }
    ]


def test_copies_squashed_modules(drawn: Drawn) -> None:
    """A copy of a graph holds its squashed modules.

    Scenario: the package `bar` imports the external package `foo`; the
    graph is copied, shallow and deep.

    Expected behavior:
    - each copy is the graph itself, and `foo` is squashed in it.
    """
    graph = drawn(modules=["bar", "baz", "bar.black"], squashed=["foo"])

    for copied in (copy.copy(graph), copy.deepcopy(graph)):
        assert copied is graph
        assert copied.is_module_squashed("foo") is True
