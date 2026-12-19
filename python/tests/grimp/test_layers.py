# SPDX-License-Identifier: MIT OR Apache-2.0
"""grimp 3.20's `tests/unit/application/graph/test_layers.py`, written again over a drawn tree.

Each test draws the graph of grimp's test as a repository's files and opens
it with `build_graph` (`conftest.py`). Where grimp's test asks the same graph
with and without its container, or with each kind of collection for a layer,
the port draws the graph once and asks each.
"""

import itertools
import re
from collections.abc import Callable, Iterable, Sequence
from typing import cast

import pytest

from ordy.grimp import ImportGraph, Layer, PackageDependency, Route
from ordy.grimp.exceptions import NoSuchContainer

Drawn = Callable[..., ImportGraph]
"""Draws a graph as a repository's files and opens it (`conftest.py`)."""

Asked = Sequence[Layer | str | set[str]]
"""Layers as a caller gives them."""

LEGAL = (
    ("mypackage.high.green", "mypackage.medium.orange"),
    ("mypackage.high.green", "mypackage.low.white.gamma"),
    ("mypackage.medium.orange", "mypackage.low.white"),
    ("mypackage.high.blue", "mypackage.utils"),
    ("mypackage.utils", "mypackage.medium.red"),
)
"""The imports of grimp's legal graph of three layers in one package."""

LAYERED = (
    "mypackage.high.green",
    "mypackage.high.yellow.alpha",
    "mypackage.medium.orange.beta",
    "mypackage.low.black",
)
"""The modules of that graph that no import names, with the packages above them."""

SIDED = (
    ("mypackage.high.green", "mypackage.foo.orange"),
    ("mypackage.high.green", "mypackage.low.white.gamma"),
    ("mypackage.foo.orange", "mypackage.low.white"),
    ("mypackage.high.blue", "mypackage.utils"),
    ("mypackage.utils", "mypackage.bar.brown"),
)
"""The imports of grimp's legal graph whose middle layer is `foo | bar`."""

SIDES = (
    "mypackage.high.yellow.alpha",
    "mypackage.foo.orange.beta",
    "mypackage.foo.red",
    "mypackage.bar.brown.beta",
    "mypackage.low.black",
)
"""The modules of that graph that no import names, with the packages above them."""

PACKAGES = (
    ("high.green", "medium.orange"),
    ("high.green", "low.white.gamma"),
    ("medium.orange", "low.white"),
    ("high.blue", "utils"),
    ("utils", "medium.red"),
)
"""The imports of grimp's legal graph whose layers are three packages."""

MIDDLES = (
    ("nickel",),
    ("bismuth", "gold"),
    ("iron", "gold.alpha", "plutonium.yellow.beta"),
    ("boron.purple", "iron", "boron.green", "boron.green.gamma"),
)
"""The middles of grimp's indirect routes, each module below the package of the test."""

CONTAINED = (("high", "medium", "low"), {"mypackage"})
"""The layers of the legal graph named within their container, and the container."""

WHOLE = ("mypackage.high", "mypackage.medium", "mypackage.low")
"""The same layers named whole."""

TWO = (
    ("one.high.yellow", "one.low.white.gamma"),
    ("one.high.brown", "one.utils"),
    ("one.utils", "one.medium.pink"),
    ("two.medium", "two.low"),
    ("two.medium.purple", "two.low"),
    ("two.medium", "two.low.black.epsilon"),
    ("two.medium.pink", "one.high.blue"),
)
"""The imports of grimp's legal graph of two containers."""

TWO_MODULES = (
    "one.high.green",
    "one.high.yellow.alpha",
    "one.medium.orange.beta",
    "one.medium.red",
    "one.low.black",
    "two.high.brown",
    "two.high.yellow.gamma",
    "two.medium.pink.delta",
)
"""The modules of that graph that no import names, with the packages above them."""


def under(package: str, names: Iterable[str]) -> list[str]:
    """Returns each of `names` below `package`."""
    return [f"{package}.{name}" for name in names]


def single(importer: str, imported: str, *chain: str) -> set[PackageDependency]:
    """Returns the one dependency of `importer` on `imported` by the one chain `chain`."""
    return {PackageDependency.new(importer, imported, {Route.single_chained(*chain)})}


def both(graph: ImportGraph) -> list[set[PackageDependency]]:
    """Returns the dependencies of the legal graph's layers, within their container and whole."""
    layers, containers = CONTAINED
    return [
        graph.find_illegal_dependencies_for_layers(layers, containers),
        graph.find_illegal_dependencies_for_layers(WHOLE),
    ]


def test_no_illegal_imports(drawn: Drawn) -> None:
    """A graph whose imports go down the layers breaks nothing.

    Scenario: grimp's legal graph of `high`, `medium` and `low` in
    `mypackage`; its layers within their container, and named whole.

    Expected behavior:
    - neither finds a dependency.
    """
    graph = drawn(LEGAL, LAYERED)

    assert both(graph) == [set(), set()]


@pytest.mark.parametrize(
    "importer", ["mypackage.medium", "mypackage.medium.orange", "mypackage.medium.orange.beta"]
)
@pytest.mark.parametrize(
    "imported", ["mypackage.high", "mypackage.high.yellow", "mypackage.high.yellow.alpha"]
)
def test_direct_illegal_within_one_package(drawn: Drawn, importer: str, imported: str) -> None:
    """An import up the layers is a dependency of the lower layer on the higher.

    Scenario: the legal graph, and a module of `medium` imports one of `high`.

    Expected behavior:
    - within the container and named whole, `medium` depends on `high` by
      that import alone.
    """
    graph = drawn([*LEGAL, (importer, imported)], LAYERED)

    expected = single("mypackage.medium", "mypackage.high", importer, imported)
    assert both(graph) == [expected, expected]


@pytest.mark.parametrize(
    "start", ["mypackage.medium", "mypackage.medium.orange", "mypackage.medium.orange.beta"]
)
@pytest.mark.parametrize(
    "end", ["mypackage.high", "mypackage.high.yellow", "mypackage.high.yellow.alpha"]
)
@pytest.mark.parametrize("middle", MIDDLES)
def test_indirect_illegal_within_one_package(
    drawn: Drawn, start: str, end: str, middle: tuple[str, ...]
) -> None:
    """A chain up the layers through modules of no layer is a dependency, its middle kept.

    Scenario: the legal graph, and a chain from a module of `medium` through
    modules of `mypackage` outside the layers to one of `high`.

    Expected behavior:
    - within the container and named whole, `medium` depends on `high` by
      the one route of that chain.
    """
    route = [start, *under("mypackage", middle), end]
    graph = drawn([*LEGAL, *itertools.pairwise(route)], LAYERED)

    expected = {
        PackageDependency.new(
            "mypackage.medium",
            "mypackage.high",
            {Route.new(heads={start}, middle=route[1:-1], tails={end})},
        )
    }
    assert both(graph) == [expected, expected]


def test_two_package_dependencies(drawn: Drawn) -> None:
    """Imports up two pairs of layers are two dependencies.

    Scenario: the legal graph; `low.white` imports `medium.orange.beta`, and
    `medium.orange` imports `high.green`.

    Expected behavior:
    - `low` depends on `medium`, and `medium` on `high`, each by its import.
    """
    graph = drawn(
        [
            *LEGAL,
            ("mypackage.low.white", "mypackage.medium.orange.beta"),
            ("mypackage.medium.orange", "mypackage.high.green"),
        ],
        LAYERED,
    )

    assert graph.find_illegal_dependencies_for_layers(WHOLE) == {
        PackageDependency.new(
            "mypackage.low",
            "mypackage.medium",
            {Route.single_chained("mypackage.low.white", "mypackage.medium.orange.beta")},
        ),
        PackageDependency.new(
            "mypackage.medium",
            "mypackage.high",
            {Route.single_chained("mypackage.medium.orange", "mypackage.high.green")},
        ),
    }


def test_multiple_illegal_routes_same_ends(drawn: Drawn) -> None:
    """Two chains between the same two modules are two routes.

    Scenario: the legal graph; `medium.orange` reaches `high.green` by
    `tungsten` and `copper`, and by `gold.delta`.

    Expected behavior:
    - `medium` depends on `high` by the two routes.
    """
    first = [
        "mypackage.medium.orange",
        "mypackage.tungsten",
        "mypackage.copper",
        "mypackage.high.green",
    ]
    second = ["mypackage.medium.orange", "mypackage.gold.delta", "mypackage.high.green"]
    graph = drawn([*LEGAL, *itertools.pairwise(first), *itertools.pairwise(second)], LAYERED)

    assert graph.find_illegal_dependencies_for_layers(WHOLE) == {
        PackageDependency.new(
            "mypackage.medium",
            "mypackage.high",
            {Route.single_chained(*first), Route.single_chained(*second)},
        )
    }


def test_multiple_illegal_routes_different_ends_in_same_layer(drawn: Drawn) -> None:
    """Two chains between other modules of the same two layers are two routes.

    Scenario: the legal graph; `medium.orange` reaches `high.green` by
    `tungsten` and `copper`, and `medium.orange.beta` reaches `high.yellow`
    by `gold.delta`.

    Expected behavior:
    - `medium` depends on `high` by the two routes.
    """
    first = [
        "mypackage.medium.orange",
        "mypackage.tungsten",
        "mypackage.copper",
        "mypackage.high.green",
    ]
    second = ["mypackage.medium.orange.beta", "mypackage.gold.delta", "mypackage.high.yellow"]
    graph = drawn([*LEGAL, *itertools.pairwise(first), *itertools.pairwise(second)], LAYERED)

    assert graph.find_illegal_dependencies_for_layers(WHOLE) == {
        PackageDependency.new(
            "mypackage.medium",
            "mypackage.high",
            {Route.single_chained(*first), Route.single_chained(*second)},
        )
    }


def test_illegal_route_with_extra_ends(drawn: Drawn) -> None:
    """Chains that share their middle are one route, its heads and tails gathered.

    Scenario: the legal graph; `medium.orange`, `medium.orange.beta` and
    `medium.red` import `tungsten`, which imports `copper`, which imports
    `high.green`, `high` and `high.yellow.alpha`.

    Expected behavior:
    - `medium` depends on `high` by one route through `tungsten` and
      `copper`, with the three heads and the three tails.
    """
    heads = {"mypackage.medium.orange", "mypackage.medium.orange.beta", "mypackage.medium.red"}
    tails = {"mypackage.high.green", "mypackage.high", "mypackage.high.yellow.alpha"}
    graph = drawn(
        [
            *LEGAL,
            *((head, "mypackage.tungsten") for head in sorted(heads)),
            ("mypackage.tungsten", "mypackage.copper"),
            *(("mypackage.copper", tail) for tail in sorted(tails)),
        ],
        LAYERED,
    )

    assert graph.find_illegal_dependencies_for_layers(WHOLE) == {
        PackageDependency.new(
            "mypackage.medium",
            "mypackage.high",
            {
                Route.new(
                    heads=heads, middle=("mypackage.tungsten", "mypackage.copper"), tails=tails
                )
            },
        )
    }


def test_finds_two_equal_routes(drawn: Drawn) -> None:
    """Two chains equally short are both routes.

    Scenario: `low.blue` reaches `high.green` by `a` and `b`, and by `c` and `d`.

    Expected behavior:
    - `low` depends on `high` by the two routes.
    """
    first = ["low.blue", "a", "b", "high.green"]
    second = ["low.blue", "c", "d", "high.green"]
    graph = drawn([*itertools.pairwise(first), *itertools.pairwise(second)])

    assert graph.find_illegal_dependencies_for_layers(("high", "low")) == {
        PackageDependency.new(
            "low", "high", {Route.single_chained(*first), Route.single_chained(*second)}
        )
    }


def test_longer_forked_routes_dont_appear(drawn: Drawn) -> None:
    """A longer fork of a chain is no route of its own.

    Scenario: `low.blue` reaches `high.green` by `a` and `b`; `a` reaches it
    too by `c` and `d`.

    Expected behavior:
    - `low` depends on `high` by the shorter route alone.
    """
    chain = ["low.blue", "a", "b", "high.green"]
    graph = drawn([*itertools.pairwise(chain), *itertools.pairwise(["a", "c", "d", "high.green"])])

    assert graph.find_illegal_dependencies_for_layers(("high", "low")) == single(
        "low", "high", *chain
    )


def test_demonstrate_nondeterminism_with_equal_length_forked_routes(drawn: Drawn) -> None:
    """Of two forks equally short, ordy gives one of the two that grimp may, and always the same.

    Scenario: `low.blue` imports `a`, which reaches `high.green` by `b`, and
    by `c`; the layers are asked twice.

    Expected behavior:
    - the dependency is by one of the two routes, as grimp's is;
    - both answers are the same.
    """
    graph = drawn(
        [("low.blue", "a"), ("a", "b"), ("b", "high.green"), ("a", "c"), ("c", "high.green")]
    )

    first = graph.find_illegal_dependencies_for_layers(("high", "low"))

    assert first in (
        single("low", "high", "low.blue", "a", "b", "high.green"),
        single("low", "high", "low.blue", "a", "c", "high.green"),
    )
    assert graph.find_illegal_dependencies_for_layers(("high", "low")) == first


def sided(graph: ImportGraph) -> list[set[PackageDependency]]:
    """Returns the dependencies of `high`, `foo | bar` and `low`, for each way to give the middle.

    Each way is asked within the container and named whole: an independent
    `Layer`, one not independent, a set, a frozenset, a tuple and a list.
    """
    kinds: tuple[Callable[[list[str]], object], ...] = (
        lambda names: Layer(*names),
        lambda names: Layer(*names, independent=False),
        set,
        frozenset,
        tuple,
        list,
    )
    found: list[set[PackageDependency]] = []
    for kind in kinds:
        within = cast("Asked", ("high", kind(["foo", "bar"]), "low"))
        whole = cast(
            "Asked", ("mypackage.high", kind(["mypackage.foo", "mypackage.bar"]), "mypackage.low")
        )
        found.append(graph.find_illegal_dependencies_for_layers(within, {"mypackage"}))
        found.append(graph.find_illegal_dependencies_for_layers(whole))
    return found


def test_no_illegal_imports_between_independent_layers(drawn: Drawn) -> None:
    """A graph whose siblings import nothing of each other breaks nothing.

    Scenario: grimp's legal graph of `high`, `foo | bar` and `low`; every
    way of giving the middle layer.

    Expected behavior:
    - none finds a dependency.
    """
    graph = drawn(SIDED, SIDES)

    assert sided(graph) == [set()] * 12


@pytest.mark.parametrize(
    "importer", ["mypackage.foo", "mypackage.foo.orange", "mypackage.foo.orange.beta"]
)
@pytest.mark.parametrize(
    "imported", ["mypackage.bar", "mypackage.bar.brown", "mypackage.bar.brown.beta"]
)
def test_direct_illegal_between_sibling_layers_iff_independent(
    drawn: Drawn, importer: str, imported: str
) -> None:
    """An import between siblings is a dependency where their layer is independent, and no other.

    Scenario: the legal graph of `foo | bar`, and a module of `foo` imports
    one of `bar`; every way of giving the middle layer.

    Expected behavior:
    - `foo` depends on `bar` by that import, where the layer is a `Layer`
      by default, a set, a frozenset, a tuple or a list;
    - no dependency where the layer is a `Layer` not independent.
    """
    graph = drawn([*SIDED, (importer, imported)], SIDES)

    expected = single("mypackage.foo", "mypackage.bar", importer, imported)
    assert sided(graph) == [expected] * 2 + [set()] * 2 + [expected] * 8


@pytest.mark.parametrize(
    "start", ["mypackage.foo", "mypackage.foo.orange", "mypackage.foo.orange.beta"]
)
@pytest.mark.parametrize(
    "end", ["mypackage.bar", "mypackage.bar.brown", "mypackage.bar.brown.beta"]
)
@pytest.mark.parametrize("middle", MIDDLES)
def test_indirect_illegal_between_independent_layers(
    drawn: Drawn, start: str, end: str, middle: tuple[str, ...]
) -> None:
    """A chain between siblings through modules of no layer is a dependency, its middle kept.

    Scenario: the legal graph of `foo | bar`, and a chain from a module of
    `foo` through modules of `mypackage` outside the layers to one of `bar`.

    Expected behavior:
    - within the container and named whole, `foo` depends on `bar` by the
      one route of that chain.
    """
    route = [start, *under("mypackage", middle), end]
    graph = drawn([*SIDED, *itertools.pairwise(route)], SIDES)

    expected = {
        PackageDependency.new(
            "mypackage.foo",
            "mypackage.bar",
            {Route.new(heads={start}, middle=route[1:-1], tails={end})},
        )
    }
    assert sided(graph)[4:6] == [expected, expected]


@pytest.mark.parametrize("blue", ["mypackage.blue", "mypackage.blue.alpha"])
@pytest.mark.parametrize("green", ["mypackage.green", "mypackage.green.beta"])
@pytest.mark.parametrize("yellow", ["mypackage.yellow", "mypackage.yellow.gamma"])
def test_chains_via_other_independent_modules_are_not_included(
    drawn: Drawn, blue: str, green: str, yellow: str
) -> None:
    """A chain through a third sibling is no dependency of the two at its ends.

    Scenario: in `mypackage`, the layers `high`, `blue | green | yellow` and
    `low`; a module of `blue` imports one of `green`, and one of `yellow`
    one of `blue`.

    Expected behavior:
    - `blue` depends on `green`, and `yellow` on `blue`, each by its import;
    - `yellow` does not depend on `green` through `blue`.
    """
    modules = [
        "mypackage.high",
        "mypackage.blue.beta.foo",
        "mypackage.yellow.delta",
        "mypackage.low",
    ]
    graph = drawn([(blue, green), (yellow, blue)], [*modules, blue, green, yellow])

    assert graph.find_illegal_dependencies_for_layers(
        ("high", {"blue", "green", "yellow"}, "low"), {"mypackage"}
    ) == {
        PackageDependency.new(
            "mypackage.blue", "mypackage.green", {Route.single_chained(blue, green)}
        ),
        PackageDependency.new(
            "mypackage.yellow", "mypackage.blue", {Route.single_chained(yellow, blue)}
        ),
    }


@pytest.mark.parametrize("importer", ["medium", "medium.orange", "medium.orange.beta"])
@pytest.mark.parametrize("imported", ["high", "high.yellow", "high.yellow.alpha"])
def test_direct_illegal_across_two_packages(drawn: Drawn, importer: str, imported: str) -> None:
    """An import up layers that are root packages is a dependency.

    Scenario: grimp's legal graph of the root packages `high`, `medium` and
    `low`, and a module of `medium` imports one of `high`.

    Expected behavior:
    - `medium` depends on `high` by that import alone.
    """
    graph = drawn(
        [*PACKAGES, (importer, imported)], ["high.yellow.alpha", "medium.orange.beta", "low.black"]
    )

    assert graph.find_illegal_dependencies_for_layers(("high", "medium", "low")) == single(
        "medium", "high", importer, imported
    )


@pytest.mark.parametrize("start", ["medium", "medium.orange", "medium.orange.beta"])
@pytest.mark.parametrize("end", ["high", "high.yellow", "high.yellow.alpha"])
@pytest.mark.parametrize("middle", MIDDLES)
def test_indirect_illegal_across_two_packages(
    drawn: Drawn, start: str, end: str, middle: tuple[str, ...]
) -> None:
    """A chain up layers that are root packages, through other root packages, is a dependency.

    Scenario: the legal graph of the root packages, and a chain from a
    module of `medium` through modules of other root packages to one of
    `high`.

    Expected behavior:
    - `medium` depends on `high` by the one route of that chain.
    """
    route = [start, *middle, end]
    graph = drawn(
        [*PACKAGES, *itertools.pairwise(route)],
        ["high.yellow.alpha", "medium.orange.beta", "low.black"],
    )

    assert graph.find_illegal_dependencies_for_layers(("high", "medium", "low")) == {
        PackageDependency.new(
            "medium", "high", {Route.new(heads={start}, middle=middle, tails={end})}
        )
    }


def test_no_illegal_imports_in_two_containers(drawn: Drawn) -> None:
    """Imports down the layers of each of two containers break nothing.

    Scenario: grimp's legal graph of `high`, `medium` and `low` in `one` and
    in `two`, `two.medium.pink` importing `one.high.blue` across them.

    Expected behavior:
    - no dependency.
    """
    graph = drawn(TWO, TWO_MODULES)

    assert (
        graph.find_illegal_dependencies_for_layers(("high", "medium", "low"), {"one", "two"})
        == set()
    )


def test_multiple_illegal_imports(drawn: Drawn) -> None:
    """Each container's layers are judged apart, chains through the other container kept.

    Scenario: the legal graph of two containers; `one.low.white` imports
    `one.high.green`, `one.high.brown` and `two.medium.pink`, which imports
    `one.high.green`; `two.medium.pink.delta` imports `two.high.yellow.gamma`.

    Expected behavior:
    - `one.low` depends on `one.high` by its two imports and by a route
      through `two.medium.pink`, to `one.high.green` and `one.high.blue`;
    - `two.medium` depends on `two.high` by its import.
    """
    graph = drawn(
        [
            *TWO,
            ("one.low.white", "one.high.green"),
            ("one.low.white", "two.medium.pink"),
            ("two.medium.pink", "one.high.green"),
            ("one.low.white", "one.high.brown"),
            ("two.medium.pink.delta", "two.high.yellow.gamma"),
        ],
        TWO_MODULES,
    )

    assert graph.find_illegal_dependencies_for_layers(
        ("high", "medium", "low"), {"one", "two"}
    ) == {
        PackageDependency.new(
            "one.low",
            "one.high",
            {
                Route.single_chained("one.low.white", "one.high.green"),
                Route.single_chained("one.low.white", "one.high.brown"),
                Route.new(
                    heads={"one.low.white"},
                    middle=("two.medium.pink",),
                    tails={"one.high.green", "one.high.blue"},
                ),
            },
        ),
        PackageDependency.new(
            "two.medium",
            "two.high",
            {Route.single_chained("two.medium.pink.delta", "two.high.yellow.gamma")},
        ),
    }


@pytest.mark.parametrize(("missing", "held"), [("one", "two"), ("two", "one")])
def test_single_missing_container(drawn: Drawn, missing: str, held: str) -> None:
    """A container that the graph does not hold is refused.

    Scenario: the graph of one of `one` and `two`; layers in both are asked.

    Expected behavior:
    - `NoSuchContainer` is raised, in grimp's words.
    """
    graph = drawn(modules=[held])

    with pytest.raises(NoSuchContainer, match=re.escape(f"Container {missing} does not exist.")):
        graph.find_illegal_dependencies_for_layers(("high", "medium", "low"), {"one", "two"})


@pytest.mark.parametrize(
    ("layers", "named"),
    [
        (("mypackage.foo", "mypackage.bar", "mypackage.foo"), "'mypackage.foo'"),
        ((Layer("high", "shared"), Layer("shared", "low")), "'shared'"),
        (
            (
                Layer("one", "blue"),
                Layer("blue", "two", "three", "yellow"),
                Layer("green", "four", "green"),
                Layer("five"),
                Layer("red"),
                Layer("yellow"),
                Layer("red"),
            ),
            "'blue', 'red', 'yellow'",
        ),
    ],
)
def test_module_in_multiple_layers_raises_value_error(
    drawn: Drawn, layers: Asked, named: str
) -> None:
    """Layers that name a module twice are refused, each such module named once.

    Scenario: a module named in two layers; one shared by two layers of
    siblings; three named twice, and one named twice within one layer.

    Expected behavior:
    - `ValueError` is raised, naming the modules in more than one layer by
      name, in grimp's words.
    """
    graph = drawn(modules=["mypackage.foo", "mypackage.bar"])
    words = (
        f"Modules can only belong to one layer, but the following appear in more than one: {named}."
    )

    with pytest.raises(ValueError, match=re.escape(words)):
        graph.find_illegal_dependencies_for_layers(layers)


def test_missing_layer_is_ignored_with_single_or_no_container(drawn: Drawn) -> None:
    """A layer that the graph does not hold is passed over.

    Scenario: in `mypackage`, `medium.blue` imports `high.green`; there is no `low`.

    Expected behavior:
    - within the container and named whole, `medium` depends on `high` by
      that import.
    """
    graph = drawn([("mypackage.medium.blue", "mypackage.high.green")])

    expected = single(
        "mypackage.medium", "mypackage.high", "mypackage.medium.blue", "mypackage.high.green"
    )
    assert both(graph) == [expected, expected]


def test_missing_layer_is_ignored_with_multiple_containers(drawn: Drawn) -> None:
    """A container that holds none of the layers is passed over.

    Scenario: the containers `one`, empty, and `two`, in which `medium.blue`
    imports `high.green`; there is no `low`.

    Expected behavior:
    - `two.medium` depends on `two.high` by that import.
    """
    graph = drawn([("two.medium.blue", "two.high.green")], ["one"])

    assert graph.find_illegal_dependencies_for_layers(
        ("high", "medium", "low"), {"one", "two"}
    ) == single("two.medium", "two.high", "two.medium.blue", "two.high.green")


def stacked(drawn: Drawn, layers: Sequence[Layer], more: Iterable[tuple[str, str]]) -> ImportGraph:
    """Returns the graph of a module for each of `layers`, each importing the next, and `more`."""
    modules = [next(iter(layer.module_tails)) for layer in layers]
    return drawn([*itertools.pairwise(modules), *more])


CLOSED_ONE = (
    Layer("highest"),
    Layer("high"),
    Layer("mid", closed=True),
    Layer("low"),
    Layer("lowest"),
)
"""grimp's five layers of which the middle one is closed."""

CLOSED_TWO = (
    Layer("highest"),
    Layer("high", closed=True),
    Layer("mid"),
    Layer("low", closed=True),
    Layer("lowest"),
)
"""grimp's five layers of which two apart are closed."""

CLOSED_PAIR = (
    Layer("high"),
    Layer("mid_high", closed=True),
    Layer("mid_low", closed=True),
    Layer("low"),
)
"""grimp's four layers of which the middle two are closed."""


@pytest.mark.parametrize(
    ("layers", "importer", "imported", "allowed"),
    [
        (CLOSED_ONE, "highest", "high", True),
        (CLOSED_ONE, "highest", "mid", True),
        (CLOSED_ONE, "mid", "lowest", True),
        (CLOSED_ONE, "highest", "low", False),
        (CLOSED_ONE, "highest", "lowest", False),
        (CLOSED_ONE, "high", "low", False),
        (CLOSED_ONE, "high", "lowest", False),
        (CLOSED_TWO, "highest", "high", True),
        (CLOSED_TWO, "highest", "mid", False),
        (CLOSED_TWO, "highest", "low", False),
        (CLOSED_TWO, "highest", "lowest", False),
        (CLOSED_TWO, "high", "mid", True),
        (CLOSED_TWO, "high", "low", True),
        (CLOSED_TWO, "high", "lowest", False),
        (CLOSED_TWO, "mid", "low", True),
        (CLOSED_TWO, "mid", "lowest", False),
        (CLOSED_TWO, "low", "lowest", True),
        (CLOSED_PAIR, "high", "mid_high", True),
        (CLOSED_PAIR, "high", "mid_low", False),
        (CLOSED_PAIR, "high", "low", False),
        (CLOSED_PAIR, "mid_high", "mid_low", True),
        (CLOSED_PAIR, "mid_high", "low", False),
        (CLOSED_PAIR, "mid_low", "low", True),
    ],
)
def test_closed_layers(
    drawn: Drawn, *, layers: Sequence[Layer], importer: str, imported: str, allowed: bool
) -> None:
    """An import from above a closed layer to below it is a dependency.

    Scenario: grimp's layers of one closed layer, of two closed layers apart
    and of two closed layers in turn, each a module importing the next, and
    one import more.

    Expected behavior:
    - an import past a closed layer is a dependency by that import alone;
    - an import to a closed layer, or within the layers it closes, is none.
    """
    graph = stacked(drawn, layers, [(importer, imported)])

    found = graph.find_illegal_dependencies_for_layers(layers)

    assert found == (set() if allowed else single(importer, imported, importer, imported))


def test_indirect_import_cannot_bypass_closed_layer(drawn: Drawn) -> None:
    """A chain past a closed layer through a module of no layer is a dependency.

    Scenario: the layers `high`, `mid` closed and `low`; `high` imports
    `other`, which imports `low`.

    Expected behavior:
    - `high` depends on `low` by the route through `other`.
    """
    layers = (Layer("high"), Layer("mid", closed=True), Layer("low"))
    graph = stacked(drawn, layers, [("high", "other"), ("other", "low")])

    assert graph.find_illegal_dependencies_for_layers(layers) == single(
        "high", "low", "high", "other", "low"
    )
