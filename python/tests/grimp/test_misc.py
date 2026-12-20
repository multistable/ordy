# SPDX-License-Identifier: MIT OR Apache-2.0
"""grimp 3.20's `test_misc.py` and `test_repr.py` of `tests/unit/application/graph/`, drawn.

Each test draws the graph of grimp's test as a repository's files and opens
it with `build_graph` (`conftest.py`). A graph built holds its root packages
at least, so grimp's tests of an empty graph do not apply, as the ledger says.
"""

import re
from collections.abc import Callable

import pytest

from ordy.grimp import ImportGraph
from ordy.grimp.exceptions import ModuleNotPresent

Drawn = Callable[..., ImportGraph]
"""Draws a graph as a repository's files and opens it (`conftest.py`)."""


def test_returns_true_for_module_added_with_is_squashed(drawn: Drawn) -> None:
    """An external package is a squashed module.

    Scenario: the package `mine` imports the external package `foo`.

    Expected behavior:
    - `foo` is squashed.
    """
    graph = drawn(modules=["mine"], squashed=["foo"])

    assert graph.is_module_squashed("foo") is True


def test_returns_false_for_module_added_without_is_squashed(drawn: Drawn) -> None:
    """A module of the tree is not squashed.

    Scenario: the graph of the package `foo`.

    Expected behavior:
    - `foo` is not squashed.
    """
    graph = drawn(modules=["foo"])

    assert graph.is_module_squashed("foo") is False


def test_raises_module_not_present_for_nonexistent_module(drawn: Drawn) -> None:
    """Whether a module that the graph does not hold is squashed is refused.

    Scenario: the graph of `bar`; `foo` is asked.

    Expected behavior:
    - `ModuleNotPresent` is raised, in grimp's words.
    """
    graph = drawn(modules=["bar"])

    with pytest.raises(ModuleNotPresent, match=re.escape('"foo" not present in the graph.')):
        graph.is_module_squashed("foo")


def test_the_modules_are_a_new_set_each_time(drawn: Drawn) -> None:
    """The modules are every module of the graph, as a set that the caller may change.

    Scenario: the graph of `foo.one` and `bar`; the modules are read, the
    set changed, and read again.

    Expected behavior:
    - both reads are `foo`, `foo.one` and `bar`.
    """
    graph = drawn(modules=["foo.one", "bar"])

    first = graph.modules
    first.add("changed")

    assert graph.modules == {"foo", "foo.one", "bar"}


def test_untruncated(drawn: Drawn) -> None:
    """The text of a graph of five modules names each.

    Scenario: the graph of `five`, `four`, `one`, `three` and `two`.

    Expected behavior:
    - the text is `<ImportGraph: ` and the five, by name, each quoted.
    """
    graph = drawn(modules=["one", "two", "three", "four", "five"])

    assert repr(graph) == "<ImportGraph: 'five', 'four', 'one', 'three', 'two'>"


def test_truncated(drawn: Drawn) -> None:
    """The text of a graph of more than five modules names five, then says there are more.

    Scenario: the graph of six modules.

    Expected behavior:
    - the text names the first five by name, then `...`.
    """
    graph = drawn(modules=["one", "two", "three", "four", "five", "six"])

    assert repr(graph) == "<ImportGraph: 'five', 'four', 'one', 'six', 'three', ...>"
    assert re.fullmatch(r"<ImportGraph: ('\w+', ){5}\.\.\.>", repr(graph))
