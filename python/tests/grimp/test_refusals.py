# SPDX-License-Identifier: MIT OR Apache-2.0
"""The refusals of `ordy.grimp`: each exception that it raises is grimp's and an `ordy.Refused`.

Each condition is asked of a drawn graph (`conftest.py`), of a tree's files
or of a value, and caught twice: by an `except` of grimp's class, as code
written for grimp catches it, and by an `except ordy.Refused`, which reads
its reason and its code.
"""

import pickle
from collections.abc import Callable
from pathlib import Path

import pytest

import ordy
import ordy.grimp
from ordy.grimp import ImportGraph, Module, build_graph
from ordy.grimp.exceptions import (
    InvalidImportExpression,
    InvalidModuleExpression,
    ModuleNotPresent,
    NoSuchContainer,
    NotATopLevelModule,
)

Drawn = Callable[..., ImportGraph]
"""Draws a graph as a repository's files and opens it (`conftest.py`)."""

Opened = Callable[[dict[str, str]], Path]
"""Commits files in the repository that the current folder is the top of (`conftest.py`)."""

Asked = Callable[[ImportGraph], object]
"""A query asked of a graph."""


def caught(asked: Callable[[], object], grimps: type[Exception]) -> tuple[str, ordy.Refused]:
    """Returns what `asked` raises, caught by grimp's class `grimps`, as text, and as a refusal."""
    with pytest.raises(grimps) as by_grimp:
        asked()
    with pytest.raises(ordy.Refused) as by_ordy:
        asked()
    return str(by_grimp.value), by_ordy.value


QUERIES: list[tuple[str, str, type[Exception], Asked]] = [
    ("absent", "not_found", ModuleNotPresent, lambda graph: graph.find_children("nothing")),
    (
        "absent",
        "not_found",
        ValueError,
        lambda graph: graph.find_shortest_chain("nothing", "pkg.a"),
    ),
    ("squashed", "refused", ValueError, lambda graph: graph.find_children("ext")),
    (
        "shared",
        "invalid_input",
        ValueError,
        lambda graph: graph.find_shortest_chains("pkg", "pkg.a"),
    ),
    (
        "shared",
        "invalid_input",
        ValueError,
        lambda graph: graph.find_illegal_dependencies_for_layers(["pkg", "pkg.a"]),
    ),
    (
        "no_container",
        "not_found",
        NoSuchContainer,
        lambda graph: graph.find_illegal_dependencies_for_layers(["a"], {"nothing"}),
    ),
    (
        "two_layers",
        "invalid_input",
        ValueError,
        lambda graph: graph.find_illegal_dependencies_for_layers(["a", "a"]),
    ),
    (
        "invalid_module_expression",
        "invalid_input",
        InvalidModuleExpression,
        lambda graph: graph.find_matching_modules("pkg.."),
    ),
    (
        "invalid_import_expression",
        "invalid_input",
        InvalidImportExpression,
        lambda graph: graph.find_matching_direct_imports("pkg"),
    ),
]
"""Each refusal of a query: its reason, its code, grimp's class, and a query refused so."""


@pytest.mark.parametrize(("reason", "code", "grimps", "asked"), QUERIES)
def test_a_query_s_refusal_is_grimp_s_exception_and_an_ordy_refusal(
    drawn: Drawn, reason: str, code: str, grimps: type[Exception], asked: Asked
) -> None:
    """A query refused raises grimp's exception, which is also an `ordy.Refused` of its reason.

    Scenario: `pkg.a` imports `pkg.b` and the external package `ext`; an
    absent module, below a squashed one, ends or layers that share a
    module, an absent container, a module in two layers, and expressions
    of another form are asked.

    Expected behavior:
    - an `except` of grimp's class catches it, and so does an `except
      ordy.Refused`, which reads the condition's reason and its code, and
      a message that is grimp's words.
    """
    graph = drawn([("pkg.a", "pkg.b"), ("pkg.a", "ext")], squashed=["ext"])

    text, refused = caught(lambda: asked(graph), grimps)

    assert (refused.reason, refused.code, refused.message) == (reason, code, text)


@pytest.mark.parametrize(
    ("root", "grimps", "expected"),
    [
        ("single", NotATopLevelModule, ("", "not_a_package", "invalid_input")),
        ("pkg.sub", NotATopLevelModule, ("", "inside_package", "invalid_input")),
        (
            "nothere",
            ValueError,
            (
                "Could not find package 'nothere' in your Python path.",
                "unknown_package",
                "not_found",
            ),
        ),
    ],
)
def test_a_root_package_refused_is_grimp_s_exception_and_an_ordy_refusal(
    opened: Opened, root: str, grimps: type[Exception], expected: tuple[str, str, str]
) -> None:
    """A root package that builds no graph raises grimp's exception, also an `ordy.Refused`.

    Scenario: a tree of the package `pkg`, holding the regular package
    `pkg.sub`, beside the module `single`; the graph of the module, of the
    package inside `pkg`, and of a package that the tree does not hold is
    built.

    Expected behavior:
    - an `except` of grimp's class catches it, with grimp's words, none
      for `NotATopLevelModule`, as grimp raises it;
    - so does an `except ordy.Refused`, which reads the reason, the code
      and the package.
    """
    opened({"pkg/__init__.py": "", "pkg/sub/__init__.py": "", "single.py": ""})

    text, refused = caught(lambda: build_graph(root, cache_dir=None), grimps)

    assert (text, refused.reason, refused.code) == expected
    assert refused.details == {"package": root}


@pytest.mark.parametrize(
    ("reason", "code", "asked"),
    [
        (
            "truncated_roots",
            "refused",
            lambda: ordy.grimp.roots({"roots": {"used": {"truncated": True, "roots": []}}}),
        ),
        ("no_parent", "not_found", lambda: Module("pkg").parent),
        (
            "unbuilt_module_graph",
            "generic",
            lambda: ordy.grimp.unbuilt(ValueError("unbuilt_module_graph", "no graph")),
        ),
    ],
)
def test_a_value_refused_is_a_value_error_and_an_ordy_refusal(
    reason: str, code: str, asked: Callable[[], object]
) -> None:
    """A refusal that grimp raises as `ValueError` is one, and also an `ordy.Refused`.

    Scenario: a profile that lists its roots in part, the parent of a
    top-level module, and the extension module's word for modules that
    make no graph, which no tree gives.

    Expected behavior:
    - an `except ValueError` catches it, and so does an `except
      ordy.Refused`, which reads the reason and the code.
    """
    _, refused = caught(asked, ValueError)

    assert (refused.reason, refused.code) == (reason, code)


@pytest.mark.parametrize(
    "error",
    [
        ModuleNotPresent('"pkg.nothing" not present in the graph.'),
        NotATopLevelModule(reason="inside_package", message="inside", details={"package": "p.s"}),
    ],
)
def test_a_refusal_is_pickled_and_read_back_with_its_reason(error: ordy.Refused) -> None:
    """A refusal passes between processes whole, grimp's words and its reason among it.

    Scenario: a refusal made as grimp makes its exception, and one made
    with a reason, a message and details of its own, are pickled and read
    back.

    Expected behavior:
    - each read back is of the same class, with the same arguments,
      reason, code, message, details and fix.
    """
    # The bytes are the test's own, pickled on the same line.
    back = pickle.loads(pickle.dumps(error))  # noqa: S301

    def held(refused: ordy.Refused) -> tuple[object, ...]:
        fields = (refused.reason, refused.code, refused.message, refused.details, refused.fix)
        return (type(refused), refused.args, *fields)

    assert held(back) == held(error)
