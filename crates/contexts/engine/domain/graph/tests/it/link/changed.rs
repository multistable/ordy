// SPDX-License-Identifier: MIT OR Apache-2.0
//! The candidates of a change held against linking: on codebases drawn from seeds and changes drawn over them, every file that the change does not touch and whose module name, edges or edges into external packages differ between the two sides linked whole is a candidate, and the candidates relinked on the second side, as `relink.rs` relinks, give what it gives them linked whole.

use std::collections::{BTreeMap, BTreeSet};

use facts::{Callee, Facts, Values};
use fastrand::Rng;
use ordy_graph::{
    AskedBy, Asks, Builder, Codebase, Found, Graph, Head, Kind, LazyMode, NameLayer, PathChange,
    basedirs, link, may_move,
};

use super::head::heads;
use super::relink::{calling, relinked, rows};
use crate::written::{Written, in_projects, written};

/// A side of a change: each file's path with its facts.
pub(super) type Side = BTreeMap<String, Facts>;

/// The names of the files that a drawn change adds: some that the drawn
/// codebases' statements name, a conftest and a test module.
const ADDED: [&str; 8] = [
    "__init__.py",
    "a.py",
    "b.py",
    "c.py",
    "x.py",
    "conftest.py",
    "test_a.py",
    "__init__.py",
];

/// Returns `side` changed as `rng` draws: one to three steps, each a file
/// removed, a file added in a folder that holds one, with the facts of a
/// file of the side, or a file's facts replaced by another's; and the
/// paths that both sides hold with other facts.
pub(super) fn changed(rng: &mut Rng, side: &Side) -> (Side, BTreeSet<String>) {
    let mut head = side.clone();
    for _ in 0..rng.usize(1..=3) {
        let paths: Vec<String> = head.keys().cloned().collect();
        let (Some(one), Some(other)) = (rng.choice(&paths), rng.choice(&paths)) else {
            break;
        };
        match rng.usize(0..3) {
            0 if head.len() > 1 => {
                head.remove(one);
            }
            1 => {
                let folder = one.rsplit_once('/').map_or("", |(folder, _)| folder);
                let name = rng.choice(ADDED).unwrap_or("x.py");
                let path = if folder.is_empty() {
                    name.to_owned()
                } else {
                    format!("{folder}/{name}")
                };
                let facts = head.get(other).cloned();
                if let Some(facts) = facts.filter(|_| !head.contains_key(&path)) {
                    head.insert(path, facts);
                }
            }
            _ => {
                if let Some(facts) = head.get(other).cloned() {
                    head.insert(one.clone(), facts);
                }
            }
        }
    }
    let edited = head
        .iter()
        .filter(|(path, facts)| side.get(*path).is_some_and(|was| was != *facts));
    let edited = edited.map(|(path, _)| path.clone()).collect();
    (head, edited)
}

/// Returns `side` linked whole, under the roots that `found` gives and the
/// lazy mode of `drawn`; none where it holds a module twice.
fn linked(side: &Side, found: &ordy_graph::Found, drawn: &Written) -> Option<Builder> {
    let files = side.iter().map(|(path, facts)| ordy_graph::Written {
        path,
        kind: Written::kind(path),
        facts,
    });
    let codebase = Codebase {
        files: files.collect(),
        found,
        lazy: drawn.lazy,
    };
    link(&codebase).ok()
}

/// Every file that a drawn change moves is a candidate, and the candidates relinked on the second side give what it gives them linked whole.
///
/// Scenario: 500 codebases are drawn from the seeds 0 to 499, the even seeds by `written`, under given roots, and the odd ones by `in_projects`, under the roots of several projects; over each, one to three steps are drawn: a file removed, a file added beside another (a package's file, a module that statements name, a conftest or a test module) with the facts of a file of the codebase, or a file's facts replaced by another's. Both sides are linked whole, the first keeping the names that each file asked, and the candidates read from the paths of both sides, the paths edited, and the first side's roots, basedirs and those names, kept as bytes and read in place; with them, the files of the first side whose missing imports' installing the files that move, touched or removed may move.
///
/// Expected behavior:
/// - each file that both sides hold, unedited, whose module name, edges, edges into external packages, missing imports or unresolved calls differ between them, is a candidate;
/// - the candidates, relinked on the second side from the facts of the files that each round wants, have what the second side linked whole gives them;
/// - the draws move at least 400 files that the change does not touch, in at least 140 changes, and take fewer candidates in all than the second sides hold files.
#[test]
fn every_file_that_a_drawn_change_moves_is_a_candidate_and_relinking_the_candidates_gives_the_second_side()
 {
    let (mut moved, mut moving, mut taken, mut files) = (0_usize, 0_usize, 0_usize, 0_usize);
    for seed in 0..500 {
        let mut rng = Rng::with_seed(seed);
        let drawn = if seed % 2 == 0 {
            written(&mut rng)
        } else {
            in_projects(&mut rng)
        };
        let base: Side = drawn.paths.iter().cloned().zip(drawn.facts()).collect();
        let (head, edited) = changed(&mut rng, &base);
        let found = drawn.found_to_link();
        let first = linked(&base, &found, &drawn).unwrap();
        let raw = first.asks();
        let paths: Vec<&str> = base.keys().map(String::as_str).collect();
        let bytes = kept(&raw, &paths).unwrap();
        let asks = Asks::read(&bytes, &paths).unwrap();
        let second = linked(&head, &found, &drawn).unwrap();
        let calls = (first.unresolved_calls(), second.unresolved_calls());
        let (first, second) = (first.freeze().unwrap(), second.freeze().unwrap());
        let (first, second): (Graph<'_, Head>, Graph<'_, Head>) =
            (Graph::of(&first), Graph::of(&second));
        let before: BTreeSet<&str> = base.keys().map(String::as_str).collect();
        let after: BTreeSet<&str> = head.keys().map(String::as_str).collect();
        let edited_paths: BTreeSet<&str> = edited.iter().map(String::as_str).collect();
        let roots: Vec<String> = found.roots().into_iter().map(|root| root.folder).collect();
        let roots: Vec<&str> = roots.iter().map(String::as_str).collect();
        let change = PathChange {
            base: &before,
            head: &after,
            edited: &edited_paths,
        };

        let basedirs = basedirs(&before);
        let kept = NameLayer {
            roots: &roots,
            basedirs: &basedirs,
            asks: &asks,
        };

        let candidates = may_move(&change, &kept, &first);

        let kept = before
            .intersection(&after)
            .filter(|path| !edited_paths.contains(*path));
        let differing: Vec<&str> = kept
            .filter(|path| rows(&first, &calls.0, path) != rows(&second, &calls.1, path))
            .copied()
            .collect();
        for path in &differing {
            assert!(
                candidates.contains(*path),
                "seed {seed}: `{path}` moved and is no candidate: {:?} against {:?}, base {before:?}, head {after:?}, edited {edited:?} roots {roots:?} asks {:?} cands {candidates:?}",
                rows(&first, &calls.0, path),
                rows(&second, &calls.1, path),
                raw.iter().filter(|ask| ask.0 == *path).collect::<Vec<_>>()
            );
        }
        let linked: BTreeSet<&str> = candidates.iter().map(String::as_str).collect();
        let second_side: Vec<(&str, Kind, &Facts)> = head
            .iter()
            .map(|(path, facts)| (path.as_str(), Written::kind(path), facts))
            .collect();
        let relinked = relinked(&second_side, &found, drawn.lazy, &linked)
            .unwrap_or_else(|why| panic!("seed {seed}: {why}"));
        for path in &linked {
            assert_eq!(
                relinked.rows.get(*path),
                Some(&rows(&second, &calls.1, path)),
                "seed {seed}: `{path}` relinked"
            );
        }
        moved += differing.len();
        moving += usize::from(!differing.is_empty());
        taken += candidates.len();
        files += after.len();
    }
    assert!(moved >= 400, "files moved: {moved}");
    assert!(moving >= 140, "changes that move a file: {moving}");
    assert!(taken < files, "candidates {taken} of {files} files");
}

/// Returns the bytes that keep `asks`, each a file's path, a name that it
/// asked and how, of a side whose paths are `paths`, in order, as a run
/// keeps them with the side's graph.
pub(super) fn kept(asks: &[(String, String, AskedBy)], paths: &[&str]) -> Option<Vec<u8>> {
    let asked = asks
        .iter()
        .map(|(path, name, by)| (path.as_str(), name.as_str(), *by));
    Asks::written(asked, paths)
}

/// Returns `side` linked whole from the top, frozen; none where it holds a
/// module twice or the freeze refuses it.
fn frozen_from_the_top(side: &Side) -> Option<ordy_graph::Snapshot> {
    let found = Found::Given(vec![".".to_owned()]);
    let files = side.iter().map(|(path, facts)| ordy_graph::Written {
        path,
        kind: Written::kind(path),
        facts,
    });
    let codebase = Codebase {
        files: files.collect(),
        found: &found,
        lazy: LazyMode::Normal,
    };
    link(&codebase).ok()?.freeze().ok()
}

/// A file whose call lists the modules under an open start is a candidate where a file is added under the package that the start names, though it asks no name of the file added.
///
/// Scenario: from the top, `app.py` calls `iter_modules` on the open prefix `pkg.`, beside `pkg/__init__.py` and `pkg/a.py`; the change adds `pkg/b.py` and touches nothing else. The first side is linked whole, the names that each file asked kept, and the candidates read; both sides are linked whole.
///
/// Expected behavior:
/// - `app.py` asked no name under `pkg.b`, and its edges differ between the two sides;
/// - the candidates are `app.py` and `pkg/b.py`, the file added.
#[test]
fn a_file_that_lists_the_modules_under_an_open_start_is_a_candidate_where_a_file_is_added_under_it()
{
    let open = Values::Open {
        prefix: "pkg.".to_owned(),
        suffix: String::new(),
    };
    let app = calling(vec![(Callee::IterModules, open)]);
    let base: Side = [
        ("app.py".to_owned(), app),
        ("pkg/__init__.py".to_owned(), calling(Vec::new())),
        ("pkg/a.py".to_owned(), calling(Vec::new())),
    ]
    .into_iter()
    .collect();
    let mut head = base.clone();
    head.insert("pkg/b.py".to_owned(), calling(Vec::new()));
    let found = Found::Given(vec![".".to_owned()]);
    let files = base.iter().map(|(path, facts)| ordy_graph::Written {
        path,
        kind: Written::kind(path),
        facts,
    });
    let codebase = Codebase {
        files: files.collect(),
        found: &found,
        lazy: LazyMode::Normal,
    };
    let asked = link(&codebase).unwrap().asks();
    let paths: Vec<&str> = base.keys().map(String::as_str).collect();
    let bytes = kept(&asked, &paths).unwrap();
    let asks = Asks::read(&bytes, &paths).unwrap();
    let before: BTreeSet<&str> = base.keys().map(String::as_str).collect();
    let after: BTreeSet<&str> = head.keys().map(String::as_str).collect();
    let (edited, roots, basedirs) = (BTreeSet::new(), ["."], basedirs(&before));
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

    let (first, second) = (
        frozen_from_the_top(&base).unwrap(),
        frozen_from_the_top(&head).unwrap(),
    );
    let (first, second): (Graph<'_, Head>, Graph<'_, Head>) =
        (Graph::of(&first), Graph::of(&second));

    let candidates = may_move(&change, &kept, &first);

    let mine = asked.iter().filter(|(path, ..)| path == "app.py");
    assert!(
        mine.clone().all(|(_, name, _)| !name.starts_with("pkg.b")),
        "{asked:?}"
    );
    assert_ne!(rows(&first, &[], "app.py"), rows(&second, &[], "app.py"));
    let expected: BTreeSet<String> = ["app.py", "pkg/b.py"].map(str::to_owned).into();
    assert_eq!(candidates, expected);
}

/// A file added at a name that a known string asks exactly, of a part that no import can write, moves its asker, and the head written from the base is the head linked whole.
///
/// Scenario: from the top, `app.py` calls `import_module` with `pkg.migrations.0001_initial`, beside `pkg/__init__.py` and `pkg/migrations/__init__.py`, and the change adds `pkg/migrations/0001_initial.py`; and, apart, `app.py` calls it with `pkg.my-mod`, beside `pkg/__init__.py`, and the change adds `pkg/my-mod.py`. Each change touches nothing else; each head is written from its base as `head.rs` writes it.
///
/// Expected behavior:
/// - `app.py` may move on each change;
/// - each head written from its base is the head linked whole, byte for byte.
#[test]
fn a_file_added_at_a_name_that_a_known_string_asks_exactly_moves_its_asker() {
    let known = |name: &str| Values::Known(vec![name.to_owned()]);
    for name in ["pkg.migrations.0001_initial", "pkg.my-mod"] {
        let mut base: Side = [
            (
                "app.py".to_owned(),
                calling(vec![(Callee::ImportModule, known(name))]),
            ),
            ("pkg/__init__.py".to_owned(), calling(Vec::new())),
        ]
        .into_iter()
        .collect();
        if name.contains("migrations") {
            base.insert("pkg/migrations/__init__.py".to_owned(), calling(Vec::new()));
        }
        let mut head = base.clone();
        head.insert(
            format!("{}.py", name.replace('.', "/")),
            calling(Vec::new()),
        );
        let found = Found::Given(vec![".".to_owned()]);

        let written = heads((&base, &head), &BTreeSet::new(), (&found, LazyMode::Normal)).unwrap();

        assert!(
            written.taken.contains("app.py"),
            "{name}: {:?}",
            written.taken
        );
        assert!(
            written.overlaid == written.whole,
            "{name}: the bytes differ"
        );
    }
}
