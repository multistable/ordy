// SPDX-License-Identifier: MIT OR Apache-2.0
//! The head of a range written from its base: what the change of a revision against its one merge base owes, the head written from the base's graph where the base's layer of names answers the change, is what it owes with the head linked whole, asked of the working tree that holds the same files; and where the layer does not answer, the head is linked whole.

use std::collections::BTreeMap;

use ports::{MemoryProjects, MemoryRevisions, MemoryTree, Revision, TreePath};

use super::{Files, SHOP, owed, with, without};
use crate::check::tests::{Checking, FOLDER, commit, engine, engine_of, history, tree};
use crate::engine::{Asked, Engine, seen_heads, written_heads};
use crate::impact::Asking;

/// Returns the tests that `engine`'s change owes, each with why, asked of
/// the head's commit, `c2`, against its merge base, and of the working tree
/// holding the head, with how many heads were written from their base for
/// each.
fn both(engine: &Checking) -> [(Vec<(String, String)>, usize); 2] {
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

        let engine = engine(head, history(&base, head), MemoryProjects::new());
        let [(fixed, written), (standing, linked)] = both(&engine);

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
    let engine = engine(&head, history(&base, &head), MemoryProjects::new());
    let [(fixed, written), (standing, linked)] = both(&engine);

    assert_eq!(fixed, standing);
    assert_eq!((written, linked), (0, 0));
    assert_eq!(
        engine.heads_had(),
        BTreeMap::from([("not one base", 1), ("projects", 1)])
    );
}

/// An engine that links every head whole writes none from its base, owes what one that writes them owes, and counts each head as linked whole.
///
/// Scenario: over `shop`, `rates.py` edited, asked of the head's commit against its merge base by an engine that writes heads and by one alike that links every head whole.
///
/// Expected behavior:
/// - both owe the same tests, each for the same reason;
/// - the first writes the head from its base and counts it `written`; the second writes none and counts it `linked whole`.
#[test]
fn an_engine_that_links_every_head_whole_writes_none_and_owes_the_same() {
    let head = with(&SHOP, "shop/rates.py", "RATE = 2\n");
    let writing = engine(&head, history(&SHOP, &head), MemoryProjects::new());
    let linking = engine(&head, history(&SHOP, &head), MemoryProjects::new()).linking_heads_whole();
    let [(from_base, written), _] = both(&writing);
    let [(whole, none), _] = both(&linking);

    assert_eq!(from_base, whole);
    assert_eq!((written, none), (1, 0));
    assert_eq!(writing.heads_had()["written"], 1);
    assert_eq!(linking.heads_had(), BTreeMap::from([("linked whole", 2)]));
}

/// A head written from its base is never kept: asked again, it is written again.
///
/// Scenario: over `shop`, `rates.py` edited, the head's commit asked twice against its merge base of one engine.
///
/// Expected behavior:
/// - the head is written from its base each time, and never taken as kept.
#[test]
fn a_head_written_from_its_base_is_never_kept() {
    let head = with(&SHOP, "shop/rates.py", "RATE = 2\n");
    let engine = engine(&head, history(&SHOP, &head), MemoryProjects::new());
    let _ = written_heads();
    let asked = Asked::at(FOLDER).at_revision("c2");
    for _ in 0..2 {
        engine.impact(&asked, &Asking::of(None, None)).unwrap();
    }

    assert_eq!(written_heads(), 2);
    assert_eq!(engine.heads_had(), BTreeMap::from([("written", 2)]));
}

/// Returns the engine over `shop` whose base, its commit `c1`, holds `base`, and whose head, its commit `c2` and the working tree, holds `head`; each with a link at `shop/alias.py` to `rates.py`.
fn linked(base: &Files<'_>, head: &Files<'_>) -> Checking {
    let link = |tree: MemoryTree| {
        tree.with_link(TreePath::new("shop/alias.py").unwrap(), "rates.py")
            .unwrap()
    };
    let history = MemoryRevisions::new()
        .with("c1", link(commit("c1", base)))
        .with_parents("c2", link(commit("c2", head)), &["c1"])
        .named("HEAD", "c2")
        .named("origin/main", "c1")
        .with_default("origin/main");
    engine_of(
        link(tree(Revision::Working, head)),
        history,
        MemoryProjects::new(),
    )
}

/// A range whose change touches a file that a path through a link reads is answered with the head linked whole; one whose change touches no link is written from its base.
///
/// Scenario: `shop` with a link at `shop/alias.py` to `rates.py` on both sides; one change edits `rates.py`, read through the link, and another edits `tests/test_alone.py`. Each is asked of the head's commit against its merge base and of the working tree holding the same files.
///
/// Expected behavior:
/// - each change owes, asked of the commit, the tests that it owes asked of the working tree;
/// - the first head is linked whole, counted `links`; the second is written from its base.
#[test]
fn a_range_that_touches_a_file_read_through_a_link_is_answered_with_the_head_linked_whole() {
    let through = linked(&SHOP, &with(&SHOP, "shop/rates.py", "RATE = 2\n"));
    let beside = linked(
        &SHOP,
        &with(
            &SHOP,
            "tests/test_alone.py",
            "def test_two():\n    assert 2\n",
        ),
    );
    let [(fixed, written), (standing, _)] = both(&through);
    let [(fixed_beside, written_beside), (standing_beside, _)] = both(&beside);

    assert_eq!(fixed, standing);
    assert_eq!(fixed_beside, standing_beside);
    assert_eq!((written, written_beside), (0, 1));
    assert_eq!(through.heads_had()["links"], 1);
}

/// A range whose head and base have several merge bases is answered with the head linked whole.
///
/// Scenario: over `shop`, `c2` edits `rates.py` and `c3` edits `orders.py`, each from `c1`; `c4` merges `c2` and `c3`, and `c5` merges `c3` and `c2`. The change of `c4` is asked against `c5`, whose merge bases are `c2` and `c3`.
///
/// Expected behavior:
/// - no head is written from a base, and the head is counted `not one base`.
#[test]
fn a_range_with_several_merge_bases_is_answered_with_the_head_linked_whole() {
    let rates = with(&SHOP, "shop/rates.py", "RATE = 2\n");
    let orders = with(&SHOP, "shop/orders.py", "import shop.rates\nTAX = 1\n");
    let both_sides = with(&rates, "shop/orders.py", "import shop.rates\nTAX = 1\n");
    let history = MemoryRevisions::new()
        .with("c1", commit("c1", &SHOP))
        .with_parents("c2", commit("c2", &rates), &["c1"])
        .with_parents("c3", commit("c3", &orders), &["c1"])
        .with_parents("c4", commit("c4", &both_sides), &["c2", "c3"])
        .with_parents("c5", commit("c5", &both_sides), &["c3", "c2"])
        .named("HEAD", "c4")
        .with_default("c5");
    let engine = engine(&both_sides, history, MemoryProjects::new());
    let _ = written_heads();
    let asked = Asked::at(FOLDER).at_revision("c4");
    let _ = engine.impact(&asked, &Asking::of(Some("c5"), None));

    assert_eq!(written_heads(), 0);
    assert_eq!(engine.heads_had(), BTreeMap::from([("not one base", 1)]));
}

/// A range: the files of its base, those of its head, and the roots asked.
type Range<'a> = (
    Vec<(&'a str, &'a str)>,
    Vec<(&'a str, &'a str)>,
    &'a [&'a str],
);

/// Returns the bytes of the head of `head`'s commit, `c2`, against its merge base, the base `base`, written from its base by an engine that writes heads, and linked whole by one alike that links every head whole, the head's roots asked `roots`.
fn snapshots(base: &Files<'_>, head: &Files<'_>, roots: &[&str]) -> [Vec<u8>; 2] {
    let asked = Asked::at(FOLDER)
        .at_revision("c2")
        .with_roots(roots.iter().map(|root| (*root).to_owned()));
    let writing = engine(head, history(base, head), MemoryProjects::new());
    let linking = engine(head, history(base, head), MemoryProjects::new()).linking_heads_whole();
    let _ = seen_heads();
    writing.impact(&asked, &Asking::of(None, None)).unwrap();
    let [written, _] = seen_heads();
    linking.impact(&asked, &Asking::of(None, None)).unwrap();
    let [_, linked] = seen_heads();
    [written, linked]
}

/// The head of a range written from its base is, byte for byte, the head linked whole, files removed, moved and an `__init__.py` that comes to extend its path among them.
///
/// Scenario: over `shop`, `shop/rates.py` removed; `tests/test_alone.py` removed; `tests/test_orders.py` moved to `tests/unit/test_orders.py`; `shop/discounts.py` added; and, apart, under the roots `a` and `b`, `a/pkg/__init__.py` edited to assign `__path__` beside `b/pkg/sub.py`, which `a/tests/test_sub.py` imports. Each head is asked of its commit against its merge base, by an engine that writes heads and by one that links every head whole.
///
/// Expected behavior:
/// - each head is written from its base, and its bytes are those of the head linked whole.
#[test]
fn a_head_written_from_its_base_is_the_head_linked_whole_byte_for_byte() {
    let moved = with(
        &without(&SHOP, "tests/test_orders.py"),
        "tests/unit/test_orders.py",
        "import shop.orders\n",
    );
    let extending = "__path__ = __import__(\"pkgutil\").extend_path(__path__, __name__)\n";
    let rooted: Vec<(&str, &str)> = vec![
        ("a/pkg/__init__.py", ""),
        ("a/tests/test_sub.py", "import pkg.sub\n"),
        ("b/pkg/sub.py", "X = 1\n"),
    ];
    let ranges: Vec<Range<'_>> = vec![
        (SHOP.to_vec(), without(&SHOP, "shop/rates.py"), &[]),
        (SHOP.to_vec(), without(&SHOP, "tests/test_alone.py"), &[]),
        (SHOP.to_vec(), moved, &[]),
        (
            SHOP.to_vec(),
            with(&SHOP, "shop/discounts.py", "CUT = 1\n"),
            &[],
        ),
        (
            rooted.clone(),
            with(&rooted, "a/pkg/__init__.py", extending),
            &["a", "b"],
        ),
    ];
    for (at, (base, head, roots)) in ranges.iter().enumerate() {
        let [written, linked] = snapshots(base, head, roots);

        assert!(!written.is_empty(), "range {at}: no head was written");
        assert!(written == linked, "range {at}: the bytes differ");
    }
}

/// A range whose change adds or removes a stub or a Cython source is answered with the head linked whole, since whether a missing import of a file that the change does not relink is an extension module may turn on it (2.90 of `docs/spec/graph.md`); one that edits a stub is written from its base, and is the head linked whole byte for byte.
///
/// Scenario: over `shop`, `shop/uses.py` imports `shop._fast`, which no file of the codebase gives. One change adds `shop/_fast.pyi`; one, from a base that holds it, removes it; one adds `shop/_fast.pyx`; and one edits `shop/_fast.pyi`. Each head is asked of its commit against its merge base, by an engine that writes heads, and the last by one that links every head whole too.
///
/// Expected behavior:
/// - the first three heads are linked whole, none written from its base, each counted `extension modules`;
/// - the fourth is written from its base, and its bytes are those of the head linked whole.
#[test]
fn a_range_that_adds_or_removes_a_stub_or_a_cython_source_is_answered_with_the_head_linked_whole() {
    let uses = with(&SHOP, "shop/uses.py", "import shop._fast\n");
    let stubbed = with(&uses, "shop/_fast.pyi", "def go() -> None: ...\n");
    let cython = with(&uses, "shop/_fast.pyx", "def go():\n    pass\n");
    let edited = with(&stubbed, "shop/_fast.pyi", "def go(n: int) -> None: ...\n");
    let whole = |(base, head): (&Files<'_>, &Files<'_>)| {
        let writing = engine(head, history(base, head), MemoryProjects::new());
        let _ = seen_heads();
        let asked = Asked::at(FOLDER).at_revision("c2");
        writing.impact(&asked, &Asking::of(None, None)).unwrap();
        let [written, _] = seen_heads();
        let had = writing.heads_had().get("extension modules").copied();
        (written.is_empty(), had)
    };

    let ranges = [(&uses, &stubbed), (&stubbed, &uses), (&uses, &cython)];
    let answered = ranges.map(|(base, head)| whole((base, head)));
    let [written, linked] = snapshots(&stubbed, &edited, &[]);

    assert_eq!(answered, [(true, Some(1)); 3]);
    assert!(!written.is_empty() && written == linked);
}
