# SPDX-License-Identifier: MIT OR Apache-2.0
"""The face of `ordy.grimp`: grimp 3.20's names, parameters and defaults, and no change.

grimp's parameters are written here as grimp 3.20's `ImportGraph` and
`build_graph` declare them, so that a caller's code reads as it did with
grimp, by position and by keyword.
"""

import inspect
from collections.abc import Callable

import pytest

import ordy.grimp
from ordy.grimp import ImportGraph, build_graph

Drawn = Callable[..., ImportGraph]
"""Draws a graph as a repository's files and opens it (`conftest.py`)."""

READING = {
    "find_matching_modules": "expression",
    "is_module_squashed": "module",
    "count_imports": "",
    "find_children": "module",
    "find_descendants": "module",
    "direct_import_exists": "*, importer, imported, as_packages=False",
    "find_modules_directly_imported_by": "module, as_package=False",
    "find_modules_that_directly_import": "module, as_package=False",
    "get_import_details": "*, importer, imported",
    "find_matching_direct_imports": "import_expression",
    "find_downstream_modules": "module, as_package=False",
    "find_upstream_modules": "module, as_package=False",
    "find_shortest_chain": "importer, imported, as_packages=False",
    "find_shortest_chains": "importer, imported, as_packages=True",
    "chain_exists": "importer, imported, as_packages=False",
    "find_illegal_dependencies_for_layers": "layers, containers=None",
    "nominate_cycle_breakers": "package, *additional_packages",
}
"""grimp 3.20's methods that read a graph, each with its parameters after `self`."""

CHANGING = ("add_module", "remove_module", "squash_module", "add_import", "remove_import")
"""grimp 3.20's methods that change a graph."""


def parameters(function: Callable[..., object], skipped: int) -> str:
    """Returns the parameters of `function` past its first `skipped`, as grimp writes them."""
    written: list[str] = []
    starred = False
    for parameter in list(inspect.signature(function).parameters.values())[skipped:]:
        if parameter.kind is parameter.VAR_POSITIONAL:
            starred = True
            written.append(f"*{parameter.name}")
            continue
        if parameter.kind is parameter.KEYWORD_ONLY and not starred:
            starred = True
            written.append("*")
        default = parameter.default
        if default is parameter.empty:
            written.append(parameter.name)
        else:
            shown = default.__name__ if isinstance(default, type) else repr(default)
            written.append(f"{parameter.name}={shown}")
    return ", ".join(written)


@pytest.mark.parametrize(("method", "expected"), sorted(READING.items()))
def test_each_reading_method_takes_grimp_s_parameters_and_defaults(
    method: str, expected: str
) -> None:
    """Each reading method takes grimp's parameters, in grimp's order and kinds, with its defaults.

    Scenario: each of grimp 3.20's reading methods of `ImportGraph`.

    Expected behavior:
    - its parameters after `self` are grimp's, keyword-only where grimp's
      are, `find_shortest_chains` alone taking packages by default.
    """
    assert parameters(getattr(ImportGraph, method), 1) == expected


def test_build_graph_takes_grimp_s_parameters_and_defaults() -> None:
    """`build_graph` takes grimp's parameters and defaults.

    Scenario: the signature of `build_graph`.

    Expected behavior:
    - it takes a package, others by position, and grimp's three options by
      keyword, the cache unsupplied by default.
    """
    assert parameters(build_graph, 0) == (
        "package_name, *additional_package_names, include_external_packages=False, "
        "exclude_type_checking_imports=False, cache_dir=NotSupplied"
    )


def test_the_module_exports_grimp_s_names() -> None:
    """The module exports grimp 3.20's names, and no other.

    Scenario: the module's `__all__`.

    Expected behavior:
    - it is grimp's nine names.
    """
    assert sorted(ordy.grimp.__all__) == [
        "DetailedImport",
        "DirectImport",
        "Import",
        "ImportGraph",
        "Layer",
        "Module",
        "PackageDependency",
        "Route",
        "build_graph",
    ]


@pytest.mark.parametrize("method", CHANGING)
def test_a_graph_has_no_method_that_changes_it(drawn: Drawn, method: str) -> None:
    """A graph never changes: grimp's methods that change one are absent.

    Scenario: a graph built, and each of grimp's methods that change one.

    Expected behavior:
    - neither the graph nor its class has the method.
    """
    graph = drawn(modules=["foo"])

    assert not hasattr(graph, method)
    assert not hasattr(ImportGraph, method)


def test_a_graph_takes_no_attribute(drawn: Drawn) -> None:
    """A graph takes no attribute of a caller's, so that it never changes.

    Scenario: a graph built; an attribute is set on it.

    Expected behavior:
    - the setting raises `AttributeError`.
    """
    graph = drawn(modules=["foo"])

    with pytest.raises(AttributeError):
        # pyright knows that the class is frozen: the test sets an attribute all the same.
        graph.held = graph.held  # pyright: ignore[reportAttributeAccessIssue]


def test_a_package_that_the_tree_does_not_hold_builds_no_graph(drawn: Drawn) -> None:
    """A root package that the tree's roots do not hold is refused, naming it.

    Scenario: a tree of the package `foo`; the graph of `nothere` is asked.

    Expected behavior:
    - `ValueError` is raised, naming `nothere`.
    """
    drawn(modules=["foo"])

    with pytest.raises(ValueError, match="nothere"):
        build_graph("nothere", cache_dir=None)


def test_a_profile_that_lists_only_some_of_its_roots_builds_no_graph() -> None:
    """A profile whose roots are listed in part builds no graph: a package may stand on another.

    Scenario: a profile whose roots used are listed in part, then one that
    lists them all.

    Expected behavior:
    - the first raises `ValueError`, saying that no graph is built;
    - the second gives the folders, in their order.
    """
    listed = [{"folder": "src", "source": "stated"}, {"folder": "lib", "source": "inferred"}]
    cut = {"roots": {"used": {"count": 2, "total": 101, "truncated": True, "roots": listed}}}
    whole = {"roots": {"used": {"count": 2, "total": 2, "truncated": False, "roots": listed}}}

    with pytest.raises(ValueError, match="no graph of its modules is built"):
        ordy.grimp.roots(cut)
    assert ordy.grimp.roots(whole) == ["src", "lib"]
