# SPDX-License-Identifier: MIT OR Apache-2.0
"""The refusals of `ordy.grimp`: each exception that it raises is grimp's and an `ordy.Refused`.

Each condition is asked of a drawn graph (`conftest.py`), of a tree's files
or of a value, and caught twice: by an `except` of grimp's class, as code
written for grimp catches it, and by an `except ordy.Refused`, which reads
its reason and its code.
"""

import os
import pickle
import subprocess
from collections.abc import Callable
from importlib import metadata
from pathlib import Path
from typing import Final

import pytest

import ordy
import ordy.grimp
from ordy.grimp import ImportGraph, Module, build_graph
from ordy.grimp._refusals import REASONS, Unanswered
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

Python = Callable[[str], Path]
"""Gives the Python of a version, where the wheel is installed (`conftest.py`)."""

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
        *(
            (
                root,
                ValueError,
                (
                    f"Could not find package '{root}' in your Python path.",
                    "unknown_package",
                    "not_found",
                ),
            )
            for root in ("nothere", "nothere.below", "pkg.nothere", "nothere\ud800")
        ),
    ],
    ids=ascii,
)
def test_a_root_package_refused_is_grimp_s_exception_and_an_ordy_refusal(
    opened: Opened, root: str, grimps: type[Exception], expected: tuple[str, str, str]
) -> None:
    """A root package that builds no graph raises grimp's exception, also an `ordy.Refused`.

    Scenario: a tree of the package `pkg`, holding the regular package
    `pkg.sub`, beside the module `single`; the graph of the module, of the
    package inside `pkg`, and of each package that the tree does not hold,
    at the top, below a package absent or present, and named by a lone
    surrogate, is built.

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


OLDEST: Final = metadata.metadata("ordy-api")["Requires-Python"].removeprefix(">=")
"""The oldest Python that the package supports, as its wheel states it."""

THERE: Final = """\
import ordy
from ordy.grimp import Module, build_graph, roots, unbuilt
from ordy.grimp import exceptions as of


def asked(grimps, ask, *given):
    try:
        ask(*given)
    except grimps as error:
        assert isinstance(error, ordy.Refused), repr(error)
        print(error.reason)


graph = build_graph("pkg", include_external_packages=True, cache_dir=None)
layers = graph.find_illegal_dependencies_for_layers
asked(of.ModuleNotPresent, graph.find_children, "nothing")
asked(ValueError, graph.find_shortest_chain, "nothing", "pkg.a")
asked(ValueError, graph.find_children, "ext")
asked(ValueError, graph.find_shortest_chains, "pkg", "pkg.a")
asked(of.NoSuchContainer, layers, ["a"], {"nothing"})
asked(ValueError, layers, ["a", "a"])
asked(of.InvalidModuleExpression, graph.find_matching_modules, "pkg..")
asked(of.InvalidImportExpression, graph.find_matching_direct_imports, "pkg")
asked(ValueError, getattr, Module("pkg"), "parent")
asked(ValueError, roots, {"roots": {"used": {"truncated": True, "roots": []}}})
asked(ValueError, lambda: build_graph("nothere", cache_dir=None))
for reason in ("not_a_package", "inside_package"):
    asked(of.NotATopLevelModule, unbuilt, ValueError(reason, "pkg"))
asked(ValueError, unbuilt, ValueError("unbuilt_module_graph", "no graph"))
"""
"""Asks each condition refused, and prints the reason of each that grimp's class catches."""


def test_each_refusal_is_grimp_s_exception_and_ordy_s_on_the_oldest_python(
    opened: Opened, python: Python, tmp_path: Path
) -> None:
    """On the oldest Python that the package supports, each condition raises as on this one.

    Scenario: that Python, as the wheel names it, with the wheel installed,
    builds the graph of a tree where `pkg.a` imports `pkg.b` and the
    external package `ext`, and asks each condition refused: of the graph,
    of a value, of a package that is not there, and of the extension
    module's words for a module, for a package inside another and for
    modules that make no graph.

    Expected behavior:
    - an `except` of grimp's class catches each, which is an `ordy.Refused`;
    - the reasons are all those that `ordy.grimp` has.
    """
    repository = opened(
        {"pkg/__init__.py": "", "pkg/a.py": "import pkg.b\nimport ext\n", "pkg/b.py": ""}
    )

    # The interpreter is one of the suite's own, and the code this file's.
    ran = subprocess.run(  # noqa: S603
        [python(OLDEST), "-P", "-c", THERE],
        capture_output=True,
        check=False,
        cwd=repository,
        encoding="utf-8",
        env={**os.environ, "PYTHONPATH": str(tmp_path / "site")},
    )

    assert (ran.stderr, set(ran.stdout.split())) == ("", set(REASONS))


UNANSWERED: list[str] = [
    "absent",
    "no_parent",
    "shared",
    "squashed",
    "truncated_roots",
    "two_layers",
    "unbuilt_module_graph",
    "unknown_package",
]
"""Each reason for which grimp raises `ValueError`, and `ordy.grimp` `Unanswered`."""


@pytest.mark.parametrize(
    "error",
    [
        ModuleNotPresent('"pkg.nothing" not present in the graph.'),
        NotATopLevelModule(reason="inside_package", message="inside", details={"package": "p.s"}),
        *(Unanswered("No answer.", reason=reason, details={"a": 1}) for reason in UNANSWERED),
    ],
    ids=lambda error: f"{type(error).__name__} {error.reason}",
)
def test_a_refusal_is_pickled_and_read_back_with_its_reason(error: ordy.Refused) -> None:
    """A refusal passes between processes whole, grimp's words and its reason among it.

    Scenario: a refusal made as grimp makes its exception, one made with a
    reason, a message and details of its own, and one of each reason for
    which grimp raises `ValueError`, are pickled and read back.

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


NO_TEXT = "pkg.\ud800"
"""A name that holds a lone surrogate, which no bytes of UTF-8 write."""


NAMED: list[Asked] = [
    lambda graph: graph.find_matching_modules(NO_TEXT),
    lambda graph: graph.find_matching_direct_imports(f"{NO_TEXT} -> pkg.b"),
    lambda graph: graph.find_matching_direct_imports(f"pkg.b -> {NO_TEXT}"),
    lambda graph: graph.is_module_squashed(NO_TEXT),
    lambda graph: graph.find_children(NO_TEXT),
    lambda graph: graph.find_descendants(NO_TEXT),
    lambda graph: graph.direct_import_exists(importer=NO_TEXT, imported="pkg.b"),
    lambda graph: graph.find_modules_directly_imported_by(NO_TEXT),
    lambda graph: graph.find_modules_that_directly_import(NO_TEXT),
    lambda graph: graph.get_import_details(importer="pkg.a", imported=NO_TEXT),
    lambda graph: graph.find_downstream_modules(NO_TEXT),
    lambda graph: graph.find_upstream_modules(NO_TEXT),
    lambda graph: graph.find_shortest_chain("pkg.a", NO_TEXT),
    lambda graph: graph.find_shortest_chains(NO_TEXT, "pkg.a"),
    lambda graph: graph.chain_exists(NO_TEXT, "pkg.a"),
    lambda graph: graph.find_illegal_dependencies_for_layers(["a"], {NO_TEXT}),
    lambda graph: graph.nominate_cycle_breakers("pkg.a", NO_TEXT),
]
"""Each query that takes a name or an expression, given one that holds a lone surrogate."""


@pytest.mark.parametrize("asked", NAMED)
def test_a_name_that_holds_a_lone_surrogate_raises_as_grimp_s_does(
    drawn: Drawn, asked: Asked
) -> None:
    """A name or an expression that holds a lone surrogate raises Python's error, as grimp's does.

    Scenario: `pkg.a` imports `pkg.b`; each query is given a name or an
    expression that ends in a lone surrogate.

    Expected behavior:
    - `UnicodeEncodeError` is raised, with grimp 3.20's arguments, which name
      the text, where the surrogate stands and why.
    """
    graph = drawn([("pkg.a", "pkg.b")])

    with pytest.raises(UnicodeEncodeError) as raised:
        asked(graph)

    assert raised.value.args == ("utf-8", NO_TEXT, 4, 5, "surrogates not allowed")
