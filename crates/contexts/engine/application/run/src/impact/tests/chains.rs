// SPDX-License-Identifier: MIT OR Apache-2.0
//! The file that a chain ends at where the change moves the edges of a file that it leaves alone, and the chain of the one test asked about (2.3, 2.6 and section 4 of `docs/spec/impact.md`).

use ports::{MemoryProjects, Reading, StatedRoot};

use super::{SHOP, asked, hops, owed, these, with, without};
use crate::check::tests::{FOLDER, engine, history};
use crate::engine::{Asked, Engine};
use crate::impact::{Asking, Sought};

/// A conftest that the change adds above a test owes the test by a chain that ends at the conftest, though no file of the base loaded it.
///
/// Scenario: the change adds `tests/conftest.py` above two tests, and edits nothing; the chain of `tests/test_alone.py` is asked.
///
/// Expected behavior:
/// - both tests are owed, each one certain hop from the conftest, which pulls two;
/// - the chain is the one hop from the test to the conftest, a conftest's, with no line;
/// - the conftest, which both tests load, does not go untested.
#[test]
fn a_conftest_added_above_a_test_is_where_its_chain_ends() {
    let added = with(&SHOP, "tests/conftest.py", "import pytest\n");

    let impacted = asked(&SHOP, &added, Some("tests/test_alone.py"));

    assert_eq!(
        owed(&impacted),
        these(&[
            ("tests/test_alone.py", "1 tests/conftest.py"),
            ("tests/test_orders.py", "1 tests/conftest.py"),
        ])
    );
    assert_eq!(impacted.causes[0].tests, 2);
    assert_eq!(
        hops(&impacted),
        [("tests/test_alone.py", None, "tests/conftest.py", "conftest")]
    );
    assert_eq!(impacted.untested.len(), 0);
}

/// A module that the change hides behind a new one owes the tests that reach it, by a chain that goes on to the new one, and no more to the old.
///
/// Scenario: the change adds the package `shop/rates/__init__.py` beside the module `shop/rates.py`, which Python then no longer finds, and edits neither the module nor `shop/orders.py`, which loads `shop.rates`; the chain of `tests/test_orders.py` is asked. Then the change that takes the package away again is asked of.
///
/// Expected behavior:
/// - the test is owed, two hops from the package's `__init__.py`: the first on line 1 of the test, the second on line 1 of `orders.py`, an edge that the head alone holds;
/// - the module, which the change leaves alone, is named by nothing;
/// - back again, the chain ends at the package that the change removes, two hops from the test, since that is the file that the change touches.
#[test]
fn a_module_hidden_by_a_new_one_is_where_a_chain_goes_on() {
    let hidden = with(&SHOP, "shop/rates/__init__.py", "RATE = 2\n");
    let test = Some("tests/test_orders.py");

    let (there, back) = (asked(&SHOP, &hidden, test), asked(&hidden, &SHOP, test));

    let to_package = these(&[("tests/test_orders.py", "2 shop/rates/__init__.py")]);
    assert_eq!(owed(&there), to_package);
    assert_eq!(
        hops(&there),
        [
            (
                "tests/test_orders.py",
                Some(1),
                "shop/orders.py",
                "import statement"
            ),
            (
                "shop/orders.py",
                Some(1),
                "shop/rates/__init__.py",
                "import statement"
            ),
        ]
    );
    assert_eq!(there.untested.len(), 0);
    assert_eq!(owed(&back), to_package);
}

/// A module that the change adds beneath a package whose modules an untouched file loads by an open name owes the tests that reach that file, by a chain that goes on to the new module.
///
/// Scenario: `shop/plugins.py` loads `f"shop.plugs.{name}"`, so each module beneath `shop/plugs`, and `tests/test_plugins.py` loads it; the change adds `shop/plugs/new.py` beside `shop/plugs/old.py`, and edits nothing. The test's chain is asked.
///
/// Expected behavior:
/// - the test is owed by two hops: an import, and the string of `plugins.py` that loads the new module, by which the chain is possible;
/// - the new module does not go untested.
#[test]
fn a_module_added_beneath_an_open_name_is_where_a_chain_goes_on() {
    let base = [
        ("shop/__init__.py", ""),
        (
            "shop/plugins.py",
            "import importlib\n\n\ndef load(name):\n    return importlib.import_module(f'shop.plugs.{name}')\n",
        ),
        ("shop/plugs/__init__.py", ""),
        ("shop/plugs/old.py", "x = 1\n"),
        ("tests/test_plugins.py", "import shop.plugins\n"),
    ];
    let added = with(&base, "shop/plugs/new.py", "x = 2\n");
    let test = "tests/test_plugins.py";

    let impacted = asked(&base, &added, Some(test));

    assert_eq!(
        owed(&impacted),
        these(&[(test, "possible 2 shop/plugs/new.py")])
    );
    assert_eq!(
        hops(&impacted),
        [
            (test, Some(1), "shop/plugins.py", "import statement"),
            ("shop/plugins.py", Some(5), "shop/plugs/new.py", "string"),
        ]
    );
    assert_eq!(impacted.untested.len(), 0);
}

/// Where the change moves what a file loads and touches no file that it loads, the chain ends at that file.
///
/// Scenario: `tests/test_lib.py` loads `lib`, whose file is `code/lib.py`; the base has no project, and the head's `pyproject.toml` states the root `code`, so that `lib` is found. No Python file is touched.
///
/// Expected behavior:
/// - `tests/test_lib.py` is owed, its chain of no hop ending at itself, a file that the change leaves alone.
#[test]
fn a_chain_ends_at_the_file_whose_edges_moved_where_no_touched_file_explains_it() {
    let project = "[project]\n";
    let base = [
        ("code/lib.py", "x = 1\n"),
        ("tests/test_lib.py", "import lib\n"),
    ];
    let rooted = with(&base, "pyproject.toml", project);
    let projects = MemoryProjects::new().with(
        project.as_bytes(),
        Reading::Roots(vec![StatedRoot::itself("code")]),
    );
    let engine = engine(&rooted, history(&base, &rooted), projects);

    let impacted = engine
        .impact(&Asked::at(FOLDER), &Asking::of(None, None))
        .unwrap();

    assert_eq!(
        owed(&impacted),
        these(&[("tests/test_lib.py", "0 moved tests/test_lib.py")])
    );
}

/// The one test asked about has its chain where one joins it, and none where the change touches it or does not owe it; the rest of the answer is the whole change's.
///
/// Scenario: `tests/test_orders.py` reaches `shop/rates.py`, and `tests/test_alone.py` and `tests/test_idle.py` load nothing; the change edits `rates.py` and `test_alone.py`. Each of the three tests is asked about, the first by its path from the top written with `//`; and then none.
///
/// Expected behavior:
/// - `test_orders.py` has the two hops to `rates.py`;
/// - `test_alone.py`, which the change touches, and `test_idle.py`, which it does not owe, have none;
/// - each answer names the same tests owed and the same causes;
/// - asked about none, the answer holds none.
#[test]
fn the_test_asked_about_has_its_chain_where_one_joins_it() {
    let base = with(
        &SHOP,
        "tests/test_idle.py",
        "def test_no():\n    assert 1\n",
    );
    let head = with(&base, "shop/rates.py", "RATE = 2\n");
    let head = with(
        &head,
        "tests/test_alone.py",
        "def test_one():\n    assert 2\n",
    );
    let ask = |test: &str| asked(&base, &head, Some(test));

    let orders = ask("//tests/test_orders.py");
    let (alone, idle) = (ask("tests/test_alone.py"), ask("tests/test_idle.py"));

    assert_eq!(hops(&orders).len(), 2);
    let none = |path: &str| {
        Some(Sought {
            path: path.to_owned(),
            chain: None,
        })
    };
    assert_eq!(alone.asked, none("tests/test_alone.py"));
    assert_eq!(idle.asked, none("tests/test_idle.py"));
    for other in [&alone, &idle] {
        assert_eq!(
            (&other.tests, &other.causes),
            (&orders.tests, &orders.causes)
        );
    }
    assert_eq!(asked(&base, &head, None).asked, None);
}

/// A test as far from two touched files ends where its chain does: the shortest, and the first of the shortest by the paths of its files, though the start that it ends at comes last by path.
///
/// Scenario: the change edits `shop/a.py` and `shop/z.py`; `shop/b.py` loads `shop/z.py` and `shop/y.py` loads `shop/a.py`, so the paths cross, and `tests/test_cross.py` loads both `shop/b.py` and `shop/y.py`. Its chain is asked.
///
/// Expected behavior:
/// - the test is owed two certain hops from `shop/z.py`, which pulls it;
/// - its chain goes through `shop/b.py` to `shop/z.py`, the end that the list names.
#[test]
fn a_test_two_hops_from_two_touched_files_ends_where_its_chain_does() {
    let base = [
        ("shop/__init__.py", ""),
        ("shop/a.py", "A = 1\n"),
        ("shop/b.py", "import shop.z\n"),
        ("shop/y.py", "import shop.a\n"),
        ("shop/z.py", "Z = 1\n"),
        ("tests/test_cross.py", "import shop.y\nimport shop.b\n"),
    ];
    let edited = with(&with(&base, "shop/a.py", "A = 2\n"), "shop/z.py", "Z = 2\n");

    let impacted = asked(&base, &edited, Some("tests/test_cross.py"));

    assert_eq!(
        owed(&impacted),
        these(&[("tests/test_cross.py", "2 shop/z.py")])
    );
    assert_eq!(impacted.causes[0].start, "shop/z.py");
    assert_eq!(
        hops(&impacted),
        [
            (
                "tests/test_cross.py",
                Some(2),
                "shop/b.py",
                "import statement"
            ),
            ("shop/b.py", Some(1), "shop/z.py", "import statement"),
        ]
    );
}

/// Where the change edits a package's `__init__.py` so that it now makes a name that an untouched file imports from it, the chain goes on from that file to the `__init__.py`, which the lookup reads.
///
/// Scenario: `app/use.py` holds `from pkg import sub`, and `tests/test_use.py` loads `app.use`. The change adds a module `__getattr__` to `pkg/__init__.py`, which may answer for `sub`, so that the edge of `use.py` to `pkg/sub.py` is possible on the head and certain on the base; then, of the same base, it binds `sub = 1` instead. The test's chain is asked.
///
/// Expected behavior:
/// - each time, the test is owed two certain hops from `pkg/__init__.py`, which pulls it: `use.py` is no end;
/// - the chain goes from the test to `app/use.py`, then over that file's edge to `pkg/__init__.py`.
#[test]
fn a_package_file_that_now_makes_a_name_is_where_a_chain_goes_on() {
    let base = [
        ("app/__init__.py", ""),
        ("app/use.py", "from pkg import sub\n"),
        ("pkg/__init__.py", ""),
        ("pkg/sub.py", "X = 1\n"),
        ("tests/test_use.py", "import app.use\n"),
    ];
    let answering = "def __getattr__(name):\n    raise AttributeError(name)\n";
    let test = Some("tests/test_use.py");

    for text in [answering, "sub = 1\n"] {
        let edited = with(&base, "pkg/__init__.py", text);
        let impacted = asked(&base, &edited, test);

        assert_eq!(
            owed(&impacted),
            these(&[("tests/test_use.py", "2 pkg/__init__.py")]),
            "{text}"
        );
        assert_eq!(impacted.causes[0].start, "pkg/__init__.py", "{text}");
        let ends: Vec<(&str, &str)> = hops(&impacted)
            .iter()
            .map(|(file, _, imports, _)| (*file, *imports))
            .collect();
        assert_eq!(
            ends,
            [
                ("tests/test_use.py", "app/use.py"),
                ("app/use.py", "pkg/__init__.py")
            ],
            "{text}"
        );
    }
}

/// Where the package whose `__init__.py` the change edits stands under no root, as a helper package that a conftest loads through its basedir, the chain goes on to that `__init__.py` all the same: the `__init__.py` of the folder of the file that the lookup gave.
///
/// Scenario: the one root is `src`, which holds `pkg/core.py`; `tests/conftest.py` holds `from helpers import tools`, which the basedir `tests` gives, and `tests/test_one.py` loads `pkg.core`. The change binds `tools = 1` in `tests/helpers/__init__.py`, so that the conftest's edge to `tests/helpers/tools.py` is possible on the head and certain on the base. The test's chain is asked.
///
/// Expected behavior:
/// - the test is owed two certain hops from `tests/helpers/__init__.py`, which pulls it: the conftest is no end;
/// - the chain goes from the test to the conftest, then over its edge to `tests/helpers/__init__.py`.
#[test]
fn a_helper_package_s_file_that_now_makes_a_name_is_where_a_chain_goes_on() {
    let project = "[project]\n";
    let base = [
        ("pyproject.toml", project),
        ("src/pkg/__init__.py", ""),
        ("src/pkg/core.py", "X = 1\n"),
        ("tests/conftest.py", "from helpers import tools\n"),
        ("tests/helpers/__init__.py", ""),
        ("tests/helpers/tools.py", "X = 1\n"),
        ("tests/test_one.py", "import pkg.core\n"),
    ];
    let edited = with(&base, "tests/helpers/__init__.py", "tools = 1\n");
    let projects = MemoryProjects::new().with(
        project.as_bytes(),
        Reading::Roots(vec![StatedRoot::itself("src")]),
    );
    let engine = engine(&edited, history(&base, &edited), projects);

    let impacted = engine
        .impact(
            &Asked::at(FOLDER),
            &Asking::of(None, Some("tests/test_one.py")),
        )
        .unwrap();

    assert_eq!(
        owed(&impacted),
        these(&[("tests/test_one.py", "2 tests/helpers/__init__.py")])
    );
    assert_eq!(impacted.causes[0].start, "tests/helpers/__init__.py");
    let ends: Vec<(&str, &str)> = hops(&impacted)
        .iter()
        .map(|(file, _, imports, _)| (*file, *imports))
        .collect();
    assert_eq!(
        ends,
        [
            ("tests/test_one.py", "tests/conftest.py"),
            ("tests/conftest.py", "tests/helpers/__init__.py")
        ]
    );
}

/// Where the package whose `__init__.py` the change edits is also a project of its own, whose root gives the module that the lookup finds a name that holds no package, the chain goes on to that `__init__.py` all the same.
///
/// Scenario: the top is a root, and `a/pyproject.toml` states the root `a`, so that `a/x.py` is the module `x`; `app/use.py` holds `from a import x`, and `tests/test_use.py` loads `app.use`. The change binds `x = 1` in `a/__init__.py`. The test's chain is asked.
///
/// Expected behavior:
/// - the test is owed two certain hops from `a/__init__.py`, which pulls it: `use.py` is no end;
/// - the chain goes from the test to `app/use.py`, then over that file's edge to `a/__init__.py`.
#[test]
fn a_nested_project_s_package_file_that_now_makes_a_name_is_where_a_chain_goes_on() {
    let project = "[a]\n";
    let base = [
        ("a/__init__.py", ""),
        ("a/pyproject.toml", project),
        ("a/x.py", "X = 1\n"),
        ("app/__init__.py", ""),
        ("app/use.py", "from a import x\n"),
        ("tests/test_use.py", "import app.use\n"),
    ];
    let edited = with(&base, "a/__init__.py", "x = 1\n");
    let projects = MemoryProjects::new().with(
        project.as_bytes(),
        Reading::Roots(vec![StatedRoot::itself("a")]),
    );
    let engine = engine(&edited, history(&base, &edited), projects);

    let impacted = engine
        .impact(
            &Asked::at(FOLDER),
            &Asking::of(None, Some("tests/test_use.py")),
        )
        .unwrap();

    assert_eq!(
        owed(&impacted),
        these(&[("tests/test_use.py", "2 a/__init__.py")])
    );
    assert_eq!(impacted.causes[0].start, "a/__init__.py");
    let ends: Vec<(&str, &str)> = hops(&impacted)
        .iter()
        .map(|(file, _, imports, _)| (*file, *imports))
        .collect();
    assert_eq!(
        ends,
        [
            ("tests/test_use.py", "app/use.py"),
            ("app/use.py", "a/__init__.py")
        ]
    );
}

/// Where the lookup that moved does not read the `__init__.py` of its file's folder, as where the change moves a root and the start loads that package by another statement, the chain ends at the start, though the change edits the `__init__.py`.
///
/// Scenario: `a/pyproject.toml` states the root `a`, so that the second line of `app/use.py`, `import x`, loads `a/x.py`; its first line, `import a`, loads `a/__init__.py`. The change removes `a/pyproject.toml`, so that the top no longer gives `x`, and adds a comment to `a/__init__.py`. The test's chain is asked.
///
/// Expected behavior:
/// - the test is owed one certain hop from `app/use.py`, which the change leaves alone and whose edges it moves: `a/__init__.py` is no end;
/// - the chain is the one hop from the test to `app/use.py`.
#[test]
fn a_folder_s_package_file_that_another_statement_loads_is_no_end() {
    let project = "[a]\n";
    let base = [
        ("a/__init__.py", ""),
        ("a/pyproject.toml", project),
        ("a/x.py", "X = 1\n"),
        ("app/__init__.py", ""),
        ("app/use.py", "import a\nimport x\n"),
        ("tests/test_use.py", "import app.use\n"),
    ];
    let edited = with(
        &without(&base, "a/pyproject.toml"),
        "a/__init__.py",
        "# note\n",
    );
    let projects = MemoryProjects::new().with(
        project.as_bytes(),
        Reading::Roots(vec![StatedRoot::itself("a")]),
    );
    let engine = engine(&edited, history(&base, &edited), projects);

    let impacted = engine
        .impact(
            &Asked::at(FOLDER),
            &Asking::of(None, Some("tests/test_use.py")),
        )
        .unwrap();

    assert_eq!(
        owed(&impacted),
        these(&[("tests/test_use.py", "1 moved app/use.py")])
    );
    assert_eq!(impacted.causes[0].start, "app/use.py");
    assert_eq!(
        hops(&impacted),
        [(
            "tests/test_use.py",
            Some(1),
            "app/use.py",
            "import statement"
        )]
    );
}

/// A test module whose edge to its folder's `__init__.py` is pytest's, which no statement gives, ends at itself where the change moves its lookup and edits that `__init__.py`.
///
/// Scenario: `a/pyproject.toml` states the root `a`, so that the test module `a/test_x.py`'s `import x` loads `a/x.py`, and pytest loads `a/__init__.py` before it. The change removes `a/pyproject.toml` and adds a comment to `a/__init__.py`.
///
/// Expected behavior:
/// - the test is owed at no hop, its chain ending at itself, which the change leaves alone and whose edges it moves; it pulls itself.
#[test]
fn a_test_module_s_own_package_file_is_no_end_of_a_lookup_that_does_not_read_it() {
    let project = "[a]\n";
    let base = [
        ("a/__init__.py", ""),
        ("a/pyproject.toml", project),
        ("a/test_x.py", "import x\n"),
        ("a/x.py", "X = 1\n"),
    ];
    let edited = with(
        &without(&base, "a/pyproject.toml"),
        "a/__init__.py",
        "# note\n",
    );
    let projects = MemoryProjects::new().with(
        project.as_bytes(),
        Reading::Roots(vec![StatedRoot::itself("a")]),
    );
    let engine = engine(&edited, history(&base, &edited), projects);

    let impacted = engine
        .impact(&Asked::at(FOLDER), &Asking::of(None, None))
        .unwrap();

    assert_eq!(
        owed(&impacted),
        these(&[("a/test_x.py", "0 moved a/test_x.py")])
    );
    assert_eq!(impacted.causes[0].start, "a/test_x.py");
}
