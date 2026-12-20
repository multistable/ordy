# SPDX-License-Identifier: MIT OR Apache-2.0
"""grimp 3.20's `tests/functional/test_build_and_use_graph.py`, over grimp's test package.

Each test commits the files of grimp's `tests/assets/testpackage`, as the
repository's copy of grimp holds them, and builds its graph with
`build_graph`. grimp's tests that change the graph do not apply, as the
ledger says.
"""

from collections.abc import Callable
from pathlib import Path

import pytest

from ordy.grimp import ImportGraph, build_graph

Opened = Callable[[dict[str, str]], Path]
"""Commits files in a repository that the current folder is the top of (`conftest.py`)."""

ASSETS = Path(__file__).resolve().parents[3] / "upstream" / "grimp" / "tests" / "assets"
"""The copy of grimp's test files."""

PACKAGE = "testpackage"
"""grimp's test package."""


@pytest.fixture(name="built")
def built_fixture(opened: Opened) -> Callable[..., ImportGraph]:
    """Returns the function that builds the graph of grimp's test package, as committed."""
    opened(
        {
            str(path.relative_to(ASSETS)): path.read_text(encoding="utf-8")
            for path in sorted((ASSETS / PACKAGE).rglob("*.py"))
        }
    )

    def built(*, exclude_type_checking_imports: bool = False) -> ImportGraph:
        return build_graph(
            PACKAGE, cache_dir=None, exclude_type_checking_imports=exclude_type_checking_imports
        )

    return built


Built = Callable[..., ImportGraph]
"""Builds the graph of grimp's test package."""


def test_modules(built: Built) -> None:
    """The graph holds each module of the package, and not a file whose name holds a dot.

    Scenario: grimp's test package, with its file `dotted.module.py`.

    Expected behavior:
    - the modules are grimp's sixteen.
    """
    assert built().modules == {
        "testpackage",
        "testpackage.one",
        "testpackage.one.alpha",
        "testpackage.one.beta",
        "testpackage.one.gamma",
        "testpackage.one.delta",
        "testpackage.one.delta.blue",
        "testpackage.two",
        "testpackage.two.alpha",
        "testpackage.two.beta",
        "testpackage.two.gamma",
        "testpackage.utils",
        "testpackage.three",
        "testpackage.three.beta",
        "testpackage.three.gamma",
        "testpackage.three.alpha",
    }


def test_find_children(built: Built) -> None:
    """A package's children are the modules one level below it.

    Scenario: grimp's test package; the children of `testpackage.one`.

    Expected behavior:
    - they are `alpha`, `beta`, `gamma` and `delta`.
    """
    assert built().find_children("testpackage.one") == {
        "testpackage.one.alpha",
        "testpackage.one.beta",
        "testpackage.one.gamma",
        "testpackage.one.delta",
    }


def test_find_descendants(built: Built) -> None:
    """A package's descendants are every module below it.

    Scenario: grimp's test package; the descendants of `testpackage.one`.

    Expected behavior:
    - they are its children and `delta.blue`.
    """
    assert built().find_descendants("testpackage.one") == {
        "testpackage.one.alpha",
        "testpackage.one.beta",
        "testpackage.one.gamma",
        "testpackage.one.delta",
        "testpackage.one.delta.blue",
    }


def test_find_modules_directly_imported_by(built: Built) -> None:
    """A module's imports are those of its statements, one within a function among them.

    Scenario: grimp's test package; `utils` imports `one`, and `two.alpha`
    within a function.

    Expected behavior:
    - the modules that `utils` imports are `one` and `two.alpha`.
    """
    assert built().find_modules_directly_imported_by("testpackage.utils") == {
        "testpackage.one",
        "testpackage.two.alpha",
    }


def test_find_modules_that_directly_import(built: Built) -> None:
    """The modules that import a module are those whose statements name it, relative or absolute.

    Scenario: grimp's test package; the modules that import `one.alpha`.

    Expected behavior:
    - they are grimp's six.
    """
    assert built().find_modules_that_directly_import("testpackage.one.alpha") == {
        "testpackage.one.beta",
        "testpackage.two.alpha",
        "testpackage.two.beta",
        "testpackage.three",
        "testpackage.three.alpha",
        "testpackage.three.beta",
    }


def test_direct_import_exists(built: Built) -> None:
    """A direct import exists where a statement makes it, one under `TYPE_CHECKING` among them.

    Scenario: grimp's test package.

    Expected behavior:
    - `one.alpha` does not import `two.alpha`;
    - `two.alpha` imports `one.alpha`, and `one.beta` imports `two.alpha`.
    """
    graph = built()

    assert (
        graph.direct_import_exists(
            importer="testpackage.one.alpha", imported="testpackage.two.alpha"
        )
        is False
    )
    assert (
        graph.direct_import_exists(
            importer="testpackage.two.alpha", imported="testpackage.one.alpha"
        )
        is True
    )
    assert (
        graph.direct_import_exists(
            importer="testpackage.one.beta", imported="testpackage.two.alpha"
        )
        is True
    )


def test_get_import_details(built: Built) -> None:
    """An import's details are its line, with no text and no word of laziness.

    Scenario: grimp's test package; `utils` imports `two.alpha` on line 5.

    Expected behavior:
    - the details are the one item at line 5, its text and laziness `None`
      where grimp gives `from .two import alpha` and `False`.
    """
    assert built().get_import_details(
        importer="testpackage.utils", imported="testpackage.two.alpha"
    ) == [
        {
            "importer": "testpackage.utils",
            "imported": "testpackage.two.alpha",
            "line_number": 5,
            "line_contents": None,
            "is_lazy": None,
        }
    ]


def test_as_packages_false(built: Built) -> None:
    """A chain exists along the imports, not against them.

    Scenario: grimp's test package.

    Expected behavior:
    - no chain from `one.alpha` to `utils`; one from `utils` to `one.alpha`.
    """
    graph = built()

    assert (
        graph.chain_exists(importer="testpackage.one.alpha", imported="testpackage.utils") is False
    )
    assert (
        graph.chain_exists(importer="testpackage.utils", imported="testpackage.one.alpha") is True
    )


def test_as_packages_true(built: Built) -> None:
    """As packages, a chain exists from `utils` to `one`, and none back.

    Scenario: grimp's test package.

    Expected behavior:
    - a chain from `utils` to `one`; none from `one` to `utils`.
    """
    graph = built()

    assert graph.chain_exists(
        importer="testpackage.utils", imported="testpackage.one", as_packages=True
    )
    assert not graph.chain_exists(
        importer="testpackage.one", imported="testpackage.utils", as_packages=True
    )


def test_find_shortest_chain(built: Built) -> None:
    """The shortest chain from `utils` to `one.alpha` passes through `two.alpha`.

    Scenario: grimp's test package.

    Expected behavior:
    - the chain is `utils`, `two.alpha`, `one.alpha`.
    """
    assert built().find_shortest_chain(
        importer="testpackage.utils", imported="testpackage.one.alpha"
    ) == (
        "testpackage.utils",
        "testpackage.two.alpha",
        "testpackage.one.alpha",
    )


AS_PACKAGES = {
    ("testpackage.three", "testpackage.one.alpha"),
    ("testpackage.three.alpha", "testpackage.one.alpha"),
    ("testpackage.three.beta", "testpackage.one.alpha"),
    (
        "testpackage.three.gamma",
        "testpackage.utils",
        "testpackage.two.alpha",
        "testpackage.one.alpha",
    ),
}
"""The chains from `three` to `one.alpha`, as packages."""


@pytest.mark.parametrize(
    ("as_packages", "expected"),
    [
        (True, AS_PACKAGES),
        (False, {("testpackage.three", "testpackage.one.alpha")}),
        (None, AS_PACKAGES),
    ],
)
def test_find_shortest_chains(
    built: Built, *, as_packages: bool | None, expected: set[tuple[str, ...]]
) -> None:
    """The shortest chains are taken as packages by default.

    Scenario: grimp's test package; the chains from `three` to `one.alpha`,
    as packages, as modules, and by default.

    Expected behavior:
    - as packages and by default, a chain from each module of `three`;
    - as modules, the one import of `three`.
    """
    graph = built()

    if as_packages is None:
        found = graph.find_shortest_chains(
            importer="testpackage.three", imported="testpackage.one.alpha"
        )
    else:
        found = graph.find_shortest_chains(
            importer="testpackage.three", imported="testpackage.one.alpha", as_packages=as_packages
        )

    assert found == expected


def test_downstream_as_package_false(built: Built) -> None:
    """The modules downstream of `one.alpha` are every module that reaches it.

    Scenario: grimp's test package.

    Expected behavior:
    - they are grimp's ten.
    """
    assert built().find_downstream_modules("testpackage.one.alpha") == {
        "testpackage.one.beta",
        "testpackage.one.gamma",
        "testpackage.two.alpha",
        "testpackage.two.beta",
        "testpackage.two.gamma",
        "testpackage.utils",
        "testpackage.three.beta",
        "testpackage.three",
        "testpackage.three.alpha",
        "testpackage.three.gamma",
    }


def test_downstream_as_package_true(built: Built) -> None:
    """The modules downstream of a package leave its own modules out.

    Scenario: grimp's test package; downstream of `one`, as a package.

    Expected behavior:
    - they are grimp's eight.
    """
    assert built().find_downstream_modules("testpackage.one", as_package=True) == {
        "testpackage.two.alpha",
        "testpackage.two.beta",
        "testpackage.two.gamma",
        "testpackage.utils",
        "testpackage.three.beta",
        "testpackage.three",
        "testpackage.three.alpha",
        "testpackage.three.gamma",
    }


def test_upstream_as_package_false(built: Built) -> None:
    """The modules upstream of a module are those it reaches.

    Scenario: grimp's test package.

    Expected behavior:
    - none upstream of `one.alpha`; `one`, `two.alpha` and `one.alpha`
      upstream of `utils`.
    """
    graph = built()

    assert graph.find_upstream_modules("testpackage.one.alpha") == set()
    assert graph.find_upstream_modules("testpackage.utils") == {
        "testpackage.one",
        "testpackage.two.alpha",
        "testpackage.one.alpha",
    }


def test_upstream_as_package_true(built: Built) -> None:
    """The modules upstream of a package are those its modules reach, its own left out.

    Scenario: grimp's test package; upstream of `two`, as a package.

    Expected behavior:
    - they are `one.alpha`, `utils` and `one`.
    """
    assert built().find_upstream_modules("testpackage.two", as_package=True) == {
        "testpackage.one.alpha",
        "testpackage.utils",
        "testpackage.one",
    }


@pytest.mark.parametrize("exclude", [False, True])
def test_exclude_type_checking_imports(built: Built, *, exclude: bool) -> None:
    """An import under `TYPE_CHECKING` is left out where asked.

    Scenario: grimp's test package, built with and without the imports
    under `TYPE_CHECKING`; `one.beta` imports `two.alpha` under it.

    Expected behavior:
    - the import exists where they are kept, and not where they are left out.
    """
    graph = built(exclude_type_checking_imports=exclude)

    assert graph.direct_import_exists(
        importer="testpackage.one.beta", imported="testpackage.two.alpha"
    ) is (not exclude)
