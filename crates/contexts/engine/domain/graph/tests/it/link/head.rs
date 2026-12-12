// SPDX-License-Identifier: MIT OR Apache-2.0
//! The head of a change written from its base, held to the head linked whole byte for byte: on codebases drawn from seeds and changes drawn over them, the base's graph overlaid with the files that the change touches and its candidates, relinked on the head and given whole, the files removed and each name that the head gives otherwise.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use facts::{Call, Callee, Defined, Definition, Facts, Place, Values};
use fastrand::Rng;
use ordy_graph::{
    Asks, Builder, Codebase, Found, Given, Gives, Graph, Head, Kind, LazyMode, Moves, NameLayer,
    PathChange, Relinking, Within, basedirs, extends_its_path, head_overlay, kind, link, moves,
    names_moved,
};

use super::changed::{Side, changed, kept};
use super::relink::{calling, fuller, importing, relinked_beside};
use crate::written::{in_projects, spelled, written};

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

/// Returns the table of names of `graph`: what each dotted name that
/// `within` holds gives.
fn table(graph: &Graph<'_, Head>, within: Within<'_>) -> BTreeMap<String, Gives> {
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
        .filter(|(name, _)| within.holds(name))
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
    /// Those of them given their edges beside their own.
    pub(super) beside: BTreeSet<String>,
    /// Each name that `names_moved` does not hold, nor any name above or
    /// beneath one, whose entry the head linked whole gives otherwise than
    /// the base, with each name whose entry the table read within the names
    /// moved gives otherwise than the table read whole.
    pub(super) escaped: Vec<String>,
    /// How many files the change added, removed, the names that moved, the
    /// files relinked that keep a missing import, and the files given their
    /// edges beside their own.
    counts: [usize; 5],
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
    let Moves { whole, beside } = moves(&change, &kept, &base_graph);
    let taken: BTreeSet<String> = whole.union(&beside).cloned().collect();
    linking.extend(taken.iter().map(String::as_str));
    let added: BTreeSet<&str> = after.difference(&before).copied().collect();
    let beside_paths: BTreeSet<&str> = beside.iter().map(String::as_str).collect();
    let second_side: Vec<(&str, Kind, &Facts)> = head
        .iter()
        .map(|(path, facts)| (path.as_str(), kind(path), facts))
        .collect();
    let gave = relinked_beside(
        &second_side,
        (found, lazy),
        (&linking, (&beside_paths, &added)),
    )
    .ok()?;
    let names_moved = names_moved(&change, &kept);
    let within = Within::Moved(&names_moved);
    let names = read_table(&second_side, found, lazy, within)?;
    let overlay = head_overlay(
        &base_graph,
        (&gave.rows, &beside, &removed),
        (&names, within),
    )
    .ok()?;
    let was = table(&base_graph, within);
    let escaped = escaped(
        (
            &table(&base_graph, Within::Every),
            &read_table(&second_side, found, lazy, Within::Every)?,
        ),
        &names,
        within,
    );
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
        escaped,
        counts: [
            after.difference(&before).count(),
            removed.len(),
            moved,
            missing.count(),
            beside.len(),
        ],
        beside,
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
    within: Within<'_>,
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
    Some(relinking.table(within))
}

/// Returns each name that `within` does not hold whose entry `head`, the
/// head's whole table, gives otherwise than `base`, the base's; and each
/// name whose entry `read`, the head's table read within, gives otherwise
/// than `head`, or that one of them gives and the other does not where
/// `within` holds it.
fn escaped(
    (base, head): (&BTreeMap<String, Gives>, &BTreeMap<String, Gives>),
    read: &BTreeMap<String, Gives>,
    within: Within<'_>,
) -> Vec<String> {
    let names: BTreeSet<&String> = base.keys().chain(head.keys()).collect();
    let outside = names
        .into_iter()
        .filter(|name| !within.holds(name) && base.get(*name) != head.get(*name));
    let inside = head
        .keys()
        .chain(read.keys())
        .filter(|name| within.holds(name) && head.get(*name) != read.get(*name));
    outside.chain(inside).cloned().collect()
}

/// The head of a drawn change written from its base is, byte for byte, the head linked whole.
///
/// Scenario: 400 codebases are drawn from the seeds 0 to 399, the even seeds under given roots and the odd ones under several projects, and over each a change, as `changed.rs` draws them; both sides are linked whole, each file of the kind that its path gives. The change's candidates, the files whose missing imports' installing may move, and the files that it adds or edits are relinked on the second side; the first side's graph is overlaid by `head_overlay` with each file relinked given its rows whole, each file removed, and each name that the second side's table of names, read by a relinking of it from its paths within the names that the change may move (`names_moved`), gives otherwise given what it gives there.
///
/// Expected behavior:
/// - the snapshot that the overlay writes is the second side's own bytes;
/// - every name whose entry the change moves is one that `names_moved` gives, one above such a name or one beneath it, and the table read within those names gives each of them what the table read whole gives;
/// - the draws add at least 150 files, remove at least 150, move at least 150 names, and relink at least 150 files that keep a missing import.
#[test]
fn the_head_of_a_drawn_change_written_from_its_base_is_the_head_linked_whole_byte_for_byte() {
    let mut counts = [0_usize; 5];
    for seed in 0..400 {
        let written = written_from_base(seed).unwrap();

        assert!(
            written.overlaid == written.whole,
            "seed {seed}: the bytes differ"
        );
        assert!(
            written.escaped.is_empty(),
            "seed {seed}: names whose entries moved outside the names moved: {:?}",
            written.escaped
        );
        for (count, more) in counts.iter_mut().zip(written.counts) {
            *count += more;
        }
    }
    let [added, removed, moved, missing, _] = counts;
    assert!(added >= 150, "files added: {added}");
    assert!(removed >= 150, "files removed: {removed}");
    assert!(moved >= 150, "names moved: {moved}");
    assert!(
        missing >= 150,
        "files relinked that keep a missing import: {missing}"
    );
}

/// Returns the head of the change drawn from `seed` over a codebase drawn
/// as `fuller` draws it, with strings, declarations and calls that import
/// a module or list the modules under an open start, and each file one
/// time in two a call more that imports or lists the modules under the
/// package of a name that a path spells, open, written from its base and
/// linked whole; none where a step that the test holds elsewhere gives
/// nothing.
fn written_from_fuller(seed: u64) -> Option<Heads> {
    let mut rng = Rng::with_seed(seed);
    let drawn = if seed.is_multiple_of(2) {
        written(&mut rng)
    } else {
        in_projects(&mut rng)
    };
    let mut base: Side = fuller(&drawn, &mut rng).into_iter().collect();
    let spelled = spelled(&drawn.paths, &drawn.roots);
    let packages: BTreeSet<&str> = spelled
        .iter()
        .filter_map(|name| name.rsplit_once('.').map(|(package, _)| package))
        .collect();
    let packages: Vec<&str> = packages.into_iter().collect();
    for facts in base.values_mut() {
        let callee = rng.choice([
            Callee::ImportModule,
            Callee::IterModules,
            Callee::WalkPackages,
        ]);
        if let (true, Some(package), Some(callee)) = (rng.bool(), rng.choice(&packages), callee) {
            facts.calls.push(Call {
                callee,
                called: None,
                start: None,
                value: Values::Open {
                    prefix: format!("{package}."),
                    suffix: String::new(),
                },
                place: Place {
                    line: NonZeroU32::new(905).unwrap_or(NonZeroU32::MIN),
                    column: NonZeroU32::MIN,
                },
                last: NonZeroU32::new(905).unwrap_or(NonZeroU32::MIN),
                within: None,
            });
        }
    }
    let (head, edited) = changed(&mut rng, &base);
    heads(
        (&base, &head),
        &edited,
        (&drawn.found_to_link(), drawn.lazy),
    )
}

/// The head of a drawn change over a codebase whose files call to import modules or list those under an open start is, byte for byte, the head linked whole, the files that asked an open start above a file added or removed given their edges beside their own.
///
/// Scenario: 400 codebases are drawn from the seeds 0 to 399 as `fuller` draws them, the even seeds under given roots and the odd ones under several projects: beside each statement drawn, literals of dotted names, declarations that load them, and calls that import one or list the modules under one, open; over each a change is drawn as `changed.rs` draws it, and its head is written from its base as above, the files that `moves` takes beside relinked for their edges into the files added alone, given beside their own.
///
/// Expected behavior:
/// - the snapshot that the overlay writes is the second side's own bytes, and no entry moves outside the names moved;
/// - at least 150 files are given their edges beside their own.
#[test]
fn the_head_of_a_change_under_an_open_start_written_from_its_base_is_the_head_linked_whole() {
    let mut beside = 0;
    for seed in 0..400 {
        let written = written_from_fuller(seed).unwrap();

        assert!(
            written.overlaid == written.whole,
            "seed {seed}: the bytes differ"
        );
        assert!(
            written.escaped.is_empty(),
            "seed {seed}: {:?}",
            written.escaped
        );
        beside += written.counts[4];
    }
    assert!(beside >= 150, "files given their edges beside: {beside}");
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

/// An `__init__.py` edited so that it comes to extend its path, or no longer does, moves the names beneath its package, and the head written from its base is the head linked whole.
///
/// Scenario: two roots, `a` and `b`; `a/pkg/__init__.py`, `b/pkg/sub.py` and `a/app.py`. The change edits `a/pkg/__init__.py` alone: once from assigning nothing to assigning `__path__` at its top level, and once back.
///
/// Expected behavior:
/// - no name whose entry the change moves is outside the names moved, those above them and those beneath them;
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

        let written = heads((&base, &head), &edited, (&found, LazyMode::Normal)).unwrap();

        assert!(written.escaped.is_empty(), "{how}: {:?}", written.escaped);
        assert!(written.overlaid == written.whole, "{how}: the bytes differ");
    }
}

/// Returns the facts of a file that calls `import_module` on the open
/// prefix `prefix`.
fn opening(prefix: &str) -> Facts {
    let open = Values::Open {
        prefix: prefix.to_owned(),
        suffix: String::new(),
    };
    calling(vec![(Callee::ImportModule, open)])
}

/// A file that asked an open start above a file added or removed, and moves for no other reason, is given its edges beside its own; one whose start a namespace portion moves is relinked whole; and each head written from its base is the head linked whole.
///
/// Scenario: from the top, `app.py` imports the open prefix `pkg.`, beside `pkg/__init__.py`, `pkg/a.py`, `pkg/sub/__init__.py` and `pkg/sub/c.py`. The changes, each alone: `pkg/b.py` added; `pkg/a.py` removed; `pkg/new/d.py` added, a namespace package's first file; `pkg/sub/__init__.py` removed. Apart, under the roots `a` and `b`, `a/app.py` imports the open prefix `pkg.` beside the namespace package's `a/pkg/x.py`, and the change adds `b/pkg/y.py`, a portion of it in the other root.
///
/// Expected behavior:
/// - on each of the four changes, `app.py` is given its edges beside its own;
/// - on the portion added, `a/app.py` is relinked whole;
/// - each head written from its base is the head linked whole, byte for byte.
#[test]
fn a_file_that_asked_an_open_start_above_a_file_added_or_removed_is_given_its_edges_beside() {
    let base: Side = [
        ("app.py", opening("pkg.")),
        ("pkg/__init__.py", calling(Vec::new())),
        ("pkg/a.py", calling(Vec::new())),
        ("pkg/sub/__init__.py", calling(Vec::new())),
        ("pkg/sub/c.py", calling(Vec::new())),
    ]
    .into_iter()
    .map(|(path, facts)| (path.to_owned(), facts))
    .collect();
    let top = Found::Given(vec![".".to_owned()]);
    let changes: [(&str, bool); 4] = [
        ("pkg/b.py", true),
        ("pkg/a.py", false),
        ("pkg/new/d.py", true),
        ("pkg/sub/__init__.py", false),
    ];
    for (path, added) in changes {
        let mut head = base.clone();
        if added {
            head.insert(path.to_owned(), calling(Vec::new()));
        } else {
            head.remove(path);
        }

        let written = heads((&base, &head), &BTreeSet::new(), (&top, LazyMode::Normal)).unwrap();

        assert!(
            written.beside.contains("app.py"),
            "{path}: {:?}",
            written.beside
        );
        assert!(
            written.overlaid == written.whole,
            "{path}: the bytes differ"
        );
    }
    let portions: Side = [
        ("a/app.py", opening("pkg.")),
        ("a/pkg/x.py", calling(Vec::new())),
    ]
    .into_iter()
    .map(|(path, facts)| (path.to_owned(), facts))
    .collect();
    let mut head = portions.clone();
    head.insert("b/pkg/y.py".to_owned(), calling(Vec::new()));
    let roots = Found::Given(vec!["a".to_owned(), "b".to_owned()]);

    let written = heads(
        (&portions, &head),
        &BTreeSet::new(),
        (&roots, LazyMode::Normal),
    )
    .unwrap();

    assert!(written.taken.contains("a/app.py") && !written.beside.contains("a/app.py"));
    assert!(
        written.overlaid == written.whole,
        "the portion: the bytes differ"
    );
}

/// A file that asked an open start above a file added, and keeps a missing import whose installing the change may move, is relinked whole, and the head written from its base is the head linked whole.
///
/// Scenario: from the top, `app.py` imports the open prefix `pkg.` and `extra.gone`, which `extra/__init__.py` stands on the way of and no file gives; `extra/__init__.py` imports `app`, beside `pkg/__init__.py` and `pkg/a.py`. The change adds `pkg/b.py`.
///
/// Expected behavior:
/// - `app.py` is relinked whole, not given its edges beside its own;
/// - the head written from its base is the head linked whole, byte for byte.
#[test]
fn a_file_that_asked_an_open_start_and_whose_missing_import_may_move_is_relinked_whole() {
    let mut app = opening("pkg.");
    app.imports.push(importing("extra.gone", 2));
    let mut extra = calling(Vec::new());
    extra.imports.push(importing("app", 1));
    let base: Side = [
        ("app.py", app),
        ("extra/__init__.py", extra),
        ("pkg/__init__.py", calling(Vec::new())),
        ("pkg/a.py", calling(Vec::new())),
    ]
    .into_iter()
    .map(|(path, facts)| (path.to_owned(), facts))
    .collect();
    let mut head = base.clone();
    head.insert("pkg/b.py".to_owned(), calling(Vec::new()));
    let top = Found::Given(vec![".".to_owned()]);

    let written = heads((&base, &head), &BTreeSet::new(), (&top, LazyMode::Normal)).unwrap();

    assert!(written.taken.contains("app.py"), "{:?}", written.taken);
    assert!(!written.beside.contains("app.py"), "{:?}", written.beside);
    assert!(written.overlaid == written.whole, "the bytes differ");
}
