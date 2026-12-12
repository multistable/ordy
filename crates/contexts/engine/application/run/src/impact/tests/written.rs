// SPDX-License-Identifier: MIT OR Apache-2.0
//! The head of a range written from its base: what the change of a revision against its one merge base owes, the head written from the base's graph where the base's layer of names answers the change, is what it owes with the head linked whole, asked of the working tree that holds the same files; and where the layer does not answer, the head is linked whole.

use ports::MemoryProjects;

use super::{Files, SHOP, owed, with, without};
use crate::check::tests::{FOLDER, engine, history};
use crate::engine::{Asked, Engine, written_heads};
use crate::impact::Asking;

/// Returns the tests that the change of `base` into `head` owes, each with
/// why, asked of the head's commit, `c2`, against its merge base, and of
/// the working tree holding `head`, with how many heads were written from
/// their base for each.
fn both(
    base: &Files<'_>,
    head: &Files<'_>,
    projects: MemoryProjects,
) -> [(Vec<(String, String)>, usize); 2] {
    let engine = engine(head, history(base, head), projects);
    let _ = written_heads();
    let at = |asked: Asked| {
        let impacted = engine.impact(&asked, &Asking::of(None, None)).unwrap();
        let tests = owed(&impacted)
            .into_iter()
            .map(|(path, why)| (path.to_owned(), why))
            .collect();
        (tests, written_heads())
    };
    [
        at(Asked::at(FOLDER).at_revision("c2")),
        at(Asked::at(FOLDER)),
    ]
}

/// A range whose change the base's layer of names answers owes, from the head written from its base, what it owes with the head linked whole.
///
/// Scenario: over `shop`, a package whose `orders.py` loads `rates.py`, which `tests/test_orders.py` reaches, beside `tests/test_alone.py`, eight changes are asked of the head's commit against its merge base and of the working tree holding the same files: `rates.py` edited; `shop/discounts.py` added and imported by `rates.py`; `rates.py` removed; `tests/test_rates.py` added, importing `shop.rates`; a module added at a name that `tests/test_alone.py` imports and that gave nothing; `shop/__init__.py` removed; `tests/conftest.py` added; and a module added at a name that `orders.py` loads exactly by `import_module`, of a part that no import can write.
///
/// Expected behavior:
/// - each change owes, asked of the commit, the tests that it owes asked of the working tree, each for the same reason;
/// - each head of a commit is written from its base, once, and each working tree's is linked whole.
#[test]
fn a_range_owes_from_the_head_written_from_its_base_what_it_owes_with_the_head_linked_whole() {
    let changes: Vec<Vec<(&str, &str)>> = vec![
        with(&SHOP, "shop/rates.py", "RATE = 2\n"),
        with(
            &with(&SHOP, "shop/rates.py", "import shop.discounts\nRATE = 2\n"),
            "shop/discounts.py",
            "CUT = 1\n",
        ),
        without(&SHOP, "shop/rates.py"),
        with(&SHOP, "tests/test_rates.py", "import shop.rates\n"),
        with(
            &with(&SHOP, "tests/test_alone.py", "import shop.later\n"),
            "shop/later.py",
            "",
        ),
        without(&SHOP, "shop/__init__.py"),
        with(&SHOP, "tests/conftest.py", ""),
        with(
            &with(
                &SHOP,
                "shop/orders.py",
                "import importlib\nimportlib.import_module(\"shop.0001_first\")\nimport shop.rates\n",
            ),
            "shop/0001_first.py",
            "",
        ),
    ];
    for (at, head) in changes.iter().enumerate() {
        let base: Vec<(&str, &str)> = if at == 4 {
            with(&SHOP, "tests/test_alone.py", "import shop.later\n")
                .into_iter()
                .filter(|(path, _)| *path != "shop/later.py")
                .collect()
        } else if at == 7 {
            with(
                &SHOP,
                "shop/orders.py",
                "import importlib\nimportlib.import_module(\"shop.0001_first\")\nimport shop.rates\n",
            )
        } else {
            SHOP.to_vec()
        };

        let [(fixed, written), (standing, linked)] = both(&base, head, MemoryProjects::new());

        assert_eq!(fixed, standing, "change {at}");
        assert_eq!((written, linked), (1, 0), "change {at}");
    }
}

/// A range whose change moves a project's file is answered with the head linked whole, and owes what the working tree owes.
///
/// Scenario: `shop` with a `pyproject.toml`; the change edits `rates.py` and the project's file. It is asked of the head's commit against its merge base and of the working tree holding the same files.
///
/// Expected behavior:
/// - the change owes, asked of the commit, the tests that it owes asked of the working tree;
/// - no head is written from its base.
#[test]
fn a_range_that_moves_a_projects_file_is_answered_with_the_head_linked_whole() {
    let base = with(&SHOP, "pyproject.toml", "[project]\nname = \"shop\"\n");
    let head = with(
        &with(&base, "shop/rates.py", "RATE = 2\n"),
        "pyproject.toml",
        "[project]\nname = \"shop\"\nversion = \"2\"\n",
    );
    let [(fixed, written), (standing, linked)] = both(&base, &head, MemoryProjects::new());

    assert_eq!(fixed, standing);
    assert_eq!((written, linked), (0, 0));
}
