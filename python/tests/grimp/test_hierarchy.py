# SPDX-License-Identifier: MIT OR Apache-2.0
"""grimp 3.20's `tests/unit/application/graph/test_hierarchy.py`, written again over a drawn tree.

Each test draws the graph of grimp's test as a repository's files and opens
it with `build_graph` (`conftest.py`). A tree holds every package between a
root package and its modules, so grimp's test of a gap below a module that
the graph holds does not apply, as the ledger says; a namespace package
above a root package is not held, as grimp's test of invisible modules asks.
"""

import re
from collections.abc import Callable
from pathlib import Path

import pytest

from ordy.grimp import ImportGraph, build_graph
from ordy.grimp.exceptions import InvalidModuleExpression, ModuleNotPresent

Drawn = Callable[..., ImportGraph]
"""Draws a graph as a repository's files and opens it (`conftest.py`)."""

Opened = Callable[[dict[str, str]], Path]
"""Commits files in the repository that the current folder is the top of (`conftest.py`)."""

DEVANAGARI = "pkg.\u0928\u092e\u0938\u094d\u0924\u0947"
"""A module of `pkg` named in Devanagari, whose vowel sign and virama are marks."""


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


def test_does_not_return_invisible_modules(opened: Opened) -> None:
    """A module that the graph does not hold is never matched, though modules below it are.

    Scenario: grimp's graph holds `foo.blue.alpha` alone, the packages above
    it invisible; here, the root package `np.pkg` of the namespace package
    `np` imports `np.other.thing` and `np.pkg.m`, with external packages, so
    that the graph holds `np.other`, squashed, `np.pkg` and `np.pkg.m`, and
    not `np`, which stands above them.

    Expected behavior:
    - `np` is not among the modules;
    - `np.**` and `**` match the three, and `*` and `np` none.
    """
    opened({"np/pkg/__init__.py": "import np.other.thing\nimport np.pkg.m\n", "np/pkg/m.py": ""})
    graph = build_graph("np.pkg", include_external_packages=True, cache_dir=None)

    held = {"np.other", "np.pkg", "np.pkg.m"}
    assert graph.modules == held
    assert graph.find_matching_modules("np.**") == held
    assert graph.find_matching_modules("**") == held
    assert graph.find_matching_modules("*") == set()
    assert graph.find_matching_modules("np") == set()


@pytest.mark.parametrize(
    ("expression", "expected"),
    [
        (DEVANAGARI, {DEVANAGARI}),
        ("pkg.a\u203fb", {"pkg.a\u203fb"}),
        ("pkg.e\u0301", set[str]()),
    ],
)
def test_a_part_of_grimp_s_word_characters_is_a_name(
    drawn: Drawn, expression: str, expected: set[str]
) -> None:
    """A part of word characters, as grimp's own pattern reads them, is a name: marks among them.

    Scenario: the package `pkg` holds a module named in Devanagari, whose
    vowel sign and virama are marks, and `a‿b`, joined by a connector
    punctuation; each is asked, and `é` written as `e` and a combining
    mark, which names no module.

    Expected behavior:
    - each matches its module, and the last none: none is refused.
    """
    graph = drawn(modules=[DEVANAGARI, "pkg.a\u203fb"])

    assert graph.find_matching_modules(expression) == expected


def test_a_part_with_a_digit_that_is_no_decimal_digit_is_refused(drawn: Drawn) -> None:
    """A part holding a character that grimp's pattern reads as no word character is refused.

    Scenario: the graph of `pkg`; `pkg.x²` is asked, whose `²` is a digit
    but no decimal one.

    Expected behavior:
    - `InvalidModuleExpression` is raised, in grimp's words.
    """
    graph = drawn(modules=["pkg"])

    with pytest.raises(
        InvalidModuleExpression, match=re.escape("pkg.x\u00b2 is not a valid module expression.")
    ):
        graph.find_matching_modules("pkg.x\u00b2")
