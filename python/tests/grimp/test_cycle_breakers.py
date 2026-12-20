# SPDX-License-Identifier: MIT OR Apache-2.0
"""grimp 3.20's `tests/unit/application/graph/test_cycle_breakers.py`, over a drawn tree.

Each test draws the graph of grimp's test as a repository's files and opens
it with `build_graph` (`conftest.py`).
"""

import re
from collections.abc import Callable, Iterable

import pytest

from ordy.grimp import ImportGraph
from ordy.grimp.exceptions import ModuleNotPresent

Drawn = Callable[..., ImportGraph]
"""Draws a graph as a repository's files and opens it (`conftest.py`)."""

UNIMPORTED = (
    "pkg.foo.blue.one",
    "pkg.foo.blue.two",
    "pkg.foo.green",
    "pkg.bar.red.three",
    "pkg.bar.red.four",
    "pkg.bar.red.five",
    "pkg.bar.red.six",
    "pkg.bar.red.seven",
    "pkg.bar.yellow.eight",
    "pkg.bar.orange.nine.alpha",
    "pkg.bar.orange.nine.beta",
    "pkg.bar.orange.ten.gamma",
    "pkg.bar.orange.ten.delta",
)
"""grimp's modules of the graph with no imports, with the packages above them."""

ACYCLIC = (
    ("pkg.foo", "pkg.bar.red"),
    ("pkg.foo.green", "pkg.bar.yellow"),
    ("pkg.foo.blue.two", "pkg.bar.red.three"),
    ("pkg.foo.blue.two", "pkg.bar.red.four"),
    ("pkg.foo.blue.two", "pkg.bar.red.five"),
    ("pkg.foo.blue.two", "pkg.bar.red.six"),
    ("pkg.foo.blue.two", "pkg.bar.red.seven"),
    ("pkg.bar.yellow", "pkg.bar.red"),
    ("pkg.bar.yellow.eight", "pkg.bar.red.three"),
    ("pkg.bar.yellow.eight", "pkg.bar.red.four"),
    ("pkg.bar.yellow.eight", "pkg.bar.red.five"),
    ("pkg.bar.orange.nine", "pkg.bar.orange.ten.gamma"),
    ("pkg.bar.orange.nine.alpha", "pkg.bar.orange.ten.gamma"),
    ("pkg.bar.orange.nine.beta", "pkg.bar.orange.ten.delta"),
)
"""grimp's imports of the acyclic graph."""


def acyclic(
    drawn: Drawn, more: Iterable[tuple[str, str]] = (), modules: Iterable[str] = ()
) -> ImportGraph:
    """Returns grimp's acyclic graph, with the imports `more` and the modules `modules`."""
    return drawn([*ACYCLIC, *more], [*UNIMPORTED, *modules])


def test_empty_graph(drawn: Drawn) -> None:
    """A package with no children nominates nothing.

    Scenario: the graph of `pkg` alone.

    Expected behavior:
    - no import is nominated.
    """
    graph = drawn(modules=["pkg"])

    assert graph.nominate_cycle_breakers("pkg") == set()


def test_nonexistent_module(drawn: Drawn) -> None:
    """A package that the graph does not hold is refused.

    Scenario: the graph of `pkg`; `nonexistent` is asked.

    Expected behavior:
    - `ModuleNotPresent` is raised, in grimp's words.
    """
    graph = drawn(modules=["pkg"])

    with pytest.raises(
        ModuleNotPresent, match=re.escape('"nonexistent" not present in the graph.')
    ):
        graph.nominate_cycle_breakers("nonexistent")


@pytest.mark.parametrize("module", ["pkg", "pkg.foo", "pkg.foo.blue"])
def test_graph_with_no_imports(drawn: Drawn, module: str) -> None:
    """A package whose children import nothing nominates nothing.

    Scenario: grimp's modules of `pkg`, with no import.

    Expected behavior:
    - no import is nominated, of `pkg`, `pkg.foo` or `pkg.foo.blue`.
    """
    graph = drawn(modules=UNIMPORTED)

    assert graph.nominate_cycle_breakers(module) == set()


@pytest.mark.parametrize("module", ["pkg", "pkg.bar", "pkg.foo.blue", "pkg.foo.green"])
def test_acyclic_graph(drawn: Drawn, module: str) -> None:
    """A package whose children hold no cycle nominates nothing.

    Scenario: grimp's acyclic graph.

    Expected behavior:
    - no import is nominated, of a package, a subpackage or a leaf.
    """
    graph = acyclic(drawn)

    assert graph.nominate_cycle_breakers(module) == set()


def test_one_breaker(drawn: Drawn) -> None:
    """One import against the packages' order is nominated.

    Scenario: the acyclic graph, and `pkg.bar.red.four` imports `pkg.foo.blue.two`.

    Expected behavior:
    - that import alone is nominated, of `pkg`.
    """
    graph = acyclic(drawn, [("pkg.bar.red.four", "pkg.foo.blue.two")])

    assert graph.nominate_cycle_breakers("pkg") == {("pkg.bar.red.four", "pkg.foo.blue.two")}


def test_three_breakers(drawn: Drawn) -> None:
    """Every import from `pkg.bar` to `pkg.foo` is nominated.

    Scenario: the acyclic graph, and three imports from `pkg.bar` and its
    modules to `pkg.foo`'s.

    Expected behavior:
    - the three are nominated, of `pkg`.
    """
    imports = {
        ("pkg.bar.red.four", "pkg.foo.blue.two"),
        ("pkg.bar.yellow", "pkg.foo.blue.three"),
        ("pkg.bar", "pkg.foo.blue.three"),
    }
    graph = acyclic(drawn, sorted(imports))

    assert graph.nominate_cycle_breakers("pkg") == imports


def test_nominated_based_on_dependencies_rather_than_imports(drawn: Drawn) -> None:
    """Many statements of one import weigh as one.

    Scenario: the acyclic graph, and `pkg.bar.red.four` imports
    `pkg.foo.blue.two` on thirty lines.

    Expected behavior:
    - that import alone is nominated, of `pkg`.
    """
    graph = acyclic(drawn, [("pkg.bar.red.four", "pkg.foo.blue.two")] * 30)

    assert graph.nominate_cycle_breakers("pkg") == {("pkg.bar.red.four", "pkg.foo.blue.two")}


def test_imports_between_passed_package_and_children_are_disregarded(drawn: Drawn) -> None:
    """Imports between the package and its parent are not among its children's.

    Scenario: the acyclic graph, and `pkg.foo.blue` and `pkg.foo` import each other.

    Expected behavior:
    - no import is nominated, of `pkg.foo.blue`.
    """
    graph = acyclic(drawn, [("pkg.foo.blue", "pkg.foo"), ("pkg.foo", "pkg.foo.blue")])

    assert graph.nominate_cycle_breakers("pkg.foo.blue") == set()


def test_on_child_of_root(drawn: Drawn) -> None:
    """The cycles among a child's children are broken.

    Scenario: the acyclic graph, and two imports from `pkg.bar.red` and its
    module to `pkg.bar.yellow` and its.

    Expected behavior:
    - the two are nominated, of `pkg.bar`.
    """
    imports = {("pkg.bar.red.five", "pkg.bar.yellow.eight"), ("pkg.bar.red", "pkg.bar.yellow")}
    graph = acyclic(drawn, sorted(imports))

    assert graph.nominate_cycle_breakers("pkg.bar") == imports


def test_on_grandchild_of_root(drawn: Drawn) -> None:
    """The cycles among a grandchild's children are broken.

    Scenario: the acyclic graph, and two imports from `pkg.bar.orange.ten`
    and its module to `pkg.bar.orange.nine.alpha`.

    Expected behavior:
    - the two are nominated, of `pkg.bar.orange`.
    """
    imports = {
        ("pkg.bar.orange.ten.gamma", "pkg.bar.orange.nine.alpha"),
        ("pkg.bar.orange.ten", "pkg.bar.orange.nine.alpha"),
    }
    graph = acyclic(drawn, sorted(imports))

    assert graph.nominate_cycle_breakers("pkg.bar.orange") == imports


def test_on_package_with_one_child(drawn: Drawn) -> None:
    """A package of one child nominates nothing.

    Scenario: the acyclic graph, and `pkg.bar.orange.ten.gamma.onechild`.

    Expected behavior:
    - no import is nominated, of `pkg.bar.orange.ten.gamma`.
    """
    graph = acyclic(drawn, modules=["pkg.bar.orange.ten.gamma.onechild"])

    assert graph.nominate_cycle_breakers("pkg.bar.orange.ten.gamma") == set()


@pytest.mark.parametrize("order", [sorted, reversed])
def test_tie_breaker_orders_nodes_alphabetically(
    drawn: Drawn, order: Callable[[Iterable[tuple[str, str]]], Iterable[tuple[str, str]]]
) -> None:
    """Of a ring of imports, the one from the last child by name is nominated.

    Scenario: within `pkg`, `a` imports `b`, on to `f`, which imports `a`;
    the files are written in each order.

    Expected behavior:
    - the import of `pkg.a` by `pkg.f` is nominated.
    """
    ring = [("a", "b"), ("b", "c"), ("c", "d"), ("d", "e"), ("e", "f"), ("f", "a")]
    graph = drawn([(f"pkg.{importer}", f"pkg.{imported}") for importer, imported in order(ring)])

    assert graph.nominate_cycle_breakers("pkg") == {("pkg.f", "pkg.a")}


def test_works_with_chains_of_sources_and_sinks(drawn: Drawn) -> None:
    """A cycle between chains that lead in and out is broken once.

    Scenario: within `pkg`, `a` leads to `d`; `d`, `e` and `f` make a ring;
    `f` leads on to `i`.

    Expected behavior:
    - the import of `pkg.d` by `pkg.f` is nominated.
    """
    steps = [("a", "b"), ("b", "c"), ("c", "d"), ("d", "e"), ("e", "f"), ("f", "d")]
    steps += [("f", "g"), ("g", "h"), ("h", "i")]
    graph = drawn([(f"pkg.{importer}", f"pkg.{imported}") for importer, imported in steps])

    assert graph.nominate_cycle_breakers("pkg") == {("pkg.f", "pkg.d")}


def test_nonexistent_additional_package(drawn: Drawn) -> None:
    """An additional package that the graph does not hold is refused.

    Scenario: the graph of `pkg.foo`; `pkg.foo` and `nonexistent` are asked.

    Expected behavior:
    - `ModuleNotPresent` is raised, in grimp's words.
    """
    graph = drawn(modules=["pkg.foo"])

    with pytest.raises(
        ModuleNotPresent, match=re.escape('"nonexistent" not present in the graph.')
    ):
        graph.nominate_cycle_breakers("pkg.foo", "nonexistent")


@pytest.mark.parametrize("packages", [("pkg", "pkg.foo"), ("pkg.foo", "pkg")])
def test_overlapping_packages_raise_value_error(drawn: Drawn, packages: tuple[str, str]) -> None:
    """Packages of which one holds another are refused, in either order.

    Scenario: the acyclic graph; `pkg` and `pkg.foo` are asked, in each order.

    Expected behavior:
    - `ValueError` is raised, in grimp's words.
    """
    graph = acyclic(drawn)

    with pytest.raises(ValueError, match=re.escape("Modules have shared descendants.")):
        graph.nominate_cycle_breakers(*packages)


def test_acyclic_between_packages(drawn: Drawn) -> None:
    """Packages with no cycle between them nominate nothing.

    Scenario: the acyclic graph; `pkg.foo` and `pkg.bar` are asked.

    Expected behavior:
    - no import is nominated.
    """
    graph = acyclic(drawn)

    assert graph.nominate_cycle_breakers("pkg.foo", "pkg.bar") == set()


def test_one_breaker_between_sibling_packages(drawn: Drawn) -> None:
    """The import against two siblings' order is nominated.

    Scenario: the acyclic graph, and `pkg.bar.red.four` imports `pkg.foo.blue.two`.

    Expected behavior:
    - that import is nominated, of `pkg.foo` and `pkg.bar`.
    """
    graph = acyclic(drawn, [("pkg.bar.red.four", "pkg.foo.blue.two")])

    assert graph.nominate_cycle_breakers("pkg.foo", "pkg.bar") == {
        ("pkg.bar.red.four", "pkg.foo.blue.two")
    }


def test_breakers_between_non_sibling_packages(drawn: Drawn) -> None:
    """Packages of different roots are judged too, ties broken by name.

    Scenario: the acyclic graph, and `pkg.foo.blue.two` imports `other.one`,
    which imports `pkg.foo.blue.one`.

    Expected behavior:
    - the import of `other.one` by `pkg.foo.blue.two` is nominated, of
      `pkg.foo` and `other`.
    """
    graph = acyclic(drawn, [("pkg.foo.blue.two", "other.one"), ("other.one", "pkg.foo.blue.one")])

    assert graph.nominate_cycle_breakers("pkg.foo", "other") == {("pkg.foo.blue.two", "other.one")}


def test_imports_between_packages_treated_as_dependencies(drawn: Drawn) -> None:
    """Many statements of one import between packages weigh as one.

    Scenario: the acyclic graph, and `pkg.bar.red.four` imports
    `pkg.foo.blue.two` on thirty lines.

    Expected behavior:
    - that import is nominated, of `pkg.foo` and `pkg.bar`.
    """
    graph = acyclic(drawn, [("pkg.bar.red.four", "pkg.foo.blue.two")] * 30)

    assert graph.nominate_cycle_breakers("pkg.foo", "pkg.bar") == {
        ("pkg.bar.red.four", "pkg.foo.blue.two")
    }


def test_breakers_between_three_packages(drawn: Drawn) -> None:
    """A ring through three packages is broken at the import from the last.

    Scenario: `pkg.a.one` imports `pkg.b.one`, which imports `pkg.c.one`,
    which imports `pkg.a.one`.

    Expected behavior:
    - the import of `pkg.a.one` by `pkg.c.one` is nominated, of the three.
    """
    graph = drawn(
        [("pkg.a.one", "pkg.b.one"), ("pkg.b.one", "pkg.c.one"), ("pkg.c.one", "pkg.a.one")]
    )

    assert graph.nominate_cycle_breakers("pkg.a", "pkg.b", "pkg.c") == {("pkg.c.one", "pkg.a.one")}


def test_acyclic_when_passing_leaf_packages(drawn: Drawn) -> None:
    """Two modules with no children and a one-way import nominate nothing.

    Scenario: the acyclic graph; `pkg.bar.red.three` and
    `pkg.bar.yellow.eight` are asked.

    Expected behavior:
    - no import is nominated.
    """
    graph = acyclic(drawn)

    assert graph.nominate_cycle_breakers("pkg.bar.red.three", "pkg.bar.yellow.eight") == set()
