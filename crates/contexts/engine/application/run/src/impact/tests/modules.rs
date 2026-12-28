// SPDX-License-Identifier: MIT OR Apache-2.0
//! A module named `setup.py`, which is no default input, beside the files of that name that stay one: at the top, with no `__init__.py` beside it, importing a build tool, not read whole, and on any tree of the change that fails one of these (3.6 of `docs/spec/impact.md`).

use impact::{Actor, Ran};
use ports::{MemoryProjects, MemoryRevisions, Revision, Value};

use super::policy::{OWN, asked as policed, projects, table, text};
use super::recorded::{asked_of, recording};
use super::{SHOP, asked, owed, these, with};
use crate::check::tests::{FOLDER, commit, engine, tree};
use crate::engine::{Asked, Engine};
use crate::impact::{Asking, Ground, Input, Unrecorded};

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

/// A module named `setup.py` beside an `__init__.py`, which imports no build tool, is no default input: a fresh recording narrows a change of it, and the tests that import it are owed.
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

/// A `setup.py` at the repository's top stays a default input, though an `__init__.py` stands beside it and it imports no build tool.
///
/// Scenario: the shop beside `__init__.py` and `setup.py` at its top, which imports nothing; the change edits `setup.py`.
///
/// Expected behavior:
/// - everything by `input`, at `setup.py` in the group `toolchain`.
#[test]
fn a_setup_py_at_the_top_stays_an_input() {
    let base = with(&with(&SHOP, "__init__.py", ""), "setup.py", "STEPS = 1\n");
    let head = with(&base, "setup.py", "STEPS = 2\n");

    assert_eq!(asked(&base, &head, None).grounds, grounds(Some("setup.py")));
}

/// A `setup.py` below the top with no `__init__.py` in its folder stays a default input.
///
/// Scenario: the shop beside `tools/setup.py`, which imports nothing, and no `tools/__init__.py`; the change edits it.
///
/// Expected behavior:
/// - everything by `input`, at `tools/setup.py`.
#[test]
fn a_setup_py_with_no_init_py_beside_it_stays_an_input() {
    let base = with(&SHOP, "tools/setup.py", "STEPS = 1\n");
    let head = with(&base, "tools/setup.py", "STEPS = 2\n");

    let grounded = asked(&base, &head, None).grounds;
    assert_eq!(grounded, grounds(Some("tools/setup.py")));
}

/// A `setup.py` in a package that imports `setuptools`, `distutils`, `skbuild` or `numpy`, whatever its hop word, stays a default input, and so does one that imports a package of the codebase of such a name.
///
/// Scenario: the shop beside `shop/setup.py`, which `tests/test_setup.py` imports, edited where it imports `setuptools` at import, `distutils.core` in a function, `skbuild` for types alone, and `numpy.distutils` in a function, as a package's own build file does; then where it imports `setuptools` beside a package `setuptools/` of the codebase's own.
///
/// Expected behavior:
/// - each is everything by `input`, at `shop/setup.py`.
#[test]
fn a_setup_py_that_imports_a_build_tool_stays_an_input() {
    let imports = [
        "import setuptools\n",
        "def build():\n    from distutils.core import setup\n",
        "from typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    import skbuild\n",
        "def configuration():\n    from numpy.distutils.misc_util import Configuration\n",
    ];
    let edited = imports.map(|imports| format!("{imports}STEPS = 2\n"));
    let own = with(&packaged(imports[0]), "setuptools/__init__.py", "");

    let tools = imports.iter().zip(&edited).map(|(imports, edited)| {
        let base = packaged(imports);
        asked(&base, &with(&base, "shop/setup.py", edited), None).grounds
    });
    let tools: Vec<Vec<Ground>> = tools.collect();
    let owned = asked(&own, &with(&own, "shop/setup.py", &edited[0]), None).grounds;

    let input = grounds(Some("shop/setup.py"));
    assert_eq!(tools, [(); 4].map(|()| input.clone()));
    assert_eq!(owned, input);
}

/// A `setup.py` in a package that a tree of the change does not read whole stays a default input, whether the head or the base reads it so.
///
/// Scenario: the shop beside `shop/setup.py`, which `tests/test_setup.py` imports; one change edits it into a text that the grammar refuses, another out of one.
///
/// Expected behavior:
/// - the first is everything by `input` and by the file not read whole;
/// - the second is everything by `input`.
#[test]
fn a_setup_py_that_a_tree_does_not_read_whole_stays_an_input() {
    let base = packaged("STEPS = 1\n");
    let broken = with(&base, "shop/setup.py", "def (\n");

    let into = asked(&base, &broken, None).grounds;
    let out_of = asked(&broken, &base, None).grounds;

    let mut unparsed = grounds(Some("shop/setup.py"));
    let files = vec!["shop/setup.py".to_owned()];
    unparsed.insert(1, Ground::Unparsed { files });
    assert_eq!(into, unparsed);
    assert_eq!(out_of, grounds(Some("shop/setup.py")));
}

/// A `setup.py` whose `__init__.py` the change adds or removes stays a default input, since one tree of the change holds it with none beside it.
///
/// Scenario: the shop beside `kit/setup.py`; one change adds `kit/__init__.py` and edits `kit/setup.py`; another removes `kit/__init__.py` and edits it.
///
/// Expected behavior:
/// - each is everything by `input`, at `kit/setup.py`.
#[test]
fn a_setup_py_whose_init_py_the_change_adds_or_removes_stays_an_input() {
    let loose = with(&SHOP, "kit/setup.py", "STEPS = 1\n");
    let packed = with(&loose, "kit/__init__.py", "");

    let added = asked(&loose, &with(&packed, "kit/setup.py", "STEPS = 2\n"), None);
    let removed = asked(&packed, &with(&loose, "kit/setup.py", "STEPS = 2\n"), None);

    let input = grounds(Some("kit/setup.py"));
    assert_eq!((added.grounds, removed.grounds), (input.clone(), input));
}

/// A `setup.py` that the change adds is read on the head alone, which holds it: a module there is no input, and a build file is one.
///
/// Scenario: the shop; one change adds `shop/setup.py`, which imports nothing, another one that imports `setuptools`.
///
/// Expected behavior:
/// - the first has the one ground of the recording that is not given;
/// - the second is everything by `input`, at `shop/setup.py`.
#[test]
fn a_setup_py_that_the_change_adds_is_read_on_the_head_alone() {
    let module = asked(&SHOP, &with(&SHOP, "shop/setup.py", "STEPS = 1\n"), None);
    let build = asked(
        &SHOP,
        &with(&SHOP, "shop/setup.py", "import setuptools\n"),
        None,
    );

    assert_eq!(module.grounds, grounds(None));
    assert_eq!(build.grounds, grounds(Some("shop/setup.py")));
}

/// With two merge bases, a `setup.py` stays a default input where one of them holds it with no `__init__.py` beside it, though the other and the head do.
///
/// Scenario: `c1`, the shop beside `kit/setup.py`; `c2` adds `kit/__init__.py`, and `c3` leaves the shop as `c1` holds it; each is merged into the other, the head holding `kit/__init__.py` and an edit of `kit/setup.py`.
///
/// Expected behavior:
/// - the merge bases are `c2` and `c3`;
/// - the answer is everything by `input`, at `kit/setup.py`.
#[test]
fn a_setup_py_on_two_merge_bases_that_disagree_stays_an_input() {
    let loose = with(&SHOP, "kit/setup.py", "STEPS = 1\n");
    let packed = with(&loose, "kit/__init__.py", "");
    let head = with(&packed, "kit/setup.py", "STEPS = 2\n");
    let history = MemoryRevisions::new()
        .with("c1", commit("c1", &loose))
        .with_parents("c2", commit("c2", &packed), &["c1"])
        .with_parents("c3", commit("c3", &loose), &["c1"])
        .with_parents("c4", commit("c4", &head), &["c2", "c3"])
        .with_parents("c5", commit("c5", &head), &["c3", "c2"])
        .named("HEAD", "c4")
        .named("origin/main", "c5")
        .with_default("origin/main");

    let crossed = engine(&head, history, MemoryProjects::new())
        .impact(&Asked::at(FOLDER), &Asking::of(None, None))
        .unwrap();

    assert_eq!(crossed.base.commits, ["c2", "c3"]);
    assert_eq!(crossed.grounds, grounds(Some("kit/setup.py")));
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
