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

The program is the tree's, as the tests' own `conftest.py`, a folder up, installs it.
"""

from collections.abc import Callable, Iterable, Mapping
from pathlib import Path

import pytest

from ordy.grimp import ImportGraph, build_graph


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


@pytest.fixture(name="drawn")
def drawn_fixture(opened: Callable[[dict[str, str]], Path]) -> Callable[..., ImportGraph]:
    """Returns the function that draws a graph as a repository's files and opens it."""

    def drawn(
        imports: Iterable[tuple[str, str]] = (),
        modules: Iterable[str] = (),
        *,
        squashed: Iterable[str] = (),
        lines: Mapping[tuple[str, str], int] | None = None,
    ) -> ImportGraph:
        squashed = list(squashed)
        texts, roots = files(imports, modules, squashed, lines or {})
        opened(texts)
        return build_graph(*roots, include_external_packages=bool(squashed), cache_dir=None)

    return drawn
