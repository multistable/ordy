// SPDX-License-Identifier: MIT OR Apache-2.0
//! The head of a change written from its base, held to the head linked whole byte for byte: on codebases drawn from seeds and changes drawn over them, the base's graph overlaid with the files that the change touches and its candidates, relinked on the head and given whole, the files removed and each name that the head gives otherwise.

use std::collections::{BTreeMap, BTreeSet};

use facts::Facts;
use fastrand::Rng;
use ordy_graph::{
    Asks, Builder, Codebase, Found, Given, Gives, Graph, Head, Kind, NameLayer, Overlay,
    PathChange, Rows, basedirs, kind, link,
};

use super::changed::{Side, changed, kept, may_move};
use super::relink::relinked;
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
struct Heads {
    /// The bytes that the overlay wrote.
    overlaid: Vec<u8>,
    /// The bytes of the head linked whole.
    whole: Vec<u8>,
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
    let found = drawn.found_to_link();
    let first = linked(&base, &found, drawn.lazy)?;
    let paths: Vec<&str> = base.keys().map(String::as_str).collect();
    let bytes = kept(&first.asks(), &paths)?;
    let asks = Asks::read(&bytes, &paths)?;
    let first = first.freeze().ok()?;
    let second = linked(&head, &found, drawn.lazy)?.freeze().ok()?;
    let (base_graph, head_graph): (Graph<'_, Head>, Graph<'_, Head>) =
        (Graph::of(&first), Graph::of(&second));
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
    let gave = relinked(&second_side, &found, drawn.lazy, &linking).ok()?;
    let (overlay, moved) = overlay_of((&base_graph, &head_graph), &removed, &gave.rows)?;
    let overlaid = base_graph.overlaid(&overlay).ok()?;
    let missing = gave
        .rows
        .values()
        .filter(|rows| !rows.missing.is_empty())
        .count();
    Some(Heads {
        overlaid: overlaid.as_bytes().to_vec(),
        whole: second.as_bytes().to_vec(),
        counts: [
            after.difference(&before).count(),
            removed.len(),
            moved,
            missing,
        ],
    })
}

/// Returns the overlay that writes the second side of `graphs` from the
/// first: each path of `removed` removed, each file of `rows` given its
/// rows whole, and each name that the second side gives otherwise given
/// what it gives there; with how many names moved.
fn overlay_of(
    (first, second): (&Graph<'_, Head>, &Graph<'_, Head>),
    removed: &BTreeSet<&str>,
    rows: &BTreeMap<String, Rows>,
) -> Option<(Overlay, usize)> {
    let mut overlay = Overlay::default();
    for path in removed {
        overlay.remove(path).ok()?;
    }
    for (path, rows) in rows {
        overlay.edges(path, rows.edges.clone()).ok()?;
        overlay.externals(path, rows.externals.clone()).ok()?;
        overlay.module(path, rows.module.as_deref()).ok()?;
        overlay.missing(path, rows.missing.clone()).ok()?;
    }
    let (was, now) = (table(first), table(second));
    let mut moved = 0;
    for (name, gives) in &now {
        if was.get(name) != Some(gives) {
            overlay.gives(name, gives.clone()).ok()?;
            moved += 1;
        }
    }
    for name in was.keys().filter(|name| !now.contains_key(*name)) {
        overlay.gives(name, Gives::Nothing).ok()?;
        moved += 1;
    }
    Some((overlay, moved))
}

/// The head of a drawn change written from its base is, byte for byte, the head linked whole.
///
/// Scenario: 400 codebases are drawn from the seeds 0 to 399, the even seeds under given roots and the odd ones under several projects, and over each a change, as `changed.rs` draws them; both sides are linked whole, each file of the kind that its path gives. The change's candidates, the files whose missing imports' installing may move, and the files that it adds or edits are relinked on the second side; the first side's graph is overlaid with each file relinked given its edges, edges into external packages, module name and missing imports whole, each file removed, and each name that the second side gives otherwise given what it gives there.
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
