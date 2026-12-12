// SPDX-License-Identifier: MIT OR Apache-2.0
//! A change of each kind: a file edited, added, removed and moved, one at a path through a link, one whose line ends alone differ, a conftest, and a helper that pytest's path gives (2.1 to 2.3, 2.5, 3.3 and 3.4 of `docs/spec/impact.md`).

use ports::{MemoryProjects, MemoryRevisions, MemoryTree, Reading, Revision, StatedRoot, TreePath};

use super::{SHOP, asked, hops, owed, these, with, without};
use crate::check::tests::{FOLDER, commit, engine, engine_of, history, tree};
use crate::engine::{Asked, Engine};
use crate::impact::Asking;

/// A file that the change edits owes each test that reaches it and no other, and a test that the change edits is owed by itself.
///
/// Scenario: `tests/test_orders.py` loads `shop/orders.py`, which loads `shop/rates.py`; one change edits `rates.py`, and another edits `rates.py` and `tests/test_alone.py`, which loads nothing.
///
/// Expected behavior:
/// - the first owes `test_orders.py` alone, two certain hops from `rates.py`, of a suite of two, and `rates.py` pulls one test;
/// - the second owes both, `test_alone.py` as changed, and each of the two changed files pulls one, in the order of their paths;
/// - no changed file goes untested.
#[test]
fn an_edited_file_owes_the_tests_that_reach_it_and_an_edited_test_is_owed() {
    let one = with(&SHOP, "shop/rates.py", "RATE = 2\n");
    let two = with(
        &one,
        "tests/test_alone.py",
        "def test_one():\n    assert 2\n",
    );

    let (one, two) = (asked(&SHOP, &one, None), asked(&SHOP, &two, None));

    let pulls = |impacted: &crate::impact::Impacted| -> Vec<(String, usize)> {
        let causes = impacted.causes.iter();
        causes
            .map(|cause| (cause.start.clone(), cause.tests))
            .collect()
    };
    let orders = ("tests/test_orders.py", "2 shop/rates.py");
    assert_eq!(owed(&one), these(&[orders]));
    assert_eq!(one.suite.len(), 2);
    assert_eq!(pulls(&one), [("shop/rates.py".to_owned(), 1)]);
    assert_eq!(
        owed(&two),
        these(&[("tests/test_alone.py", "changed"), orders])
    );
    assert_eq!(
        pulls(&two),
        [
            ("shop/rates.py".to_owned(), 1),
            ("tests/test_alone.py".to_owned(), 1)
        ]
    );
    assert!(one.untested.is_empty() && two.untested.is_empty());
}

/// A file that the change adds and that nothing loads owes no test and goes untested, and a test that it adds is owed by itself.
///
/// Scenario: the change adds `shop/new.py`, which nothing loads, and `tests/test_new.py`, which loads `shop/rates.py`.
///
/// Expected behavior:
/// - `tests/test_new.py` alone is owed, as changed, of a suite of three;
/// - `shop/new.py` alone goes untested.
#[test]
fn an_added_file_goes_untested_where_nothing_loads_it_and_an_added_test_is_owed() {
    let added = with(&SHOP, "shop/new.py", "x = 1\n");
    let added = with(&added, "tests/test_new.py", "import shop.rates\n");

    let impacted = asked(&SHOP, &added, None);

    assert_eq!(owed(&impacted), these(&[("tests/test_new.py", "changed")]));
    assert_eq!(impacted.suite.len(), 3);
    assert_eq!(impacted.untested, ["shop/new.py"]);
}

/// A file that the change removes owes each test that reached it, though the head holds neither the file nor an edge to it.
///
/// Scenario: the change removes `shop/rates.py`, which `shop/orders.py` still loads; and one removes `tests/test_alone.py`.
///
/// Expected behavior:
/// - the first owes `test_orders.py`, two hops from `rates.py`, the second over an edge that the base alone holds;
/// - the second owes nothing, of a suite of one.
#[test]
fn a_removed_file_owes_the_tests_that_reached_it() {
    let removed = asked(&SHOP, &without(&SHOP, "shop/rates.py"), None);
    let fewer = asked(&SHOP, &without(&SHOP, "tests/test_alone.py"), None);

    assert_eq!(
        owed(&removed),
        these(&[("tests/test_orders.py", "2 shop/rates.py")])
    );
    assert_eq!((owed(&fewer), fewer.suite.len()), (Vec::new(), 1));
}

/// What a next action may ask the head about is the file that pulls the most tests, of those that the head holds and that are no test.
///
/// Scenario: three changes: one edits `shop/rates.py`; one removes it; and one edits `tests/test_alone.py` and `tests/test_orders.py`.
///
/// Expected behavior:
/// - the first names `shop/rates.py`;
/// - the second, whose one cause the head no longer holds, and the third, whose causes are tests, name none.
#[test]
fn the_cause_that_a_next_action_may_name_is_one_that_the_head_holds_and_no_test() {
    let edited = with(&SHOP, "shop/rates.py", "RATE = 2\n");
    let removed = without(&SHOP, "shop/rates.py");
    let tests = with(&SHOP, "tests/test_alone.py", "x = 1\n");
    let tests = with(&tests, "tests/test_orders.py", "x = 1\n");

    let standing = |head: &super::Files<'_>| asked(&SHOP, head, None).standing;

    assert_eq!(standing(&edited).as_deref(), Some("shop/rates.py"));
    assert_eq!((standing(&removed), standing(&tests)), (None, None));
}

/// A file that the change moves is touched at both paths.
///
/// Scenario: the change moves `shop/rates.py` to `shop/prices.py`, its bytes the same, and edits no other file, so that `shop/orders.py` loads a file that is gone.
///
/// Expected behavior:
/// - `test_orders.py` is owed, its chain ending at `rates.py`, the path that the file left;
/// - `prices.py`, which nothing loads, goes untested.
#[test]
fn a_moved_file_is_touched_at_both_paths() {
    let moved = with(
        &without(&SHOP, "shop/rates.py"),
        "shop/prices.py",
        "RATE = 1\n",
    );

    let impacted = asked(&SHOP, &moved, None);

    assert_eq!(
        owed(&impacted),
        these(&[("tests/test_orders.py", "2 shop/rates.py")])
    );
    assert_eq!(impacted.untested, ["shop/prices.py"]);
}

/// A file that differs from the base's only by its line ends is not touched, and one that differs by more is.
///
/// Scenario: one change writes `shop/rates.py` with CRLF line ends and nothing else; another writes it so with a line more.
///
/// Expected behavior:
/// - the first owes nothing, and no file goes untested;
/// - the second owes `test_orders.py`.
#[test]
fn a_file_whose_line_ends_alone_differ_is_not_touched() {
    let turned = with(&SHOP, "shop/rates.py", "RATE = 1\r\n");
    let edited = with(&SHOP, "shop/rates.py", "RATE = 1\r\nFEE = 2\r\n");

    let (turned, edited) = (asked(&SHOP, &turned, None), asked(&SHOP, &edited, None));

    assert_eq!((owed(&turned), turned.untested.len()), (Vec::new(), 0));
    assert_eq!(
        owed(&edited),
        these(&[("tests/test_orders.py", "2 shop/rates.py")])
    );
}

/// A file at a path through a link is touched where the file whose bytes it holds is.
///
/// Scenario: on both sides `shop/tariff.py` is a link to `rates.py`, and `tests/test_tariff.py` loads `shop.tariff`; the change edits `shop/rates.py` and leaves the link as it was.
///
/// Expected behavior:
/// - `test_orders.py` is owed by `rates.py`, and `test_tariff.py` by `tariff.py`, which holds the same new bytes;
/// - each of the two is a cause.
#[test]
fn a_file_through_a_link_is_touched_where_its_bytes_are() {
    let base = with(&SHOP, "tests/test_tariff.py", "import shop.tariff\n");
    let head = with(&base, "shop/rates.py", "RATE = 2\n");
    let link = TreePath::new("shop/tariff.py").unwrap();
    let linked = |tree: MemoryTree| tree.with_link(link.clone(), "rates.py").unwrap();
    let history = MemoryRevisions::new()
        .with("c1", linked(commit("c1", &base)))
        .named("HEAD", "c1")
        .named("origin/main", "c1")
        .with_default("origin/main");
    let working = linked(tree(Revision::Working, &head));
    let engine = engine_of(working, history, MemoryProjects::new());

    let impacted = engine
        .impact(&Asked::at(FOLDER), &Asking::of(None, None))
        .unwrap();

    assert_eq!(
        owed(&impacted),
        these(&[
            ("tests/test_orders.py", "2 shop/rates.py"),
            ("tests/test_tariff.py", "1 shop/tariff.py"),
        ])
    );
    let causes = impacted.causes.iter().map(|cause| cause.start.as_str());
    assert_eq!(
        causes.collect::<Vec<_>>(),
        ["shop/rates.py", "shop/tariff.py"]
    );
}

/// A conftest that the change edits owes the tests beneath its folder and no other.
///
/// Scenario: `tests/api/conftest.py` stands above `tests/api/test_orders.py`, and `tests/test_rates.py` beside that folder; the change edits the conftest.
///
/// Expected behavior:
/// - `tests/api/test_orders.py` alone is owed, one hop from the conftest, which is no test of the suite of two.
#[test]
fn an_edited_conftest_owes_the_tests_beneath_its_folder() {
    let base = [
        ("tests/api/conftest.py", "import pytest\n"),
        (
            "tests/api/test_orders.py",
            "def test_place():\n    assert 1\n",
        ),
        ("tests/test_rates.py", "def test_rate():\n    assert 1\n"),
    ];
    let edited = with(&base, "tests/api/conftest.py", "import pytest\n\nx = 1\n");

    let impacted = asked(&base, &edited, None);

    assert_eq!(
        owed(&impacted),
        these(&[("tests/api/test_orders.py", "1 tests/api/conftest.py")])
    );
    assert_eq!(impacted.suite.len(), 2);
}

/// A test is owed by each mechanism that loads a file that the change touches: by a string as possibly, and by a declaration as certainly, as an import is; and a test whose call loads a module whose name it does not work out is owed possibly on every change, naming the call.
///
/// Scenario: beside the import of `SHOP`, `tests/test_named.py` loads `shop.rates` by a string folded from two, and `tests/test_stated.py` loads a name that it makes as it runs, beside the comment `# ordy: loads(shop.rates)`; `tests/test_open.py` loads by that name with no comment. The change edits `shop/rates.py`; the chains of the first two are asked.
///
/// Expected behavior:
/// - `test_named.py` is owed by one possible hop, known by a string, on the string's line;
/// - `test_stated.py` is owed by one certain hop, known by a declaration, on the comment's line;
/// - `test_open.py`, whose name nothing states, is owed possibly by no hop: its call of `importlib.import_module` on line 3 loads a module whose name it does not work out, so it may load any file.
#[test]
fn a_test_is_owed_by_a_string_possibly_and_by_a_declaration_certainly() {
    let base = with(
        &SHOP,
        "tests/test_named.py",
        "import importlib\n\nrates = importlib.import_module('shop.' + 'rates')\n",
    );
    let base = with(
        &base,
        "tests/test_open.py",
        "import importlib\n\nrates = importlib.import_module(name())\n",
    );
    let base = with(
        &base,
        "tests/test_stated.py",
        "import importlib\n\nrates = importlib.import_module(name())  # ordy: loads(shop.rates)\n",
    );
    let edited = with(&base, "shop/rates.py", "RATE = 2\n");

    let named = asked(&base, &edited, Some("tests/test_named.py"));
    let stated = asked(&base, &edited, Some("tests/test_stated.py"));

    assert_eq!(
        owed(&named),
        these(&[
            ("tests/test_named.py", "possible 1 shop/rates.py"),
            (
                "tests/test_open.py",
                "possible 0 unresolved tests/test_open.py:3 importlib.import_module"
            ),
            ("tests/test_orders.py", "2 shop/rates.py"),
            ("tests/test_stated.py", "1 shop/rates.py"),
        ])
    );
    let hop = |file, mechanism| [(file, Some(3), "shop/rates.py", mechanism)];
    assert_eq!(hops(&named), hop("tests/test_named.py", "string"));
    assert_eq!(hops(&stated), hop("tests/test_stated.py", "declared"));
}

/// A helper under `tests` that pytest loads by its bare name, and by `tests.helpers`, owes each test that loads it either way.
///
/// Scenario: the project's root is `src`; `conftest.py` stands in the top, and `tests`, which holds no `__init__.py`, holds `helpers.py`, which `tests/test_bare.py` imports as `helpers` and `tests/test_dotted.py` as `tests.helpers`. The change edits the helper; the chain of each test is asked.
///
/// Expected behavior:
/// - `test_bare.py` is owed one certain hop from the helper, through its own folder, which pytest puts on Python's path;
/// - `test_dotted.py` one possible hop, through the top, which the conftest's loading puts there;
/// - each hop is known by a basedir, on the import's line, and the helper does not go untested.
#[test]
fn a_helper_under_tests_owes_the_tests_that_load_it_by_its_bare_name_and_by_its_package() {
    let project = "[project]\n";
    let base = [
        ("conftest.py", ""),
        ("pyproject.toml", project),
        ("src/shop/__init__.py", ""),
        ("src/shop/rates.py", "RATE = 1\n"),
        ("tests/helpers.py", "import shop.rates\nH = 1\n"),
        ("tests/test_bare.py", "import helpers\n"),
        ("tests/test_dotted.py", "from tests.helpers import H\n"),
    ];
    let edited = with(&base, "tests/helpers.py", "import shop.rates\nH = 2\n");
    let projects = MemoryProjects::new().with(
        project.as_bytes(),
        Reading::Roots(vec![StatedRoot::itself("src")]),
    );
    let engine = engine(&edited, history(&base, &edited), projects);
    let asked = |test| {
        engine
            .impact(&Asked::at(FOLDER), &Asking::of(None, Some(test)))
            .unwrap()
    };

    let (by_name, by_package) = (asked("tests/test_bare.py"), asked("tests/test_dotted.py"));

    assert_eq!(
        owed(&by_name),
        these(&[
            ("tests/test_bare.py", "1 tests/helpers.py"),
            ("tests/test_dotted.py", "possible 1 tests/helpers.py"),
        ])
    );
    let hop = |file| [(file, Some(1), "tests/helpers.py", "basedir")];
    assert_eq!(hops(&by_name), hop("tests/test_bare.py"));
    assert_eq!(hops(&by_package), hop("tests/test_dotted.py"));
    assert_eq!(by_name.untested.len(), 0);
}
