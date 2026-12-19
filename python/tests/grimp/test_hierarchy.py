# SPDX-License-Identifier: MIT OR Apache-2.0
"""grimp 3.20's `tests/unit/application/graph/test_hierarchy.py`, written again over a drawn tree.

Each test draws the graph of grimp's test as a repository's files and opens
it with `build_graph` (`conftest.py`). A tree holds every package above a
module, so grimp's tests of a graph with gaps in its hierarchy do not apply,
as the ledger says.
"""

import re
from collections.abc import Callable

import pytest

from ordy.grimp import ImportGraph
from ordy.grimp.exceptions import InvalidModuleExpression, ModuleNotPresent

Drawn = Callable[..., ImportGraph]
"""Draws a graph as a repository's files and opens it (`conftest.py`)."""

FAMILY = ("foo", "bar", "foo.a", "foo.b", "foo.c", "foo.a.one", "foo.b.one", "bar.g")
"""grimp's modules of the tests of children and descendants."""

MATCHED = (
    "foo",
    "foo.blue",
    "foo.blue.alpha",
    "foo.blue.beta",
    "foo.green",
    "foo.green.alpha",
    "foo.green.beta",
    "foo.yellow",
    "foo.yellow.deeper",
    "foo.yellow.deeper.alpha",
    "foo.something.deeper.blue.alpha",
    "bar",
)
"""grimp's modules of the tests of module expressions."""


@pytest.mark.parametrize(
    ("module", "expected"),
    [("foo", {"foo.a", "foo.b", "foo.c"}), ("foo.a", {"foo.a.one"}), ("foo.c", set[str]())],
)
def test_find_children(drawn: Drawn, module: str, expected: set[str]) -> None:
    """A module's children are the modules one part below it.

    Scenario: the packages `foo` and `bar` hold `foo.a`, `foo.b`, `foo.c`,
    `foo.a.one`, `foo.b.one` and `bar.g`; the children of a module are asked.

    Expected behavior:
    - `foo`'s are `foo.a`, `foo.b` and `foo.c`; `foo.a`'s `foo.a.one`; `foo.c`'s none.
    """
    graph = drawn(modules=FAMILY)

    assert graph.find_children(module) == expected


def test_find_children_raises_exception_for_missing_module(drawn: Drawn) -> None:
    """The children of a module that the graph does not hold are refused.

    Scenario: the graph holds `foo.a.one` and the packages above it; the
    children of `foo.x` are asked.

    Expected behavior:
    - `ModuleNotPresent` is raised, in grimp's words.
    """
    graph = drawn(modules=["foo.a.one"])

    with pytest.raises(ModuleNotPresent, match=re.escape('"foo.x" not present in the graph.')):
        graph.find_children("foo.x")


def test_find_children_raises_exception_for_squashed_module(drawn: Drawn) -> None:
    """The children of a squashed module are refused.

    Scenario: the package `mine` imports the external package `foo`, a
    squashed module; the children of `foo` are asked.

    Expected behavior:
    - `ValueError` is raised, in grimp's words.
    """
    graph = drawn(modules=["mine"], squashed=["foo"])

    with pytest.raises(ValueError, match=re.escape("Cannot find children of a squashed module.")):
        graph.find_children("foo")


@pytest.mark.parametrize(
    ("module", "expected"),
    [
        ("foo", {"foo.a", "foo.b", "foo.c", "foo.a.one", "foo.b.one"}),
        ("foo.a", {"foo.a.one"}),
        ("foo.c", set[str]()),
    ],
)
def test_find_descendants(drawn: Drawn, module: str, expected: set[str]) -> None:
    """A module's descendants are every module below it.

    Scenario: the modules of `test_find_children`; the descendants of a
    module are asked.

    Expected behavior:
    - `foo`'s are its five modules below; `foo.a`'s `foo.a.one`; `foo.c`'s none.
    """
    graph = drawn(modules=FAMILY)

    assert graph.find_descendants(module) == expected


def test_find_descendants_raises_exception_for_squashed_module(drawn: Drawn) -> None:
    """The descendants of a squashed module are refused.

    Scenario: the package `mine` imports the external package `foo`; the
    descendants of `foo` are asked.

    Expected behavior:
    - `ValueError` is raised, in grimp's words.
    """
    graph = drawn(modules=["mine"], squashed=["foo"])

    with pytest.raises(
        ValueError, match=re.escape("Cannot find descendants of a squashed module.")
    ):
        graph.find_descendants("foo")


def test_find_descendants_works_if_modules_added_in_different_order(drawn: Drawn) -> None:
    """A module's descendants are found whatever order the files are written in.

    Scenario: grimp adds `mypackage.foo.blue` last; the tree holds
    `mypackage.foo.blue.alpha.one` and `mypackage.bar.green.beta`, with the
    packages above them; the descendants of `mypackage.foo` are asked.

    Expected behavior:
    - they are `mypackage.foo.blue`, `mypackage.foo.blue.alpha` and its `one`.
    """
    graph = drawn(modules=["mypackage.foo.blue.alpha.one", "mypackage.bar.green.beta"])

    assert graph.find_descendants("mypackage.foo") == {
        "mypackage.foo.blue",
        "mypackage.foo.blue.alpha",
        "mypackage.foo.blue.alpha.one",
    }


@pytest.mark.parametrize(
    ("expression", "expected"),
    [
        ("foo", {"foo"}),
        ("nonexistent", set[str]()),
        ("foo.*", {"foo.blue", "foo.green", "foo.yellow", "foo.something"}),
        ("foo.*.alpha", {"foo.blue.alpha", "foo.green.alpha"}),
        ("foo.*.nonexistent", set[str]()),
        (
            "foo.**.alpha",
            {
                "foo.blue.alpha",
                "foo.green.alpha",
                "foo.yellow.deeper.alpha",
                "foo.something.deeper.blue.alpha",
            },
        ),
        ("*.foo", set[str]()),
        ("*.blue", {"foo.blue"}),
        ("**.foo", set[str]()),
        ("**.blue", {"foo.blue", "foo.something.deeper.blue"}),
        ("foo.*.*.alpha", {"foo.yellow.deeper.alpha"}),
        ("foo.*.deeper.*", {"foo.yellow.deeper.alpha", "foo.something.deeper.blue"}),
        ("*.green.*", {"foo.green.alpha", "foo.green.beta"}),
        ("**.blue.*", {"foo.blue.alpha", "foo.blue.beta", "foo.something.deeper.blue.alpha"}),
    ],
)
def test_finds_matching_modules(drawn: Drawn, expression: str, expected: set[str]) -> None:
    """A module expression matches the modules that grimp's does, and the packages above them.

    Scenario: grimp's modules of `foo` and `bar`, among them
    `foo.something.deeper.blue.alpha`, which the tree holds with the packages
    above it, `foo.something`, `foo.something.deeper` and
    `foo.something.deeper.blue`; each expression of grimp's test is asked,
    those of `foo.**` and `**.alpha`, which only add the packages above, in
    `test_a_recursive_wildcard_matches_every_part_below`.

    Expected behavior:
    - each matches grimp's answer, with the packages above grimp's modules
      that the expression matches.
    """
    graph = drawn(modules=MATCHED)

    assert graph.find_matching_modules(expression) == expected


def test_a_recursive_wildcard_matches_every_part_below(drawn: Drawn) -> None:
    """`**` matches one part or more, at the end of an expression or before its last part.

    Scenario: grimp's modules of `foo` and `bar`; `foo.**` and `**.alpha`
    are asked.

    Expected behavior:
    - `foo.**` matches every module below `foo`, the packages above
      `foo.something.deeper.blue.alpha` among them;
    - `**.alpha` matches each module named `alpha` below a package.
    """
    graph = drawn(modules=MATCHED)

    below = set(MATCHED) - {"foo", "bar"}
    below |= {"foo.something", "foo.something.deeper", "foo.something.deeper.blue"}
    assert graph.find_matching_modules("foo.**") == below
    assert graph.find_matching_modules("**.alpha") == {
        "foo.blue.alpha",
        "foo.green.alpha",
        "foo.yellow.deeper.alpha",
        "foo.something.deeper.blue.alpha",
    }


@pytest.mark.parametrize("expression", ["foo..", "foo.*blue", "foo.*.**", "foo.**.*"])
def test_raises_error_if_expression_is_invalid(drawn: Drawn, expression: str) -> None:
    """An expression that grimp does not read is refused in grimp's words.

    Scenario: the graph of `foo`; an empty part, a wildcard inside a part,
    and two wildcards side by side, one of them recursive, are asked.

    Expected behavior:
    - `InvalidModuleExpression` is raised, saying the expression is not valid.
    """
    graph = drawn(modules=["foo"])

    with pytest.raises(
        InvalidModuleExpression, match=re.escape(f"{expression} is not a valid module expression.")
    ):
        graph.find_matching_modules(expression)
