// SPDX-License-Identifier: MIT OR Apache-2.0
//! A module named `setup.py`, which is no default input, beside the files of that name that stay one: at the top, with no `__init__.py` beside it, that no file imports by an import statement, and on any tree of the change that fails one of these (3.6 of `docs/spec/impact.md`).

use impact::{Actor, Ran};
use ports::{MemoryProjects, MemoryRevisions, Revision, Value};

use super::policy::{OWN, asked as policed, projects, table, text};
use super::recorded::{asked_of, recording};
use super::{SHOP, asked, owed, these, with};
use crate::check::tests::{FOLDER, commit, engine, tree};
use crate::engine::{Asked, Engine};
use crate::impact::{Asking, Ground, Impacted, Input, Unrecorded};

/// Returns the grounds of a change asked with no recording: `input` at `path`, in the group `toolchain`, where one is given, then the recording that is not given.
fn grounds(input: Option<&str>) -> Vec<Ground> {
    let input = input.map(|path| Ground::Input {
        paths: vec![(path.to_owned(), Input::Default("toolchain"))],
    });
    let unrecorded = Ground::Unrecorded(Unrecorded::NotGiven);
    input.into_iter().chain([unrecorded]).collect()
}

/// Returns the shop beside `shop/setup.py`, which holds `setup` and which `tests/test_setup.py` imports.
fn packaged(setup: &str) -> Vec<(&str, &str)> {
    let files = with(&SHOP, "shop/setup.py", setup);
    with(&files, "tests/test_setup.py", "import shop.setup\n")
}

/// Returns what `head`, as `HEAD`, owes against `origin/main`: two commits that each merge `left` and `right`, both made of `first`, into the other, so that `left` and `right` are their two merge bases.
fn crossed(
    first: &[(&str, &str)],
    left: &[(&str, &str)],
    right: &[(&str, &str)],
    head: &[(&str, &str)],
) -> Impacted {
    let history = MemoryRevisions::new()
        .with("c1", commit("c1", first))
        .with_parents("c2", commit("c2", left), &["c1"])
        .with_parents("c3", commit("c3", right), &["c1"])
        .with_parents("c4", commit("c4", head), &["c2", "c3"])
        .with_parents("c5", commit("c5", head), &["c3", "c2"])
        .named("HEAD", "c4")
        .named("origin/main", "c5")
        .with_default("origin/main");
    engine(head, history, MemoryProjects::new())
        .impact(&Asked::at(FOLDER), &Asking::of(None, None))
        .unwrap()
}

/// A module named `setup.py` beside an `__init__.py`, which another file imports, is no default input: a fresh recording narrows a change of it, and the tests that import it are owed.
///
/// Scenario: the shop beside `shop/setup.py`, which `tests/test_setup.py` imports; the change edits it, asked with a fresh recording of a whole run and with none.
///
/// Expected behavior:
/// - with the recording, the answer is narrowed and owes `tests/test_setup.py` by its chain of one hop to `shop/setup.py`;
/// - with none, the one ground is the recording that is not given, and the same test is owed.
#[test]
fn a_module_named_setup_py_is_no_input_and_the_tests_that_import_it_are_owed() {
    let base = packaged("STEPS = 1\n");
    let head = with(&base, "shop/setup.py", "STEPS = 2\n");
    let test = Actor::Test("tests/test_alone.py".to_owned());
    let read = Some(Ok(recording("c0", Ran::Whole, test)));

    let recorded = asked_of(&base, tree(Revision::Working, &head), 1, read);
    let plain = asked(&base, &head, None);

    let importer = these(&[("tests/test_setup.py", "1 shop/setup.py")]);
    assert_eq!(recorded.grounds, []);
    assert_eq!(owed(&recorded), importer);
    assert_eq!(
        (plain.grounds.clone(), owed(&plain)),
        (grounds(None), importer)
    );
}

/// A `setup.py` at the repository's top stays a default input, though an `__init__.py` stands beside it and a test imports it.
///
/// Scenario: the shop beside `__init__.py` and `setup.py` at its top, which `tests/test_setup.py` imports; the change edits `setup.py`.
///
/// Expected behavior:
/// - everything by `input`, at `setup.py` in the group `toolchain`.
#[test]
fn a_setup_py_at_the_top_stays_an_input() {
    let top = with(&with(&SHOP, "__init__.py", ""), "setup.py", "STEPS = 1\n");
    let base = with(&top, "tests/test_setup.py", "import setup\n");
    let head = with(&base, "setup.py", "STEPS = 2\n");

    assert_eq!(asked(&base, &head, None).grounds, grounds(Some("setup.py")));
}

/// A `setup.py` below the top with no `__init__.py` in its folder stays a default input, though a test imports it.
///
/// Scenario: the shop beside `tools/setup.py`, which `tests/test_tools.py` imports, and no `tools/__init__.py`; the change edits it.
///
/// Expected behavior:
/// - everything by `input`, at `tools/setup.py`.
#[test]
fn a_setup_py_with_no_init_py_beside_it_stays_an_input() {
    let loose = with(&SHOP, "tools/setup.py", "STEPS = 1\n");
    let base = with(&loose, "tests/test_tools.py", "import tools.setup\n");
    let head = with(&base, "tools/setup.py", "STEPS = 2\n");

    let grounded = asked(&base, &head, None).grounds;
    assert_eq!(grounded, grounds(Some("tools/setup.py")));
}

/// A `setup.py` in a package that no other file imports by an import statement stays a default input, though a test names it in a string.
///
/// Scenario: the shop beside `shop/setup.py`, which no file names; then beside it and `tests/test_setup.py`, which loads it by its name in a string; each change edits it.
///
/// Expected behavior:
/// - each is everything by `input`, at `shop/setup.py`.
#[test]
fn a_setup_py_that_no_file_imports_by_an_import_statement_stays_an_input() {
    let alone = with(&SHOP, "shop/setup.py", "STEPS = 1\n");
    let loads = "import importlib\nimportlib.import_module(\"shop.setup\")\n";
    let named = with(&alone, "tests/test_setup.py", loads);

    let edited = |base: &[(&str, &str)]| {
        let head = with(base, "shop/setup.py", "STEPS = 2\n");
        asked(base, &head, None).grounds
    };

    let input = grounds(Some("shop/setup.py"));
    assert_eq!((edited(&alone), edited(&named)), (input.clone(), input));
}

/// A `setup.py` whose `__init__.py` the change adds or removes stays a default input, since one tree of the change holds it with none beside it.
///
/// Scenario: the shop beside `kit/setup.py`, which `tests/test_kit.py` imports; one change adds `kit/__init__.py` and edits `kit/setup.py`; another removes `kit/__init__.py` and edits it.
///
/// Expected behavior:
/// - each is everything by `input`, at `kit/setup.py`.
#[test]
fn a_setup_py_whose_init_py_the_change_adds_or_removes_stays_an_input() {
    let kit = with(&SHOP, "kit/setup.py", "STEPS = 1\n");
    let loose = with(&kit, "tests/test_kit.py", "import kit.setup\n");
    let packed = with(&loose, "kit/__init__.py", "");

    let added = asked(&loose, &with(&packed, "kit/setup.py", "STEPS = 2\n"), None);
    let removed = asked(&packed, &with(&loose, "kit/setup.py", "STEPS = 2\n"), None);

    let input = grounds(Some("kit/setup.py"));
    assert_eq!((added.grounds, removed.grounds), (input.clone(), input));
}

/// A `setup.py` that the change adds is read on the head alone, which holds it: a module there is no input, and one that no file imports is one.
///
/// Scenario: the shop; one change adds `shop/setup.py` and `tests/test_setup.py`, which imports it; another adds `shop/setup.py` alone.
///
/// Expected behavior:
/// - the first has the one ground of the recording that is not given;
/// - the second is everything by `input`, at `shop/setup.py`.
#[test]
fn a_setup_py_that_the_change_adds_is_read_on_the_head_alone() {
    let module = asked(&SHOP, &packaged("STEPS = 1\n"), None);
    let alone = asked(&SHOP, &with(&SHOP, "shop/setup.py", "STEPS = 1\n"), None);

    assert_eq!(module.grounds, grounds(None));
    assert_eq!(alone.grounds, grounds(Some("shop/setup.py")));
}

/// A `setup.py` that the change removes is read on the bases alone, which hold it: a module there is no input, and one that no file imports is one.
///
/// Scenario: the shop beside `shop/setup.py`, which `tests/test_setup.py` imports, and a change that removes both; the shop beside `shop/setup.py` alone, and a change that removes it.
///
/// Expected behavior:
/// - the first has the one ground of the recording that is not given;
/// - the second is everything by `input`, at `shop/setup.py`.
#[test]
fn a_setup_py_that_the_change_removes_is_read_on_the_bases_alone() {
    let module = asked(&packaged("STEPS = 1\n"), &SHOP, None);
    let alone = asked(&with(&SHOP, "shop/setup.py", "STEPS = 1\n"), &SHOP, None);

    assert_eq!(module.grounds, grounds(None));
    assert_eq!(alone.grounds, grounds(Some("shop/setup.py")));
}

/// With two merge bases, a `setup.py` stays a default input where one of them holds it with no `__init__.py` beside it, though the other and the head do.
///
/// Scenario: `c1`, the shop beside `kit/setup.py`, which `tests/test_kit.py` imports; `c2` adds `kit/__init__.py`, and `c3` leaves the shop as `c1` holds it; each is merged into the other, the head holding `kit/__init__.py` and an edit of `kit/setup.py`.
///
/// Expected behavior:
/// - the merge bases are `c2` and `c3`;
/// - the answer is everything by `input`, at `kit/setup.py`.
#[test]
fn a_setup_py_on_two_merge_bases_that_disagree_stays_an_input() {
    let kit = with(&SHOP, "kit/setup.py", "STEPS = 1\n");
    let loose = with(&kit, "tests/test_kit.py", "import kit.setup\n");
    let packed = with(&loose, "kit/__init__.py", "");
    let head = with(&packed, "kit/setup.py", "STEPS = 2\n");

    let disagreed = crossed(&loose, &packed, &loose, &head);

    assert_eq!(disagreed.base.commits, ["c2", "c3"]);
    assert_eq!(disagreed.grounds, grounds(Some("kit/setup.py")));
}

/// With two merge bases, a `setup.py` that the change leaves as one of them holds it is read on that one too: where no file imports it there, it stays a default input.
///
/// Scenario: `c1`, the shop beside `shop/setup.py`, which no file imports; `c2` edits it, and `c3` adds `tests/test_setup.py`, which imports it; each is merged into the other, the head holding both.
///
/// Expected behavior:
/// - the merge bases are `c2` and `c3`;
/// - the answer is everything by `input`, at `shop/setup.py`.
#[test]
fn a_setup_py_that_a_merge_base_holds_untouched_is_read_there_too() {
    let alone = with(&SHOP, "shop/setup.py", "STEPS = 1\n");
    let edited = with(&alone, "shop/setup.py", "STEPS = 2\n");

    let untouched = crossed(
        &alone,
        &edited,
        &packaged("STEPS = 1\n"),
        &packaged("STEPS = 2\n"),
    );

    assert_eq!(untouched.base.commits, ["c2", "c3"]);
    assert_eq!(untouched.grounds, grounds(Some("shop/setup.py")));
}

/// A `setup.py` that is a module stays a default input of a group that a folder of its path is in.
///
/// Scenario: the shop beside a project at `.github/actions/pack/`, an action, whose package `pack` holds `__init__.py`, `setup.py` and `run.py`, which imports it; the change edits `pack/setup.py`.
///
/// Expected behavior:
/// - everything by `input`, at that `setup.py` in the group `ci`.
#[test]
fn a_module_named_setup_py_stays_in_the_group_of_its_folder() {
    const SETUP: &str = ".github/actions/pack/pack/setup.py";
    let project = with(&SHOP, ".github/actions/pack/pyproject.toml", "");
    let package = with(&project, ".github/actions/pack/pack/__init__.py", "");
    let run = with(
        &package,
        ".github/actions/pack/pack/run.py",
        "import pack.setup\n",
    );
    let base = with(&run, SETUP, "STEPS = 1\n");
    let head = with(&base, SETUP, "STEPS = 2\n");

    let input = Ground::Input {
        paths: vec![(SETUP.to_owned(), Input::Default("ci"))],
    };
    let unrecorded = Ground::Unrecorded(Unrecorded::NotGiven);
    assert_eq!(asked(&base, &head, None).grounds, [input, unrecorded]);
}

/// A module named `setup.py` is no path of the group `toolchain`, so a policy that declines the group leaves it neither unread nor an input.
///
/// Scenario: the shop beside `shop/setup.py`, which `tests/test_setup.py` imports, and `ordy.toml`, whose policy declines `toolchain`; the change edits `shop/setup.py`.
///
/// Expected behavior:
/// - the one ground is the recording that is not given.
#[test]
fn a_module_named_setup_py_is_no_path_of_a_declined_group() {
    let base = with(&packaged("STEPS = 1\n"), "ordy.toml", OWN);
    let head = with(&base, "shop/setup.py", "STEPS = 2\n");
    let decline = ("decline", Value::List(vec![text("toolchain")]));

    let declined = policed(&base, &head, projects(&[(OWN, &table(&[decline]))])).unwrap();

    assert_eq!(declined.grounds, grounds(None));
}
