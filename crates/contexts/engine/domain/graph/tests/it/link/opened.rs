// SPDX-License-Identifier: MIT OR Apache-2.0
//! The head of a change under an open start written from its base, held to the head linked whole byte for byte: the files that asked an open start above a file added or removed, and that move for no other reason, given their edges into the files added beside their own; on changes drawn over codebases whose files call to import modules or list those under an open start, and on cases written by hand.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use facts::{Call, Callee, Facts, Place, Values};
use fastrand::Rng;
use ordy_graph::{Found, LazyMode};

use super::changed::{Side, changed};
use super::head::{Heads, heads};
use super::relink::{calling, fuller, importing};
use crate::written::{in_projects, spelled, written};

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
