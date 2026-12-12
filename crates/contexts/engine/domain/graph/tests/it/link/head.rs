// SPDX-License-Identifier: MIT OR Apache-2.0
//! The head of a change written from its base, held to the head linked whole byte for byte: on codebases drawn from seeds and changes drawn over them, the base's graph overlaid with the files that the change touches and its candidates, relinked on the head and given whole, the files removed and each name that the head gives otherwise.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use facts::{Callee, Defined, Definition, Facts, Place, Values};
use fastrand::Rng;
use ordy_graph::{
    Asks, Builder, Codebase, Found, Given, Gives, Graph, Head, Kind, NameLayer, PathChange,
    Relinking, basedirs, extends_its_path, head_overlay, kind, link, may_move,
};

use super::changed::{Side, changed, kept};
use super::relink::{calling, relinked};
use crate::written::{in_projects, written};

/// The seeds of the changes drawn whose base keeps a missing import that
/// the head leaves with no first part, which an overlay that keeps the
/// base's missing imports refuses.
const UNROOTED: [u64; 8] = [57, 76, 218, 440, 441, 469, 541, 548];

/// Returns `side` linked whole, each file of the kind that its path gives.
fn linked(side: &Side, found: &Found, lazy: ordy_graph::LazyMode) -> Option<Builder> {
    let files = side.iter().map(|(path, facts)| ordy_graph::Written {
        path,
        kind: kind(path),
        facts,
    });
    let codebase = Codebase {
        files: files.collect(),
        found,
        lazy,
    };
    link(&codebase).ok()
}

/// Returns the table of names of `graph`: what each dotted name gives.
fn table(graph: &Graph<'_, Head>) -> BTreeMap<String, Gives> {
    let gives = |given| match given {
        Given::Package => Gives::Package,
        Given::File(_) | Given::Several(_) | Given::Nothing => Gives::Files(
            graph
                .files_of(given)
                .into_iter()
                .filter_map(|file| graph.path(file).map(str::to_owned))
                .collect(),
        ),
    };
    graph
        .given()
        .map(|(name, given)| (name.to_owned(), gives(given)))
        .collect()
}

/// What writing the head of a change from its base gave: the bytes that
/// the overlay wrote and those of the head linked whole, with how many
/// files the change added and removed, how many names moved and how many
/// files relinked keep a missing import.
pub(super) struct Heads {
    /// The bytes that the overlay wrote.
    pub(super) overlaid: Vec<u8>,
    /// The bytes of the head linked whole.
    pub(super) whole: Vec<u8>,
    /// The files that the change may move.
    pub(super) taken: BTreeSet<String>,
    /// How many files the change added, removed, the names that moved, and
    /// the files relinked that keep a missing import.
    counts: [usize; 4],
}

/// Returns the head of the change drawn from `seed`, as `changed.rs` draws
/// it, written from its base and linked whole; none where a step that
/// the test holds elsewhere gives nothing.
fn written_from_base(seed: u64) -> Option<Heads> {
    let mut rng = Rng::with_seed(seed);
    let drawn = if seed.is_multiple_of(2) {
        written(&mut rng)
    } else {
        in_projects(&mut rng)
    };
    let base: Side = drawn.paths.iter().cloned().zip(drawn.facts()).collect();
    let (head, edited) = changed(&mut rng, &base);
    heads(
        (&base, &head),
        &edited,
        (&drawn.found_to_link(), drawn.lazy),
    )
}

/// Returns the head of the change from `base` to `head`, which edits the
/// files at `edited`, under the roots `found` and the lazy mode `lazy`,
/// written from its base and linked whole, each file of the kind that its
/// path gives: the base linked whole keeping the names that each file
/// asked, what may move relinked on the head with each file added or
/// edited, the head's names read from its paths, and the base's graph
/// overlaid by `head_overlay`. None where a step that the tests hold
/// elsewhere gives nothing.
pub(super) fn heads(
    (base, head): (&Side, &Side),
    edited: &BTreeSet<String>,
    (found, lazy): (&Found, ordy_graph::LazyMode),
) -> Option<Heads> {
    let first = linked(base, found, lazy)?;
    let paths: Vec<&str> = base.keys().map(String::as_str).collect();
    let bytes = kept(&first.asks(), &paths)?;
    let asks = Asks::read(&bytes, &paths)?;
    let first = first.freeze().ok()?;
    let second = linked(head, found, lazy)?.freeze().ok()?;
    let base_graph: Graph<'_, Head> = Graph::of(&first);
    let before: BTreeSet<&str> = base.keys().map(String::as_str).collect();
    let after: BTreeSet<&str> = head.keys().map(String::as_str).collect();
    let edited: BTreeSet<&str> = edited.iter().map(String::as_str).collect();
    let roots: Vec<String> = found.roots().into_iter().map(|root| root.folder).collect();
    let roots: Vec<&str> = roots.iter().map(String::as_str).collect();
    let basedirs = basedirs(&before);
    let change = PathChange {
        base: &before,
        head: &after,
        edited: &edited,
    };
    let kept = NameLayer {
        roots: &roots,
        basedirs: &basedirs,
        asks: &asks,
    };
    let removed: BTreeSet<&str> = before.difference(&after).copied().collect();
    let mut linking: BTreeSet<&str> = after.difference(&before).copied().collect();
    linking.extend(&edited);
    let taken = may_move(&change, &kept, &base_graph);
    linking.extend(taken.iter().map(String::as_str));
    let second_side: Vec<(&str, Kind, &Facts)> = head
        .iter()
        .map(|(path, facts)| (path.as_str(), kind(path), facts))
        .collect();
    let gave = relinked(&second_side, found, lazy, &linking).ok()?;
    let names = read_table(&second_side, found, lazy)?;
    let overlay = head_overlay(&base_graph, (&gave.rows, &removed), &names).ok()?;
    let was = table(&base_graph);
    let moved = names
        .iter()
        .filter(|(name, gives)| was.get(*name) != Some(gives));
    let moved = moved.count() + was.keys().filter(|name| !names.contains_key(*name)).count();
    let overlaid = base_graph.overlaid(&overlay).ok()?;
    let missing = gave.rows.values().filter(|rows| !rows.missing.is_empty());
    Some(Heads {
        overlaid: overlaid.as_bytes().to_vec(),
        whole: second.as_bytes().to_vec(),
        taken,
        counts: [
            after.difference(&before).count(),
            removed.len(),
            moved,
            missing.count(),
        ],
    })
}

/// Returns the table of names of the codebase whose files are `files`,
/// each its path, kind and facts, under the roots `found` and the lazy
/// mode `lazy`, as a relinking reads it, told which `__init__.py` files
/// extend their path.
fn read_table(
    files: &[(&str, Kind, &Facts)],
    found: &Found,
    lazy: ordy_graph::LazyMode,
) -> Option<BTreeMap<String, Gives>> {
    let by_path: BTreeMap<&str, &Facts> = files
        .iter()
        .map(|(path, _, facts)| (*path, *facts))
        .collect();
    let extending = |path: &str| {
        by_path
            .get(path)
            .is_some_and(|facts| extends_its_path(facts))
    };
    let kinds = files.iter().map(|(path, kind, _)| (*path, *kind)).collect();
    let relinking = Relinking::of(kinds, found, lazy, &extending).ok()?;
    Some(relinking.table())
}

/// The head of a drawn change written from its base is, byte for byte, the head linked whole.
///
/// Scenario: 400 codebases are drawn from the seeds 0 to 399, the even seeds under given roots and the odd ones under several projects, and over each a change, as `changed.rs` draws them; both sides are linked whole, each file of the kind that its path gives. The change's candidates, the files whose missing imports' installing may move, and the files that it adds or edits are relinked on the second side; the first side's graph is overlaid by `head_overlay` with each file relinked given its rows whole, each file removed, and each name that the second side's table of names, read by a relinking of it from its paths, gives otherwise given what it gives there.
///
/// Expected behavior:
/// - the snapshot that the overlay writes is the second side's own bytes;
/// - the draws add at least 150 files, remove at least 150, move at least 150 names, and relink at least 150 files that keep a missing import.
#[test]
fn the_head_of_a_drawn_change_written_from_its_base_is_the_head_linked_whole_byte_for_byte() {
    let mut counts = [0_usize; 4];
    for seed in 0..400 {
        let written = written_from_base(seed).unwrap();

        assert!(
            written.overlaid == written.whole,
            "seed {seed}: the bytes differ"
        );
        for (count, more) in counts.iter_mut().zip(written.counts) {
            *count += more;
        }
    }
    let [added, removed, moved, missing] = counts;
    assert!(added >= 150, "files added: {added}");
    assert!(removed >= 150, "files removed: {removed}");
    assert!(moved >= 150, "names moved: {moved}");
    assert!(
        missing >= 150,
        "files relinked that keep a missing import: {missing}"
    );
}

/// The head of a change that leaves a missing import of its base with no first part is, byte for byte, the head linked whole.
///
/// Scenario: the changes drawn from the seeds 57, 76, 218, 440, 441, 469, 541 and 548, as `changed.rs` draws them, each of whose bases keeps a missing import whose first part the head gives nothing; each head is written from its base as above.
///
/// Expected behavior:
/// - each overlay writes a snapshot, which is the second side's own bytes.
#[test]
fn the_head_of_a_change_that_unroots_a_missing_import_is_the_head_linked_whole_byte_for_byte() {
    for seed in UNROOTED {
        let written = written_from_base(seed).unwrap();

        assert!(
            written.overlaid == written.whole,
            "seed {seed}: the bytes differ"
        );
    }
}

/// Returns the facts of a file that states nothing, but for an assignment
/// of `__path__` at its top level, by which an `__init__.py` extends its
/// path (2.37 of `docs/spec/graph.md`).
fn extending() -> Facts {
    let mut facts = calling(Vec::new());
    facts.definitions.push(Definition {
        defined: Defined::Assignment,
        name: "__path__".to_owned(),
        place: Place {
            line: NonZeroU32::MIN,
            column: NonZeroU32::MIN,
        },
        within: None,
    });
    facts
}

/// An `__init__.py` edited so that it comes to extend its path, or no longer does, moves the module name of a file beneath its package in another root, and the head written from its base is the head linked whole.
///
/// Scenario: two roots, `a` and `b`; `a/pkg/__init__.py`, `b/pkg/sub.py` and `a/app.py`. The change edits `a/pkg/__init__.py` alone: once from assigning nothing to assigning `__path__` at its top level, and once back.
///
/// Expected behavior:
/// - `b/pkg/sub.py`, whose module name moves, is among the files that the change may move;
/// - each head written from its base is the head linked whole, byte for byte.
#[test]
fn an_init_edited_to_extend_its_path_moves_the_names_beneath_its_package() {
    let edits = [
        ("comes to extend", calling(Vec::new()), extending()),
        ("no longer extends", extending(), calling(Vec::new())),
    ];
    for (how, before, after) in edits {
        let base: Side = [
            ("a/app.py".to_owned(), calling(Vec::new())),
            ("a/pkg/__init__.py".to_owned(), before),
            ("b/pkg/sub.py".to_owned(), calling(Vec::new())),
        ]
        .into_iter()
        .collect();
        let mut head = base.clone();
        head.insert("a/pkg/__init__.py".to_owned(), after);
        let edited: BTreeSet<String> = ["a/pkg/__init__.py".to_owned()].into();
        let found = Found::Given(vec!["a".to_owned(), "b".to_owned()]);

        let written = heads(
            (&base, &head),
            &edited,
            (&found, ordy_graph::LazyMode::Normal),
        )
        .unwrap();

        assert!(
            written.taken.contains("b/pkg/sub.py"),
            "{how}: {:?}",
            written.taken
        );
        assert!(written.overlaid == written.whole, "{how}: the bytes differ");
    }
}

/// A file added where a child pytest's path names it, or beneath a folder that one names, moves the file that runs the program, and the head written from its base is the head linked whole.
///
/// Scenario: from the top, `run.py` runs pytest, given `tests/`, beside `tests/test_a.py`, and the change adds `tests/test_b.py`; apart, `run.py` runs pytest given `tests/test_b.py`, which names nothing until the change adds it; and, apart, a file is removed from beneath `tests/`. Each change touches nothing else.
///
/// Expected behavior:
/// - `run.py` is among the files that each change may move;
/// - each head written from its base is the head linked whole, byte for byte.
#[test]
fn a_file_added_at_or_beneath_a_child_pytest_s_path_moves_the_file_that_runs_it() {
    let running = |items: &[&str]| {
        let items = items.iter().map(|item| (*item).to_owned()).collect();
        calling(vec![(Callee::Pytest, Values::Known(items))])
    };
    let cases: [(&[&str], &[&str], &str, bool); 3] = [
        (&["tests/"], &["tests/test_a.py"], "tests/test_b.py", true),
        (
            &["tests/test_b.py"],
            &["tests/test_a.py"],
            "tests/test_b.py",
            true,
        ),
        (
            &["tests/"],
            &["tests/test_a.py", "tests/test_b.py"],
            "tests/test_b.py",
            false,
        ),
    ];
    for (items, files, moved, added) in cases {
        let mut base: Side = [("run.py".to_owned(), running(items))]
            .into_iter()
            .collect();
        for file in files {
            base.insert((*file).to_owned(), calling(Vec::new()));
        }
        let mut head = base.clone();
        if added {
            head.insert(moved.to_owned(), calling(Vec::new()));
        } else {
            head.remove(moved);
        }
        let found = Found::Given(vec![".".to_owned()]);

        let written = heads(
            (&base, &head),
            &BTreeSet::new(),
            (&found, ordy_graph::LazyMode::Normal),
        )
        .unwrap();

        assert!(
            written.taken.contains("run.py"),
            "{items:?}: {:?}",
            written.taken
        );
        assert!(
            written.overlaid == written.whole,
            "{items:?}: the bytes differ"
        );
    }
}
