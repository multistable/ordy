# SPDX-License-Identifier: MIT OR Apache-2.0
"""grimp 3.20's `tests/unit/application/graph/test_chains.py`, written again over a drawn tree.

Each test draws the graph of grimp's test as a repository's files and opens
it with `build_graph` (`conftest.py`). An external package imports nothing
in a tree, so the cases of grimp's tests in which a squashed module imports
a module are left out, each test saying which.
"""

import re
from collections.abc import Callable

import pytest

from ordy.grimp import ImportGraph
from ordy.grimp.exceptions import ModuleNotPresent

Drawn = Callable[..., ImportGraph]
"""Draws a graph as a repository's files and opens it (`conftest.py`)."""

GREEN_BLUE = ("green", "blue")
"""The two packages of most of grimp's tests of chains between packages."""

LETTERS = (
    "a.one.green",
    "a.two.green",
    "a.three",
    "b.one",
    "b.two.green",
    "c.one.green",
    "d.one.green",
    "e.one",
)
"""grimp's modules of `test_chain_exists`, with the packages above them."""

LETTERED = (
    ("a.two", "a.one"),
    ("c.one", "a.two"),
    ("a.three", "c.one"),
    ("b.two", "c.one.green"),
    ("b.two.green", "b.one"),
    ("b.two.green", "a.one.green"),
    ("d.one.green", "b.two.green"),
    ("e.one", "b.one"),
)
"""grimp's imports of `test_chain_exists`, less those of the squashed module."""


@pytest.mark.parametrize(
    ("module", "as_package", "expected"),
    [
        ("foo.a", False, {"foo.b", "foo.c", "foo.a.d", "foo.b.e"}),
        ("foo.b.e", False, set[str]()),
        ("foo.a", True, {"foo.b", "foo.c", "foo.b.e", "foo.b.g"}),
        ("foo.b.e", True, set[str]()),
        ("bar", True, {"foo.a.d", "foo.b.e"}),
        ("bar", False, {"foo.a.d", "foo.b.e"}),
    ],
)
def test_find_downstream_modules(
    drawn: Drawn, *, module: str, as_package: bool, expected: set[str]
) -> None:
    """The modules downstream of a module are those that import it, directly or not.

    Scenario: `foo.b` and `foo.c` import `foo.a`; `foo.a.d` imports `foo.c`
    and the external package `bar`; `foo.b.e` imports `foo.a.d`; `foo.b` and
    `foo.b.g` import `foo.a.f`.

    Expected behavior:
    - each module's downstream modules are grimp's, as a module and as a
      package, the squashed `bar`'s among them.
    """
    graph = drawn(
        [
            ("foo.b", "foo.a"),
            ("foo.c", "foo.a"),
            ("foo.a.d", "foo.c"),
            ("foo.b.e", "foo.a.d"),
            ("foo.b", "foo.a.f"),
            ("foo.b.g", "foo.a.f"),
            ("foo.a.d", "bar"),
        ],
        squashed=["bar"],
    )

    assert graph.find_downstream_modules(module, as_package=as_package) == expected


@pytest.mark.parametrize(
    ("module", "as_package", "expected"),
    [
        ("foo.d", False, {"foo.d.c", "foo.a"}),
        ("foo.b.g", False, set[str]()),
        ("foo.d", True, {"foo.a", "foo.a.f", "foo.b.g"}),
        ("foo.b.g", True, set[str]()),
    ],
)
def test_find_upstream_modules(
    drawn: Drawn, *, module: str, as_package: bool, expected: set[str]
) -> None:
    """The modules upstream of a module are those it imports, directly or not.

    Scenario: `foo.d.b` imports `foo.a` and `foo.a.f`; `foo.d.c` imports
    `foo.a`; `foo.d` imports `foo.d.c`; `foo.c.e` imports `foo.d`; `foo.a.f`
    imports `foo.b.g`. grimp's squashed `bar`, which imports `foo.a.f`, is
    left out: an external package imports nothing.

    Expected behavior:
    - each module's upstream modules are grimp's, as a module and as a
      package, where the package leaves its own modules out.
    """
    graph = drawn(
        [
            ("foo.d.b", "foo.a"),
            ("foo.d.c", "foo.a"),
            ("foo.d", "foo.d.c"),
            ("foo.c.e", "foo.d"),
            ("foo.d.b", "foo.a.f"),
            ("foo.a.f", "foo.b.g"),
        ]
    )

    assert graph.find_upstream_modules(module, as_package=as_package) == expected


@pytest.mark.parametrize("method", ["find_upstream_modules", "find_downstream_modules"])
def test_the_modules_reached_from_a_module_that_is_absent_are_refused(
    drawn: Drawn, method: str
) -> None:
    """The modules reached from, or reaching, a module that the graph does not hold are refused.

    Scenario: the graph of `foo`; the upstream and the downstream modules of
    `bar` are asked.

    Expected behavior:
    - `ModuleNotPresent` is raised, in grimp's words.
    """
    graph = drawn(modules=["foo"])

    with pytest.raises(
        ModuleNotPresent, match=re.escape("Module bar is not present in the graph.")
    ):
        getattr(graph, method)("bar")


def test_find_shortest_chain_when_exists(drawn: Drawn) -> None:
    """The shortest chain is found where a longer one exists too.

    Scenario: `foo` imports `bar`, which imports `baz`; and `foo` reaches
    `baz` the long way, by `long`, `way` and `around`.

    Expected behavior:
    - the chain from `foo` to `baz` is `foo`, `bar`, `baz`.
    """
    graph = drawn(
        [
            ("foo", "bar"),
            ("bar", "baz"),
            ("foo", "long"),
            ("long", "way"),
            ("way", "around"),
            ("around", "baz"),
        ]
    )

    assert graph.find_shortest_chain(importer="foo", imported="baz") == ("foo", "bar", "baz")


def test_find_shortest_chain_returns_direct_import_when_exists(drawn: Drawn) -> None:
    """A direct import is the shortest chain.

    Scenario: `foo` imports `bar`, and reaches it the long way too.

    Expected behavior:
    - the chain from `foo` to `bar` is `foo`, `bar`.
    """
    graph = drawn(
        [("foo", "bar"), ("foo", "long"), ("long", "way"), ("way", "around"), ("around", "bar")]
    )

    assert graph.find_shortest_chain(importer="foo", imported="bar") == ("foo", "bar")


def test_find_shortest_chain_returns_none_if_not_exists(drawn: Drawn) -> None:
    """No chain is `None`.

    Scenario: `foo` imports `bar`, which imports `baz`; the chain from `baz`
    to `foo` is asked.

    Expected behavior:
    - it is `None`.
    """
    graph = drawn([("foo", "bar"), ("bar", "baz")])

    assert graph.find_shortest_chain(importer="baz", imported="foo") is None


def test_raises_value_error_if_importer_not_present(drawn: Drawn) -> None:
    """A chain from a module that the graph does not hold is refused.

    Scenario: the graph of `bar`; the chain from `foo` to `bar` is asked.

    Expected behavior:
    - `ValueError` is raised, in grimp's words.
    """
    graph = drawn(modules=["bar"])

    with pytest.raises(ValueError, match=re.escape("Module foo is not present in the graph.")):
        graph.find_shortest_chain(importer="foo", imported="bar")


def test_raises_value_error_if_imported_not_present(drawn: Drawn) -> None:
    """A chain to a module that the graph does not hold is refused.

    Scenario: the graph of `foo`; the chain from `foo` to `bar` is asked.

    Expected behavior:
    - `ValueError` is raised, in grimp's words.
    """
    graph = drawn(modules=["foo"])

    with pytest.raises(ValueError, match=re.escape("Module bar is not present in the graph.")):
        graph.find_shortest_chain(importer="foo", imported="bar")


def test_find_shortest_chain_copes_with_cycle(drawn: Drawn) -> None:
    """The shortest chain is found through cycles.

    Scenario: `blue` and `green` import each other; `green` imports
    `orange`, which imports `yellow`, which imports `green` and `purple`;
    `purple` imports `yellow`.

    Expected behavior:
    - the chain from `blue` to `purple` is `blue`, `green`, `orange`,
      `yellow`, `purple`.
    """
    graph = drawn(
        [
            ("blue", "green"),
            ("green", "blue"),
            ("green", "orange"),
            ("orange", "yellow"),
            ("yellow", "green"),
            ("yellow", "purple"),
            ("purple", "yellow"),
        ]
    )

    assert graph.find_shortest_chain(importer="blue", imported="purple") == (
        "blue",
        "green",
        "orange",
        "yellow",
        "purple",
    )


def test_demonstrate_nondeterminism_of_equal_chains(drawn: Drawn) -> None:
    """Of two chains equally short, ordy gives one of the two that grimp may, and always the same.

    Scenario: `source` reaches `destination` by `a`, `b` and `c`, and by
    `d`, `e` and `f`; the chain is asked twice.

    Expected behavior:
    - the chain is one of the two, as grimp's is;
    - both answers are the same chain.
    """
    graph = drawn(
        [
            ("source", "a"),
            ("a", "b"),
            ("b", "c"),
            ("c", "destination"),
            ("source", "d"),
            ("d", "e"),
            ("e", "f"),
            ("f", "destination"),
        ]
    )

    first = graph.find_shortest_chain(importer="source", imported="destination")

    assert first in {
        ("source", "a", "b", "c", "destination"),
        ("source", "d", "e", "f", "destination"),
    }
    assert graph.find_shortest_chain(importer="source", imported="destination") == first


@pytest.mark.parametrize(
    ("as_packages", "expected"), [(False, None), (True, ("green.foo", "blue.bar"))]
)
def test_as_packages(drawn: Drawn, *, as_packages: bool, expected: tuple[str, ...] | None) -> None:
    """As packages, the shortest chain starts and ends at any module of either.

    Scenario: `green.foo` imports `blue.bar`; the chain from `green` to
    `blue` is asked.

    Expected behavior:
    - as modules there is none; as packages it is `green.foo`, `blue.bar`.
    """
    graph = drawn([("green.foo", "blue.bar")], GREEN_BLUE)

    assert graph.find_shortest_chain("green", "blue", as_packages=as_packages) == expected


@pytest.mark.parametrize(("importer", "imported"), [("green", "green.one"), ("green.one", "green")])
def test_modules_with_shared_descendants_raises_value_error_when_as_packages_true(
    drawn: Drawn, importer: str, imported: str
) -> None:
    """As packages, chains between a package and a module of it are refused.

    Scenario: the graph of `green` and `green.one`; the chains between them
    are asked, as packages, in each direction.

    Expected behavior:
    - `ValueError` is raised, in grimp's words.
    """
    graph = drawn(modules=["green.one"])

    with pytest.raises(ValueError, match=re.escape("Modules have shared descendants.")):
        graph.find_shortest_chains(importer=importer, imported=imported, as_packages=True)


@pytest.mark.parametrize(("importer", "imported"), [("green", "green.one"), ("green.one", "green")])
def test_modules_with_shared_descendants_allowed_when_as_packages_false(
    drawn: Drawn, importer: str, imported: str
) -> None:
    """As modules, chains between a package and a module of it are found.

    Scenario: the module at one end imports `middle`, which imports the
    module at the other.

    Expected behavior:
    - the one chain is the first module, `middle`, the second.
    """
    graph = drawn([(importer, "middle"), ("middle", imported)])

    assert graph.find_shortest_chains(importer=importer, imported=imported, as_packages=False) == {
        (importer, "middle", imported)
    }


@pytest.mark.parametrize("as_packages", [False, True])
def test_top_level_import(drawn: Drawn, *, as_packages: bool) -> None:
    """An import between two top-level modules is their one chain.

    Scenario: `green` imports `blue`.

    Expected behavior:
    - the chains are `green`, `blue` alone, as modules and as packages.
    """
    graph = drawn([("green", "blue")])

    assert graph.find_shortest_chains("green", "blue", as_packages=as_packages) == {
        ("green", "blue")
    }


@pytest.mark.parametrize(
    ("as_packages", "expected"), [(False, set[str]()), (True, {("green.foo", "blue.bar")})]
)
def test_first_level_child_import(
    drawn: Drawn, *, as_packages: bool, expected: set[tuple[str, ...]]
) -> None:
    """An import between two children is a chain between their packages, as packages alone.

    Scenario: `green.foo` imports `blue.bar`.

    Expected behavior:
    - as modules there is none; as packages it is `green.foo`, `blue.bar`.
    """
    graph = drawn([("green.foo", "blue.bar")], GREEN_BLUE)

    assert graph.find_shortest_chains("green", "blue", as_packages=as_packages) == expected


@pytest.mark.parametrize("as_packages", [False, True])
def test_no_results_in_reverse_direction(drawn: Drawn, *, as_packages: bool) -> None:
    """No chain leads against the imports.

    Scenario: `green.foo` imports `blue.bar`; the chains from `blue` to
    `green` are asked.

    Expected behavior:
    - there are none.
    """
    graph = drawn([("green.foo", "blue.bar")], GREEN_BLUE)

    assert graph.find_shortest_chains("blue", "green", as_packages=as_packages) == set()


@pytest.mark.parametrize(
    ("as_packages", "expected"), [(False, set[str]()), (True, {("green.foo.one", "blue.bar.two")})]
)
def test_grandchildren_import(
    drawn: Drawn, *, as_packages: bool, expected: set[tuple[str, ...]]
) -> None:
    """An import between two grandchildren is a chain between their packages, as packages alone.

    Scenario: `green.foo.one` imports `blue.bar.two`.

    Expected behavior:
    - as modules there is none; as packages it is the one import.
    """
    graph = drawn([("green.foo.one", "blue.bar.two")], GREEN_BLUE)

    assert graph.find_shortest_chains("green", "blue", as_packages=as_packages) == expected


@pytest.mark.parametrize(
    ("as_packages", "expected"), [(False, set[str]()), (True, {("green.foo", "blue")})]
)
def test_import_between_child_and_top_level(
    drawn: Drawn, *, as_packages: bool, expected: set[tuple[str, ...]]
) -> None:
    """An import of a package by a child of another is a chain between them, as packages alone.

    Scenario: `green.foo` imports `blue`.

    Expected behavior:
    - as modules there is none; as packages it is `green.foo`, `blue`.
    """
    graph = drawn([("green.foo", "blue")], ["green"])

    assert graph.find_shortest_chains("green", "blue", as_packages=as_packages) == expected


@pytest.mark.parametrize(
    ("as_packages", "expected"), [(False, set[str]()), (True, {("green", "blue.foo")})]
)
def test_import_between_top_level_and_child(
    drawn: Drawn, *, as_packages: bool, expected: set[tuple[str, ...]]
) -> None:
    """An import of a child of a package by another is a chain between them, as packages alone.

    Scenario: `green` imports `blue.foo`.

    Expected behavior:
    - as modules there is none; as packages it is `green`, `blue.foo`.
    """
    graph = drawn([("green", "blue.foo")], ["blue"])

    assert graph.find_shortest_chains("green", "blue", as_packages=as_packages) == expected


@pytest.mark.parametrize(
    ("as_packages", "expected"),
    [
        (False, {("green", "yellow", "red", "blue")}),
        (True, {("green.indirect", "purple", "blue.foo"), ("green", "yellow", "red", "blue")}),
    ],
)
def test_short_indirect_import(
    drawn: Drawn, *, as_packages: bool, expected: set[tuple[str, ...]]
) -> None:
    """Chains through other modules are found, one for each pair of ends.

    Scenario: `green.indirect` reaches `blue.foo` by `purple`; `green`
    reaches `blue` by `yellow` and `red`.

    Expected behavior:
    - as modules, the chain of `green` to `blue`; as packages, both.
    """
    graph = drawn(
        [
            ("green.indirect", "purple"),
            ("purple", "blue.foo"),
            ("green", "yellow"),
            ("yellow", "red"),
            ("red", "blue"),
        ],
        GREEN_BLUE,
    )

    assert graph.find_shortest_chains("green", "blue", as_packages=as_packages) == expected


@pytest.mark.parametrize(
    ("as_packages", "expected"),
    [
        (False, {("green", "red.three", "red.two", "red.one", "blue")}),
        (
            True,
            {
                ("green.baz", "yellow.three", "yellow.two", "yellow.one", "blue.foo"),
                ("green", "red.three", "red.two", "red.one", "blue"),
            },
        ),
    ],
)
def test_long_indirect_import(
    drawn: Drawn, *, as_packages: bool, expected: set[tuple[str, ...]]
) -> None:
    """Long chains through other packages are found, one for each pair of ends.

    Scenario: `green.baz` reaches `blue.foo` through three modules of
    `yellow`; `green` reaches `blue` through three of `red`.

    Expected behavior:
    - as modules, the chain of `green` to `blue`; as packages, both.
    """
    graph = drawn(
        [
            ("green.baz", "yellow.three"),
            ("yellow.three", "yellow.two"),
            ("yellow.two", "yellow.one"),
            ("yellow.one", "blue.foo"),
            ("green", "red.three"),
            ("red.three", "red.two"),
            ("red.two", "red.one"),
            ("red.one", "blue"),
        ],
        GREEN_BLUE,
    )

    assert graph.find_shortest_chains("green", "blue", as_packages=as_packages) == expected


def test_chains_within_packages_are_not_included(drawn: Drawn) -> None:
    """The steps of a chain within either package are not part of it.

    Scenario: within `importer_package`, `one` reaches `three` by `two`;
    `three` imports `imported_package.four`; within `imported_package`,
    `four` reaches `six` by `five`.

    Expected behavior:
    - the one chain is the import of `four` by `three`.
    """
    graph = drawn(
        [
            ("importer_package.one", "importer_package.two"),
            ("importer_package.two", "importer_package.three"),
            ("importer_package.three", "imported_package.four"),
            ("imported_package.four", "imported_package.five"),
            ("imported_package.five", "imported_package.six"),
        ]
    )

    assert graph.find_shortest_chains(importer="importer_package", imported="imported_package") == {
        ("importer_package.three", "imported_package.four")
    }


def test_chains_via_importer_package_dont_stop_longer_chains_being_included(drawn: Drawn) -> None:
    """A chain that a shorter one passes into does not hide it.

    Scenario: `green.foo` imports `blue.foo`, and `green.baz` imports
    `green.foo`; `green.baz` reaches `blue.bar` through three modules of
    `yellow`.

    Expected behavior:
    - the chains are `green.foo` to `blue.foo`, and the long one.
    """
    graph = drawn(
        [
            ("green.foo", "blue.foo"),
            ("green.baz", "green.foo"),
            ("green.baz", "yellow.three"),
            ("yellow.three", "yellow.two"),
            ("yellow.two", "yellow.one"),
            ("yellow.one", "blue.bar"),
        ],
        GREEN_BLUE,
    )

    assert graph.find_shortest_chains(importer="green", imported="blue") == {
        ("green.foo", "blue.foo"),
        ("green.baz", "yellow.three", "yellow.two", "yellow.one", "blue.bar"),
    }


def test_chains_that_reenter_importer_package_dont_stop_longer_chains_being_included(
    drawn: Drawn,
) -> None:
    """A chain that leaves the importing package and comes back does not hide a longer one.

    Scenario: `green.baz` imports `brown`, which imports `green.foo`, which
    imports `blue.foo`; `green.baz` reaches `blue.foo` through three modules
    of `yellow`.

    Expected behavior:
    - the chains are `green.foo` to `blue.foo`, and the long one.
    """
    graph = drawn(
        [
            ("green.baz", "brown"),
            ("brown", "green.foo"),
            ("green.foo", "blue.foo"),
            ("green.baz", "yellow.three"),
            ("yellow.three", "yellow.two"),
            ("yellow.two", "yellow.one"),
            ("yellow.one", "blue.foo"),
        ],
        GREEN_BLUE,
    )

    assert graph.find_shortest_chains(importer="green", imported="blue") == {
        ("green.foo", "blue.foo"),
        ("green.baz", "yellow.three", "yellow.two", "yellow.one", "blue.foo"),
    }


def test_chains_that_reenter_imported_package_dont_stop_longer_chains_being_included(
    drawn: Drawn,
) -> None:
    """A chain that leaves the imported package and comes back does not hide a longer one.

    Scenario: `green.foo` imports `blue.foo`, which imports `brown`, which
    imports `blue.bar`; `green.foo` reaches `blue.bar` through four modules
    of `yellow`.

    Expected behavior:
    - the chains are `green.foo` to `blue.foo`, and the long one.
    """
    graph = drawn(
        [
            ("green.foo", "blue.foo"),
            ("blue.foo", "brown"),
            ("brown", "blue.bar"),
            ("green.foo", "yellow.four"),
            ("yellow.four", "yellow.three"),
            ("yellow.three", "yellow.two"),
            ("yellow.two", "yellow.one"),
            ("yellow.one", "blue.bar"),
        ],
        GREEN_BLUE,
    )

    assert graph.find_shortest_chains(importer="green", imported="blue") == {
        ("green.foo", "blue.foo"),
        ("green.foo", "yellow.four", "yellow.three", "yellow.two", "yellow.one", "blue.bar"),
    }


@pytest.mark.parametrize("as_packages", [False, True])
def test_doesnt_lose_import_details(drawn: Drawn, *, as_packages: bool) -> None:
    """Asking for chains leaves an import's details as they were.

    Scenario: `green.foo` imports `blue.bar` on line 5; the chains from
    `green` to `blue` are asked, then the import's details.

    Expected behavior:
    - the details are the one item at line 5, with no text and no word of
      laziness.
    """
    graph = drawn([("green.foo", "blue.bar")], GREEN_BLUE, lines={("green.foo", "blue.bar"): 5})

    graph.find_shortest_chains(importer="green", imported="blue", as_packages=as_packages)

    assert graph.get_import_details(importer="green.foo", imported="blue.bar") == [
        {
            "importer": "green.foo",
            "imported": "blue.bar",
            "line_number": 5,
            "line_contents": None,
            "is_lazy": None,
        }
    ]


@pytest.mark.parametrize("as_packages", [False, True])
def test_doesnt_change_import_count(drawn: Drawn, *, as_packages: bool) -> None:
    """Asking for chains leaves the count of imports as it was.

    Scenario: `green.foo` imports `blue.bar`; the count is read, the chains
    from `green` to `blue` asked, and the count read again.

    Expected behavior:
    - the two counts are the same.
    """
    graph = drawn([("green.foo", "blue.bar")], GREEN_BLUE)
    before = graph.count_imports()

    graph.find_shortest_chains(importer="green", imported="blue", as_packages=as_packages)

    assert graph.count_imports() == before


@pytest.mark.parametrize(
    ("importer", "imported", "as_packages", "expected"),
    [
        ("a.two", "a.one", None, True),
        ("a.three", "a.one", None, True),
        ("a.two.green", "a.one", None, False),
        ("b.two", "c.one", None, False),
        ("b.two", "b", None, False),
        ("b.two", "a.one", None, False),
        ("b", "a", None, False),
        ("d", "a", None, False),
        ("e", "a", None, False),
        ("a.two", "a.one", False, True),
        ("a.three", "a.one", False, True),
        ("a.two.green", "a.one", False, False),
        ("b.two", "c.one", False, False),
        ("b.two", "b", False, False),
        ("b.two", "a.one", False, False),
        ("b", "a", False, False),
        ("d", "a", False, False),
        ("e", "a", False, False),
        ("a.two", "a.one", True, True),
        ("a.three", "a.one", True, True),
        ("a.two.green", "a.one", True, False),
        ("b.two", "c.one", True, True),
        ("b.two", "a.one", True, True),
        ("b", "a", True, True),
        ("d", "a", True, True),
        ("e", "a", True, False),
        ("a.three", "squashed", False, True),
        ("a.three", "squashed", True, True),
        ("a", "squashed", False, False),
        ("a", "squashed", True, True),
    ],
)
def test_chain_exists(
    drawn: Drawn, *, importer: str, imported: str, as_packages: bool | None, expected: bool
) -> None:
    """A chain exists as grimp finds one, as modules by default and as packages where asked.

    Scenario: grimp's graph of `a` to `e`, in which `a.three` imports the
    external package `squashed`. grimp's import of `a.two` by `squashed` is
    left out, and with it the cases of a chain from `squashed`: an external
    package imports nothing.

    Expected behavior:
    - each case answers as grimp's, the default as modules.
    """
    graph = drawn([*LETTERED, ("a.three", "squashed")], LETTERS, squashed=["squashed"])

    if as_packages is None:
        assert graph.chain_exists(importer, imported) is expected
    else:
        assert graph.chain_exists(importer, imported, as_packages=as_packages) is expected


@pytest.mark.parametrize(("importer", "imported"), [("b.two", "b"), ("b", "b.two")])
def test_chain_exists_refuses_packages_that_share_a_module(
    drawn: Drawn, importer: str, imported: str
) -> None:
    """As packages, a chain between a package and a module of it is refused.

    Scenario: the graph of `test_chain_exists`; a chain between `b` and
    `b.two` is asked, as packages, in each direction.

    Expected behavior:
    - `ValueError` is raised, in grimp's words.
    """
    graph = drawn(LETTERED, LETTERS)

    with pytest.raises(ValueError, match=re.escape("Modules have shared descendants.")):
        graph.chain_exists(importer, imported, as_packages=True)
