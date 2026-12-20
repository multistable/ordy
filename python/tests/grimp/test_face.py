# SPDX-License-Identifier: MIT OR Apache-2.0
"""The face of `ordy.grimp`: grimp 3.20's names, parameters and defaults, and no change.

grimp's parameters are written here as grimp 3.20's `ImportGraph` and
`build_graph` declare them, so that a caller's code reads as it did with
grimp, by position and by keyword.
"""

import inspect
from collections.abc import Callable
from pathlib import Path

import pytest

import ordy.grimp
from ordy.grimp import ImportGraph, build_graph

Drawn = Callable[..., ImportGraph]
"""Draws a graph as a repository's files and opens it (`conftest.py`)."""

Opened = Callable[[dict[str, str]], Path]
"""Commits files in the repository that the current folder is the top of (`conftest.py`)."""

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


def test_a_graph_s_public_names_are_grimp_s_and_the_graph_it_holds() -> None:
    """A graph's class names grimp's reading methods and `modules`, and the graph it holds alone.

    Scenario: the public names of the class, those that open with no `_`.

    Expected behavior:
    - they are grimp's reading methods, `modules`, and `held`, the graph
      that the extension module holds: no helper of the package's.
    """
    public = {name for name in dir(ImportGraph) if not name.startswith("_")}

    assert public == {*READING, "modules", "held"}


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


def test_a_relative_cache_folder_is_found_from_the_current_folder(
    opened: Opened, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A relative `cache_dir` is the folder that it names from the folder profiled, as grimp's is.

    Scenario: the program's own cache is a folder of the test's; the graph
    of a package is built with `cache_dir` `../kept`, from the repository's
    top.

    Expected behavior:
    - the program keeps its graph in `kept`, beside the repository, and
      nothing in its own cache.
    """
    default = tmp_path / "default"
    monkeypatch.setenv("ORDY_CACHE_DIR", str(default))
    opened({"pkg/__init__.py": ""})

    build_graph("pkg", cache_dir="../kept")

    assert any((tmp_path / "kept").iterdir())
    assert not default.exists()


def test_no_cache_folder_keeps_nothing_past_the_call(
    opened: Opened, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """With `cache_dir` `None` the program keeps no graph, and unsupplied, it keeps it in its own.

    Scenario: the program's own cache is a folder of the test's; the graph
    of a package is built with `cache_dir` `None`, then with none given.

    Expected behavior:
    - the first leaves the program's cache absent;
    - the second keeps a graph there.
    """
    default = tmp_path / "default"
    monkeypatch.setenv("ORDY_CACHE_DIR", str(default))
    opened({"pkg/__init__.py": ""})

    build_graph("pkg", cache_dir=None)
    kept_none = not default.exists()
    build_graph("pkg")

    assert kept_none
    assert any(default.iterdir())


@pytest.mark.parametrize("given", ["", False, 0, b"", []], ids=repr)
def test_a_cache_folder_that_reads_as_false_is_the_program_s_own(
    opened: Opened, tmp_path: Path, monkeypatch: pytest.MonkeyPatch, given: object
) -> None:
    """A `cache_dir` that Python reads as false is none given, as grimp reads it.

    Scenario: the program's own cache is a folder of the test's; the graph
    of a package is built with `cache_dir` `""`, and with each value that is
    no `str` and reads as false.

    Expected behavior:
    - the graph is built, and the program keeps it in its own cache.
    """
    default = tmp_path / "default"
    monkeypatch.setenv("ORDY_CACHE_DIR", str(default))
    opened({"pkg/__init__.py": ""})

    # grimp's signature takes a `str`: the test gives what grimp reads as none given.
    graph = build_graph("pkg", cache_dir=given)  # pyright: ignore[reportArgumentType]

    assert graph.modules == {"pkg"}
    assert any(default.iterdir())


@pytest.mark.parametrize(
    ("given", "named"), [(Path("kept"), type(Path()).__name__), (True, "bool"), (b"kept", "bytes")]
)
def test_a_cache_folder_that_is_no_text_is_refused(
    opened: Opened, given: object, named: str
) -> None:
    """A `cache_dir` that is no `str` and reads as true is refused with `TypeError`, as grimp's is.

    Scenario: the graph of a package is built with `cache_dir` a `Path`,
    `True` and bytes.

    Expected behavior:
    - `TypeError` is raised, naming the type given.
    """
    opened({"pkg/__init__.py": ""})

    with pytest.raises(TypeError, match=f"cache_dir must be a str, not {named}"):
        # grimp's signature takes a `str`: the test gives another type to see it refused.
        build_graph("pkg", cache_dir=given)  # pyright: ignore[reportArgumentType]


def test_a_cache_folder_that_cannot_be_written_builds_the_graph_all_the_same(
    opened: Opened, tmp_path: Path
) -> None:
    """A `cache_dir` that cannot be written keeps nothing, and the graph is built.

    Scenario: the graph of a package is built with `cache_dir` a folder that
    may not be written, then a file.

    Expected behavior:
    - each builds the graph, and leaves the folder empty and the file as it was.
    """
    opened({"pkg/__init__.py": ""})
    locked = tmp_path / "locked"
    locked.mkdir(mode=0o500)
    file = tmp_path / "file"
    file.write_text("kept", encoding="utf-8")

    in_locked = build_graph("pkg", cache_dir=str(locked))
    in_file = build_graph("pkg", cache_dir=str(file))

    assert (in_locked.modules, in_file.modules) == ({"pkg"}, {"pkg"})
    assert list(locked.iterdir()) == []
    assert file.read_text(encoding="utf-8") == "kept"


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
