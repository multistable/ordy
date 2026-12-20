# SPDX-License-Identifier: MIT OR Apache-2.0
"""The tests of `ordy.native`, and of the extension module against its stub."""

import ast
import importlib
import pkgutil
import re
import sys
import sysconfig
from collections.abc import Callable
from importlib import resources
from pathlib import Path
from typing import Final

import pytest

import ordy
from ordy import native
from ordy.native import agree, built
from ordy.version import spelled

IMPORTED: Final = (
    "ordy",
    *sorted(
        f"ordy.{found.name}"
        for found in pkgutil.iter_modules(ordy.__path__)
        if not found.name.startswith("_") and found.name != "native"
    ),
)
"""The package, and each module that its folder holds but the extension module and its loader."""


def declared(stub: str) -> set[str]:
    """Returns the names that the text of a stub declares at its top."""
    names: set[str] = set()
    for node in ast.parse(stub).body:
        if isinstance(node, ast.FunctionDef | ast.AsyncFunctionDef | ast.ClassDef):
            names.add(node.name)
        elif isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name):
            names.add(node.target.id)
    return names


def test_the_extension_module_was_built_from_the_workspace_s_version(
    workspace_version: str,
) -> None:
    """The extension module states the version of the workspace it was built from.

    Scenario: the version is read from its one home, the workspace's manifest,
    and then asked of the extension module that the package loaded.

    Expected behavior:
    - the extension module states the version that the manifest states.
    """
    assert built() == workspace_version


def test_an_extension_module_built_from_the_package_s_version_is_accepted(
    workspace_version: str,
) -> None:
    """An extension module built from the package's own version is accepted.

    Scenario: the package holds the version that the workspace's manifest
    states against its own version; then `0.2.0` against a package of
    `0.2.0`, and `0.2.0-alpha.1`, as Cargo spells it, against a package of
    `0.2.0a1`, as Python's index spells it.

    Expected behavior:
    - none raises, and each returns `None`.
    """
    assert agree(workspace_version) is None
    assert agree("0.2.0", package="0.2.0") is None
    assert agree("0.2.0-alpha.1", package="0.2.0a1") is None


@pytest.mark.parametrize(
    ("module", "package"),
    [
        ("0.1.1", "0.1.0"),
        ("0.1.0", "0.2.0"),
        ("0.2.0-alpha.2", "0.2.0a1"),
        ("0.2.0-alpha.1", "0.2.0"),
        ("0.2.0a1", "0.2.0-alpha.1"),
    ],
)
def test_an_extension_module_built_from_another_version_is_refused(
    module: str, package: str
) -> None:
    """An extension module built from another version than the package's is refused.

    Scenario: a package of `0.1.0` holds an extension module built from
    `0.1.1`, and a package of `0.2.0` one built from `0.1.0`; then a package
    of `0.2.0a1` one built from `0.2.0-alpha.2`, a package of `0.2.0` one
    built from `0.2.0-alpha.1`, and a package that states `0.2.0-alpha.1`, in
    Cargo's spelling, one built from `0.2.0a1`.

    Expected behavior:
    - each raises `ImportError`, whose message names both versions and says
      what to do.
    """
    message = (
        f"The extension module was built from version `{module}`, and the package is "
        f"version `{package}`. Install the two from one build."
    )
    with pytest.raises(ImportError, match=f"^{re.escape(message)}$"):
        agree(module, package)


def test_the_stub_declares_exactly_the_names_that_the_extension_module_has() -> None:
    """The stub declares exactly the names that the loaded extension module has.

    Scenario: the names that the stub `_native.pyi` declares at its top are
    read from the stub as the installed package holds it, and the public
    names from the extension module that Python loaded.

    Expected behavior:
    - the stub declares `version`, `graph`, `Graph`, `ModuleGraph`,
      `decision` and `Decision`, and nothing else;
    - the extension module has those six names, and no other public one.
    """
    stub = resources.files("ordy").joinpath("_native.pyi").read_text(encoding="utf-8")
    module = importlib.import_module("ordy._native")

    typed = declared(stub)
    loaded = {name for name in dir(module) if not name.startswith("_")}

    assert typed == {"Decision", "Graph", "ModuleGraph", "decision", "graph", "version"}
    assert loaded == {"Decision", "Graph", "ModuleGraph", "decision", "graph", "version"}


def test_the_package_refuses_to_load_beside_an_extension_module_of_another_version(
    monkeypatch: pytest.MonkeyPatch, workspace_version: str
) -> None:
    """The package refuses to load an extension module built from another version.

    Scenario: the extension module that the package loaded is made to state
    `9.9.9`, and its loader, `ordy.native`, is loaded again; the package's
    own version is the one that the workspace's manifest states, as Python's
    index spells it.

    Expected behavior:
    - loading it raises `ImportError`, whose message names `9.9.9` and the
      workspace's version in Python's spelling, and says what to do.
    """
    module = importlib.import_module("ordy._native")
    monkeypatch.setattr(module, "version", lambda: "9.9.9")
    message = (
        "The extension module was built from version `9.9.9`, and the package is "
        f"version `{spelled(workspace_version)}`. Install the two from one build."
    )

    with pytest.raises(ImportError, match=f"^{re.escape(message)}$"):
        importlib.reload(native)


def test_loading_the_extension_module_leaves_the_gil_as_the_interpreter_was_built() -> None:
    """Loading the extension module leaves the GIL as the interpreter was built.

    Scenario: the extension module is loaded, as importing the package loads
    it, and the interpreter is asked whether its GIL is enabled, beside
    whether it was built without one. A free-threaded interpreter enables the
    GIL when it loads a module that does not declare that it needs none; one
    built with the GIL keeps it, and Python before 3.13 has no way to ask, so
    it is taken to keep it. On an interpreter built with the GIL this test
    cannot fail; the release's workflow runs it on a free-threaded CPython
    3.15, with warnings as errors, where it can.

    Expected behavior:
    - the GIL is enabled exactly when the interpreter was built with one.
    """
    importlib.import_module("ordy._native")
    probe = getattr(sys, "_is_gil_enabled", None)
    enabled = True if probe is None else bool(probe())
    without = sysconfig.get_config_var("Py_GIL_DISABLED") == 1

    assert enabled is not without


@pytest.mark.parametrize("module", IMPORTED)
def test_importing_the_package_or_any_module_of_it_but_the_loader_loads_no_extension_module(
    module: str, fresh: Callable[[str, Path], str], tmp_path: Path
) -> None:
    """Importing the package, or any module of it but the loader, loads no extension module.

    Scenario: a fresh interpreter imports `module`: the package, or one of
    the modules that its folder holds, `ordy.graph` and `ordy.recorder`
    among them, but the extension module and `ordy.native`, which loads it.

    Expected behavior:
    - `ordy._native` is not among the modules that the interpreter holds.
    """
    printed = fresh(f"import sys, {module}; print('ordy._native' in sys.modules)", tmp_path)

    assert printed == "False\n"


@pytest.mark.parametrize("name", ordy.__all__)
def test_taking_a_name_of_the_package_loads_no_extension_module(
    name: str, fresh: Callable[[str, Path], str], tmp_path: Path
) -> None:
    """Taking a name of the package loads its module, and no extension module.

    Scenario: a fresh interpreter takes `name` from the package, as a caller
    imports it: `Graph`, `Refused` or `__version__`, each of which the
    package loads at its first use.

    Expected behavior:
    - `ordy._native` is not among the modules that the interpreter holds.
    """
    printed = fresh(
        f"import sys; from ordy import {name}; print('ordy._native' in sys.modules)", tmp_path
    )

    assert printed == "False\n"


def test_listing_the_package_s_names_loads_no_extension_module(
    fresh: Callable[[str, Path], str], tmp_path: Path
) -> None:
    """Listing the package's names, as `dir` does, loads no extension module.

    Scenario: a fresh interpreter imports the package and lists its names.

    Expected behavior:
    - the list holds each name of `ordy.__all__`;
    - `ordy._native` is not among the modules that the interpreter holds.
    """
    code = (
        "import sys, ordy; names = set(ordy.__all__)\n"
        "print(names <= set(dir(ordy)), 'ordy._native' in sys.modules)"
    )

    printed = fresh(code, tmp_path)

    assert printed == "True False\n"


def test_a_name_that_the_package_does_not_have_is_refused_by_python_and_by_pyright() -> None:
    """A name that the package does not have is refused by Python, and by pyright.

    Scenario: the misspelt `ordy.Grpah` is read, and `Nope` is imported from
    the package. Pyright, strict over this file in the member's stage, reports
    both, so that each suppression below is needed: were it to stop, as where
    it reads the package's `__getattr__`, the suppression would be
    unnecessary, which the stage refuses.

    Expected behavior:
    - reading `ordy.Grpah` raises `AttributeError`, which names it;
    - importing `Nope` raises `ImportError`, which names it.
    """
    unknown = re.escape("module 'ordy' has no attribute 'Grpah'")
    with pytest.raises(AttributeError, match=f"^{unknown}$"):
        # Pyright reports the misspelt name, and the test reads it all the same.
        ordy.Grpah  # noqa: B018  # pyright: ignore[reportAttributeAccessIssue, reportUnknownMemberType]

    unimported = re.escape("cannot import name 'Nope' from 'ordy'")
    with pytest.raises(ImportError, match=f"^{unimported}"):
        # Pyright reports the unknown name, and the test imports it all the same.
        from ordy import Nope  # noqa: F401, PLC0415  # pyright: ignore[reportAttributeAccessIssue, reportUnknownVariableType, reportUnusedImport]
