# SPDX-License-Identifier: MIT OR Apache-2.0
"""grimp 3.20's `tests/unit/application/graph/test_direct_imports.py`, over a drawn tree.

Each test draws the graph of grimp's test as a repository's files and opens
it with `build_graph` (`conftest.py`). The graph keeps one line for each
import and no text, so the details of an import are one item, at its least
line, with `line_contents` and `is_lazy` `None`.
"""

import re
from collections.abc import Callable
from pathlib import Path

import pytest

from ordy.grimp import ImportGraph, build_graph
from ordy.grimp.exceptions import InvalidImportExpression, ModuleNotPresent

Drawn = Callable[..., ImportGraph]
"""Draws a graph as a repository's files and opens it (`conftest.py`)."""

Opened = Callable[[dict[str, str]], Path]
"""Commits files in the repository that the current folder is the top of (`conftest.py`)."""

DEVANAGARI = "pkg.\u0928\u092e\u0938\u094d\u0924\u0947"
"""A module of `pkg` named in Devanagari, whose vowel sign and virama are marks."""


LETTERED = (
    "a.one.green",
    "a.one.blue",
    "a.two.green",
    "a.two.blue",
    "a.three.green",
    "a.three.blue",
    "a.four.green.alpha",
    "a.five",
)
"""grimp's modules of `test_direct_import_exists`, with the packages above them."""

ANIMALS = (
    ("pkg.animals.dog", "pkg.food.chicken"),
    ("pkg.animals.dog", "pkg.colors.golden"),
    ("pkg.animals.cat", "pkg.food.fish"),
    ("pkg.shops.tesco", "pkg.food.chicken"),
)
"""grimp's imports of the tests of import expressions."""


def test_find_modules_directly_imported_by(drawn: Drawn) -> None:
    """The modules that a module imports are those its own file imports.

    Scenario: `foo` imports `bar`, `baz` and `foo.one`; `bar` imports
    `bar.one`; `baz.one` imports `foo`.

    Expected behavior:
    - `foo` imports `bar`, `baz` and `foo.one`.
    """
    graph = drawn(
        [("foo", "bar"), ("foo", "baz"), ("foo", "foo.one"), ("bar", "bar.one"), ("baz.one", "foo")]
    )

    assert graph.find_modules_directly_imported_by("foo") == {"bar", "baz", "foo.one"}


def test_find_modules_that_directly_import(drawn: Drawn) -> None:
    """The modules that import a module are those whose files import it.

    Scenario: `foo` imports `bar`, `baz` and `foo.one`; `bar` imports
    `bar.one`; `baz.one` imports `bar`.

    Expected behavior:
    - `bar` is imported by `foo` and `baz.one`.
    """
    graph = drawn(
        [("foo", "bar"), ("foo", "baz"), ("foo", "foo.one"), ("bar", "bar.one"), ("baz.one", "bar")]
    )

    assert graph.find_modules_that_directly_import("bar") == {"foo", "baz.one"}


def test_find_modules_directly_imported_by_as_package(drawn: Drawn) -> None:
    """As a package, a module imports what it and its modules import, outside it.

    Scenario: `foo` imports `bar`, `foo.one` imports `baz`, `foo.one.alpha`
    imports `baz.one`; within `foo`, `foo.one` imports `foo.two` and
    `foo.two` imports `foo`; `qux` imports `foo`.

    Expected behavior:
    - as a module, `foo` imports `bar`;
    - as a package, `foo` imports `bar`, `baz` and `baz.one`;
    - as a package, `foo.one` imports `baz`, `baz.one` and `foo.two`.
    """
    graph = drawn(
        [
            ("foo", "bar"),
            ("foo.one", "baz"),
            ("foo.one.alpha", "baz.one"),
            ("foo.one", "foo.two"),
            ("foo.two", "foo"),
            ("qux", "foo"),
        ]
    )

    assert graph.find_modules_directly_imported_by("foo") == {"bar"}
    assert graph.find_modules_directly_imported_by("foo", as_package=True) == {
        "bar",
        "baz",
        "baz.one",
    }
    assert graph.find_modules_directly_imported_by("foo.one", as_package=True) == {
        "baz",
        "baz.one",
        "foo.two",
    }


def test_find_modules_that_directly_import_as_package(drawn: Drawn) -> None:
    """As a package, a module is imported by what imports it or its modules, from outside it.

    Scenario: `bar` imports `foo`, `baz` imports `foo.one`, `baz.one`
    imports `foo.one.alpha`; within `foo`, `foo.two` imports `foo.one` and
    `foo` imports `foo.two`; `foo` imports `qux`.

    Expected behavior:
    - as a module, `foo` is imported by `bar`;
    - as a package, `foo` is imported by `bar`, `baz` and `baz.one`;
    - as a package, `foo.one` is imported by `baz`, `baz.one` and `foo.two`.
    """
    graph = drawn(
        [
            ("bar", "foo"),
            ("baz", "foo.one"),
            ("baz.one", "foo.one.alpha"),
            ("foo.two", "foo.one"),
            ("foo", "foo.two"),
            ("foo", "qux"),
        ]
    )

    assert graph.find_modules_that_directly_import("foo") == {"bar"}
    assert graph.find_modules_that_directly_import("foo", as_package=True) == {
        "bar",
        "baz",
        "baz.one",
    }
    assert graph.find_modules_that_directly_import("foo.one", as_package=True) == {
        "baz",
        "baz.one",
        "foo.two",
    }


@pytest.mark.parametrize("as_package", [False, True])
def test_find_modules_directly_imported_by_raises_module_not_present(
    drawn: Drawn, *, as_package: bool
) -> None:
    """The imports of a module that the graph does not hold are refused.

    Scenario: the graph of `foo`; what `bar` imports is asked, as a module
    and as a package.

    Expected behavior:
    - `ModuleNotPresent` is raised, in grimp's words.
    """
    graph = drawn(modules=["foo"])

    with pytest.raises(ModuleNotPresent, match=re.escape('"bar" not present in the graph.')):
        graph.find_modules_directly_imported_by("bar", as_package=as_package)


@pytest.mark.parametrize("as_package", [False, True])
def test_find_modules_that_directly_import_raises_module_not_present(
    drawn: Drawn, *, as_package: bool
) -> None:
    """The importers of a module that the graph does not hold are refused.

    Scenario: the graph of `foo`; what imports `bar` is asked, as a module
    and as a package.

    Expected behavior:
    - `ModuleNotPresent` is raised, in grimp's words.
    """
    graph = drawn(modules=["foo"])

    with pytest.raises(ModuleNotPresent, match=re.escape('"bar" not present in the graph.')):
        graph.find_modules_that_directly_import("bar", as_package=as_package)


@pytest.mark.parametrize(
    ("importer", "imported", "as_packages", "expected"),
    [
        ("a.one.green", "a.two.green", False, True),
        ("a.two.green", "a.three.blue", False, True),
        ("a.one.green", "a.three.blue", False, False),
        ("a.two.green", "a.one.green", False, False),
        ("a.one", "a.two", False, False),
        ("a.two", "a.two.green", False, True),
        ("a.one.green", "a.two.green", True, True),
        ("a.one.green", "a.three.blue", True, False),
        ("a.one", "a.two", True, True),
        ("a.one", "a.three", True, False),
        ("a.four.green", "a.two.green", True, True),
        ("a.five", "a.four", True, True),
        ("a.four", "a.two", True, True),
    ],
)
def test_direct_import_exists(
    drawn: Drawn, *, importer: str, imported: str, as_packages: bool, expected: bool
) -> None:
    """A direct import exists between two modules, or two packages, as grimp finds it.

    Scenario: the modules of `a`; `a.one.green` imports `a.two.green`,
    `a.two` imports `a.two.green`, `a.two.green` imports `a.three.blue`,
    `a.five` imports `a.four.green.alpha`, which imports `a.two.green`.

    Expected behavior:
    - an import exists where one module's file imports the other, and, as
      packages, where one of either's modules imports one of the other's.
    """
    graph = drawn(
        [
            ("a.one.green", "a.two.green"),
            ("a.two", "a.two.green"),
            ("a.two.green", "a.three.blue"),
            ("a.five", "a.four.green.alpha"),
            ("a.four.green.alpha", "a.two.green"),
        ],
        LETTERED,
    )

    assert (
        graph.direct_import_exists(importer=importer, imported=imported, as_packages=as_packages)
        is expected
    )


@pytest.mark.parametrize(
    ("importer", "imported"), [("a.two", "a.two.green"), ("a.two.green", "a.two")]
)
def test_direct_import_exists_refuses_packages_that_share_a_module(
    drawn: Drawn, importer: str, imported: str
) -> None:
    """As packages, two modules of which one holds the other share a module, and are refused.

    Scenario: the graph of `test_direct_import_exists`; an import between
    `a.two` and `a.two.green` is asked, as packages, in each direction.

    Expected behavior:
    - `ValueError` is raised, in grimp's words.
    """
    graph = drawn([("a.two", "a.two.green")], LETTERED)

    with pytest.raises(ValueError, match=re.escape("Modules have shared descendants.")):
        graph.direct_import_exists(importer=importer, imported=imported, as_packages=True)


@pytest.mark.parametrize(
    ("imports", "expected"),
    [
        ([("foo.one", "foo.two")], 1),
        ([("foo.one", "foo.two"), ("foo.three", "foo.two")], 2),
        ([("foo.one", "foo.two"), ("foo.three", "foo.two"), ("foo.three", "foo.two")], 2),
    ],
)
def test_count_imports(drawn: Drawn, imports: list[tuple[str, str]], expected: int) -> None:
    """The count of imports is of the pairs of modules that an import joins.

    Scenario: one import; two of one module; and the second twice.

    Expected behavior:
    - the count is 1, 2 and 2.
    """
    graph = drawn(imports)

    assert graph.count_imports() == expected


def test_count_imports_of_a_package_that_imports_nothing(drawn: Drawn) -> None:
    """A graph whose modules import nothing counts no import.

    Scenario: the graph of `foo`, which grimp's test of no import draws as
    an empty graph, which `build_graph` does not make.

    Expected behavior:
    - the count is 0.
    """
    graph = drawn(modules=["foo"])

    assert graph.count_imports() == 0


def test_count_imports_for_multiple_imports_between_same_modules(drawn: Drawn) -> None:
    """Two statements of one module that import another count once.

    Scenario: `blue` imports `green` on its first line and again on its second.

    Expected behavior:
    - the count is 1.
    """
    graph = drawn([("blue", "green"), ("blue", "green")])

    assert graph.count_imports() == 1


def test_happy_path(opened: Opened) -> None:
    """An import's details are one item, at its least line, with no text and no word of laziness.

    Scenario: `mypackage/foo.py` holds `from . import bar` on line 1 and
    `from .bar import a_function` on line 10; the details of the import of
    `mypackage.bar` by `mypackage.foo` are asked.

    Expected behavior:
    - one item, at line 1, its `line_contents` and `is_lazy` `None`, where
      grimp gives one for each statement, with its text.
    """
    foo = "from . import bar\n" + "#\n" * 8 + "from .bar import a_function\n"
    opened({"mypackage/__init__.py": "", "mypackage/foo.py": foo, "mypackage/bar.py": ""})

    graph = build_graph("mypackage", cache_dir=None)

    assert graph.get_import_details(importer="mypackage.foo", imported="mypackage.bar") == [
        {
            "importer": "mypackage.foo",
            "imported": "mypackage.bar",
            "line_number": 1,
            "line_contents": None,
            "is_lazy": None,
        }
    ]


@pytest.mark.parametrize(("importer", "imported"), [("foo", "bar"), ("bar", "foo"), ("qux", "foo")])
def test_returns_empty_list_when_no_import(drawn: Drawn, importer: str, imported: str) -> None:
    """The details of an import that the graph does not hold are none.

    Scenario: the graph of `foo` and `bar`, with no import; the details of
    an import between them, and of one by `qux`, which it does not hold,
    are asked.

    Expected behavior:
    - each is an empty list.
    """
    graph = drawn(modules=["foo", "bar"])

    assert graph.get_import_details(importer=importer, imported=imported) == []


def test_returns_only_relevant_imports(opened: Opened) -> None:
    """The details of an import are of that import alone.

    Scenario: `mypackage/foo.py` holds `from . import bar` on line 1 and
    `from . import baz` on line 2; the details of the import of
    `mypackage.bar` are asked.

    Expected behavior:
    - one item, at line 1.
    """
    opened(
        {
            "mypackage/__init__.py": "",
            "mypackage/foo.py": "from . import bar\nfrom . import baz\n",
            "mypackage/bar.py": "",
            "mypackage/baz.py": "",
        }
    )

    graph = build_graph("mypackage", cache_dir=None)

    assert graph.get_import_details(importer="mypackage.foo", imported="mypackage.bar") == [
        {
            "importer": "mypackage.foo",
            "imported": "mypackage.bar",
            "line_number": 1,
            "line_contents": None,
            "is_lazy": None,
        }
    ]


def test_finds_matching_direct_imports(drawn: Drawn) -> None:
    """An import expression matches the imports whose two ends its two sides match, in order.

    Scenario: two animals each import a food and a colour; two shops each
    import a food; `pkg.animals.* -> pkg.food.*` is asked.

    Expected behavior:
    - the cat's import of fish and the dog's of chicken, in that order.
    """
    graph = drawn(
        [
            ("pkg.animals.dog", "pkg.food.chicken"),
            ("pkg.animals.cat", "pkg.food.fish"),
            ("pkg.animals.dog", "pkg.colors.golden"),
            ("pkg.animals.cat", "pkg.colors.ginger"),
            ("pkg.shops.tesco", "pkg.food.chicken"),
            ("pkg.shops.coop", "pkg.food.fish"),
        ]
    )

    assert graph.find_matching_direct_imports("pkg.animals.* -> pkg.food.*") == [
        {"importer": "pkg.animals.cat", "imported": "pkg.food.fish"},
        {"importer": "pkg.animals.dog", "imported": "pkg.food.chicken"},
    ]


@pytest.mark.parametrize(
    ("expression", "expected"),
    [
        ("pkg.animals.dog -> pkg.food.chicken", [("pkg.animals.dog", "pkg.food.chicken")]),
        (
            "pkg.animals.dog -> pkg.*.*",
            [("pkg.animals.dog", "pkg.colors.golden"), ("pkg.animals.dog", "pkg.food.chicken")],
        ),
        (
            "pkg.*.* -> pkg.food.chicken",
            [("pkg.animals.dog", "pkg.food.chicken"), ("pkg.shops.tesco", "pkg.food.chicken")],
        ),
        ("pkg.shops.* -> pkg.food.*", [("pkg.shops.tesco", "pkg.food.chicken")]),
        ("pkg.shops.coop -> pkg.*.*", []),
        ("pkg.*.* -> pkg.shops.coop", []),
        ("pkg.animals.missing -> pkg.*.*", []),
        ("pkg.*.* -> pkg.food.missing", []),
        ("pkg.animals.missing -> pkg.food.missing", []),
        ("pkg.nothing.* -> pkg.*.*", []),
    ],
)
def test_finds_matching_direct_imports_with_and_without_wildcards(
    drawn: Drawn, expression: str, expected: list[tuple[str, str]]
) -> None:
    """An import expression matches with wildcards on either side, on both, or on none.

    Scenario: the animals' and a shop's imports, and a shop, `pkg.shops.coop`,
    that imports nothing; each expression of grimp's test is asked.

    Expected behavior:
    - each matches the imports of grimp's answer, in order; a module that
      is absent, or matches nothing, matches no import.
    """
    graph = drawn(ANIMALS, ["pkg.shops.coop"])

    assert graph.find_matching_direct_imports(expression) == [
        {"importer": importer, "imported": imported} for importer, imported in expected
    ]


def test_deduplicates_imports(drawn: Drawn) -> None:
    """Two statements of one import match once.

    Scenario: `pkg.animals.dog` imports `pkg.colors.golden` on two lines.

    Expected behavior:
    - `pkg.animals.* -> pkg.colors.*` matches the import once.
    """
    graph = drawn([("pkg.animals.dog", "pkg.colors.golden")] * 2)

    assert graph.find_matching_direct_imports("pkg.animals.* -> pkg.colors.*") == [
        {"importer": "pkg.animals.dog", "imported": "pkg.colors.golden"}
    ]


def test_an_import_expression_is_read_with_grimp_s_word_characters(drawn: Drawn) -> None:
    """Each side of an import expression is read with the word characters of grimp's own pattern.

    Scenario: `pkg`'s module named in Devanagari, whose vowel sign and
    virama are marks, imports `pkg.a‿b`, joined by a connector
    punctuation; the imports from it to any module of `pkg` are asked.

    Expected behavior:
    - the expression matches the one import.
    """
    graph = drawn([(DEVANAGARI, "pkg.a\u203fb")])

    assert graph.find_matching_direct_imports(f"{DEVANAGARI} -> pkg.*") == [
        {"importer": DEVANAGARI, "imported": "pkg.a\u203fb"}
    ]


def test_an_import_expression_with_a_digit_that_is_no_decimal_digit_is_refused(
    drawn: Drawn,
) -> None:
    """A side holding a character that grimp's pattern reads as no word character is refused.

    Scenario: the graph of `pkg`; `pkg.* -> pkg.x²` is asked, whose `²` is
    a digit but no decimal one.

    Expected behavior:
    - `InvalidImportExpression` is raised, in grimp's words.
    """
    graph = drawn(modules=["pkg"])
    expression = "pkg.* -> pkg.x\u00b2"

    with pytest.raises(
        InvalidImportExpression, match=re.escape(f"{expression} is not a valid import expression.")
    ):
        graph.find_matching_direct_imports(expression)


@pytest.mark.parametrize("expression", ["foo.. -> bar", "foo -> bar..", "foo > bar"])
def test_raises_error_if_expression_is_invalid(drawn: Drawn, expression: str) -> None:
    """An import expression that grimp does not read is refused in grimp's words.

    Scenario: the graph of `foo`; an empty part on either side, and an
    arrow that is not ` -> `, are asked.

    Expected behavior:
    - `InvalidImportExpression` is raised, saying the expression is not valid.
    """
    graph = drawn(modules=["foo"])

    with pytest.raises(
        InvalidImportExpression, match=re.escape(f"{expression} is not a valid import expression.")
    ):
        graph.find_matching_direct_imports(expression)


@pytest.mark.parametrize(
    ("files", "module", "externals", "itself"),
    [
        ({"q/__init__.py": "import q.missing\n"}, "q", False, True),
        ({"q/__init__.py": "from .missing import name\n"}, "q", True, True),
        ({"q/__init__.py": "from .missing import name\n"}, "q", False, False),
        ({"q/__init__.py": "from . import nope\n"}, "q", False, False),
        ({"q/__init__.py": "from q import nope\n"}, "q", True, False),
        (
            {"q/__init__.py": "", "q/sub/__init__.py": "from q.sub import gone\n"},
            "q.sub",
            False,
            False,
        ),
        ({"q/__init__.py": "", "q/sub.py": "from q.sub import gone\n"}, "q.sub", True, False),
        ({"q/__init__.py": "import q\n"}, "q", False, False),
    ],
)
def test_a_module_imports_itself_where_it_names_a_module_that_is_not_there(
    opened: Opened, *, files: dict[str, str], module: str, externals: bool, itself: bool
) -> None:
    """A module imports itself by naming a missing module below it; never by naming itself.

    Scenario: a root package `q` whose `__init__.py` imports `q.missing`,
    or a name from `.missing`, with external packages and without; then
    one that imports a name from `.` or from `q`, or `q` itself; and a
    package and a module `q.sub` that import a name from `q.sub`.

    Expected behavior:
    - a missing module one part below the package, or within the root
      package where external packages are read, is an import of the
      package by itself, as grimp reads it;
    - a statement that names the module's own name gives no import, where
      grimp reads one of the module by itself (`docs/spec/compat.md`, 7.17).
    """
    opened(files)

    graph = build_graph("q", include_external_packages=externals, cache_dir=None)

    assert graph.direct_import_exists(importer=module, imported=module) is itself


@pytest.mark.parametrize(
    ("files", "imports"),
    [
        ({"app/alpha/a.py": "import beta\n", "app/beta/__init__.py": ""}, {"beta"}),
        ({"app/alpha/a.py": "from alpha import b\n", "app/alpha/b.py": ""}, {"alpha"}),
        (
            {
                "app/alpha/a.py": "import gamma.sub\n",
                "app/gamma/__init__.py": "",
                "app/gamma/sub.py": "",
                "gamma/sub.py": "",
            },
            {"gamma.sub"},
        ),
    ],
)
def test_a_name_that_a_conftest_s_folder_gives_is_read_as_it_is_written(
    opened: Opened, *, files: dict[str, str], imports: set[str]
) -> None:
    """An import that pytest's path resolves is the module or the package that its statement names.

    Scenario: root packages `app.alpha` and `gamma`, and a `conftest.py` in
    `app`, which puts that folder on Python's path in a run of pytest;
    `app.alpha.a` imports a package beside its own, a module of its own by
    the package's short name, or a module that `app/gamma` and the root
    package `gamma` both hold.

    Expected behavior:
    - the first two are imports of an external package, by its first part;
    - the last is an import of the root package's module, and of no package
      above it.
    """
    opened({"app/conftest.py": "", "app/alpha/__init__.py": "", "gamma/__init__.py": "", **files})

    graph = build_graph("app.alpha", "gamma", include_external_packages=True, cache_dir=None)

    assert graph.find_modules_directly_imported_by("app.alpha.a") == imports
