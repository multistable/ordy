# SPDX-License-Identifier: MIT OR Apache-2.0
"""What the ports of grimp's tests share: a graph drawn as a tree and opened through the program.

grimp's own tests build a graph by hand, `add_module` and `add_import`; the
ports write the same graph as the files of a repository of their own and
open it with `build_graph`, so that each runs the program, reads its file
and asks the extension module. A module with modules below it is a package,
a folder with `__init__.py`, and any other a file; each top-level name is a
root package, a package below the repository's top. `add_import(a, b)`
becomes `import b` in `a`'s file, and a squashed module, `add_module(m,
is_squashed=True)`, an external package that a module imports.

The program is the one that `cargo xtask verify` built from the tree and
names in `ORDY_TEST_PROGRAM`, recorded as the program of a distribution
`ordy` that the test installs first on Python's path.
"""

import os
import sys
from collections.abc import Callable, Iterable, Mapping
from pathlib import Path
from typing import Final

import pytest

from ordy.graph import SCRIPT
from ordy.grimp import ImportGraph, build_graph

TEST_PROGRAM: Final = "ORDY_TEST_PROGRAM"
"""The variable that names the program that the tree built, as the tests' stage gives it."""


def installed(site: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    """Installs in `site`, first on Python's path, a distribution whose program is the tree's.

    Raises:
        pytest.fail.Exception: no program was named, as where the test runs
            outside `cargo xtask verify` with no `ORDY_TEST_PROGRAM` given.

    """
    named = os.environ.get(TEST_PROGRAM)
    if not named or not Path(named).is_file():
        pytest.fail(
            f"`{TEST_PROGRAM}` names no program: run the tests through `cargo xtask verify`, "
            f"or name a program `ordy` built from this tree in it."
        )
    info = site / "ordy-0.0.0.dist-info"
    info.mkdir(parents=True)
    (info / "METADATA").write_text("Metadata-Version: 2.1\nName: ordy\nVersion: 0.0.0\n")
    program = Path(os.path.relpath(Path(named).resolve(), site)).as_posix()
    if Path(program).name != SCRIPT:
        pytest.fail(f"`{TEST_PROGRAM}` names `{named}`, which is no program named `{SCRIPT}`.")
    (info / "RECORD").write_text(f"ordy-0.0.0.dist-info/METADATA,,\n{program},,\n")
    monkeypatch.setattr(sys, "path", [str(site), *sys.path])


def files(
    imports: Iterable[tuple[str, str]],
    modules: Iterable[str],
    squashed: Iterable[str],
    lines: Mapping[tuple[str, str], int],
) -> tuple[dict[str, str], list[str]]:
    """Returns the files that hold the graph, by their paths, and its root packages.

    A squashed module that no import names is imported by the first module
    of the tree, since the graph holds an external package only where an
    import reaches it.
    """
    imports = list(imports)
    outside = set(squashed)
    named = {name for pair in imports for name in pair if name not in outside} | set(modules)
    held: set[str] = set()
    for name in named:
        parts = name.split(".")
        held.update(".".join(parts[:end]) for end in range(1, len(parts) + 1))
    packages = {name.rpartition(".")[0] for name in held if "." in name} | {
        name for name in held if "." not in name
    }
    statements: dict[str, dict[int, str]] = {name: {} for name in held}
    reached = {imported for _, imported in imports}
    first = min(held)
    imports += [(first, name) for name in sorted(outside - reached)]
    for importer, imported in imports:
        written = statements[importer]
        line = lines.get((importer, imported), max(written, default=0) + 1)
        written[line] = f"import {imported}"
    texts: dict[str, str] = {}
    for name in held:
        folder = name.replace(".", "/")
        path = f"{folder}/__init__.py" if name in packages else f"{folder}.py"
        written = statements[name]
        last = max(written, default=0)
        texts[path] = "".join(f"{written.get(line, '#')}\n" for line in range(1, last + 1))
    return texts, sorted({name.split(".")[0] for name in held})


Committed = Callable[[Path, dict[str, str]], str]
"""Writes files and commits them in a new repository, as the tests' `commit` does."""


@pytest.fixture(name="drawn")
def drawn_fixture(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, commit: Committed
) -> Callable[..., ImportGraph]:
    """Returns the function that draws a graph as a repository's files and opens it."""
    installed(tmp_path / "site", monkeypatch)
    repository = tmp_path / "repository"
    repository.mkdir()
    monkeypatch.chdir(repository)

    def drawn(
        imports: Iterable[tuple[str, str]] = (),
        modules: Iterable[str] = (),
        *,
        squashed: Iterable[str] = (),
        lines: Mapping[tuple[str, str], int] | None = None,
    ) -> ImportGraph:
        squashed = list(squashed)
        texts, roots = files(imports, modules, squashed, lines or {})
        commit(repository, texts)
        return build_graph(*roots, include_external_packages=bool(squashed), cache_dir=None)

    return drawn


@pytest.fixture(name="opened")
def opened_fixture(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, commit: Committed
) -> Callable[[dict[str, str]], Path]:
    """Returns the function that commits files in a repository at the current folder."""
    installed(tmp_path / "site", monkeypatch)
    repository = tmp_path / "repository"
    repository.mkdir()
    monkeypatch.chdir(repository)

    def opened(texts: dict[str, str]) -> Path:
        commit(repository, texts)
        return repository

    return opened
