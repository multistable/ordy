// SPDX-License-Identifier: MIT OR Apache-2.0
//! The checks of a tree's graph that every cache passes: a graph kept is
//! given back to the next run of its place, under its key alone; and, for
//! a store that the outside can damage or close to writing, what cannot be
//! read is read as nothing kept, and a write that fails refuses nothing.
//! Each panics where the cache fails it, and its doc lists what it checks,
//! which a test that calls it lists as its outcomes.

use facts::{ContentId, Extractor};
use ports::{Caches, Extent, GraphKey, Stored};

use super::kept::{EXTRACTOR, OTHER_EXTRACTOR, place};

/// Returns the key of a graph linked from the facts of `extractor`, under
/// the context numbered `context`, of every file.
fn key(extractor: Extractor, context: u8) -> GraphKey {
    GraphKey {
        extractor,
        context: ContentId::of(&[context]),
        extent: Extent::Whole,
    }
}

/// Returns the bytes of the graph numbered `number`: a few bytes that no
/// other number gives.
fn graph(number: u8) -> Vec<u8> {
    vec![number, 0, number, 255, number]
}

/// Asserts that a graph that a run keeps in `caches` is given back to the
/// next run of its place, under its key alone. It checks that:
///
/// - a place that no run kept a graph for gives none;
/// - a graph kept is written, and the next run is given its bytes as kept;
/// - another context, another extractor, another tree of the repository
///   and another repository are each given none;
/// - a graph kept again under the same key takes the place of the first;
/// - a graph kept under another key takes the place of the first, whose
///   key is then given none;
/// - a graph kept under the key of a part takes the place of the whole
///   one's, and is never given for the whole key of the same context.
///
/// # Panics
///
/// Where the cache fails one of these.
pub fn assert_keeps_a_graph_for_the_next_run(caches: &impl Caches) {
    let (here, (one, two)) = (
        place("/graph", "/graph"),
        (key(EXTRACTOR, 1), key(EXTRACTOR, 2)),
    );
    assert_eq!(
        caches.graph(&here, &one),
        None,
        "a place that no run kept a graph for gives none"
    );
    let kept = caches.keep_graph(&here, &one, &graph(1));
    assert_eq!(
        (kept, caches.graph(&here, &one)),
        (Stored::Written, Some(graph(1))),
        "a graph kept is written, and the next run is given its bytes as kept"
    );
    let others = [
        caches.graph(&here, &two),
        caches.graph(&here, &key(OTHER_EXTRACTOR, 1)),
        caches.graph(&place("/graph", "/graph/worktree"), &one),
        caches.graph(&place("/elsewhere", "/graph"), &one),
    ];
    assert_eq!(
        others,
        [None, None, None, None],
        "another context, another extractor, another tree and another repository are given none"
    );
    caches.keep_graph(&here, &one, &graph(3));
    assert_eq!(
        caches.graph(&here, &one),
        Some(graph(3)),
        "a graph kept again under the same key takes the place of the first"
    );
    caches.keep_graph(&here, &two, &graph(4));
    assert_eq!(
        (caches.graph(&here, &two), caches.graph(&here, &one)),
        (Some(graph(4)), None),
        "a graph kept under another key takes the place of the first"
    );
    let part = GraphKey {
        extent: Extent::Part,
        ..two
    };
    caches.keep_graph(&here, &part, &graph(5));
    assert_eq!(
        (caches.graph(&here, &part), caches.graph(&here, &two)),
        (Some(graph(5)), None),
        "a graph kept under the key of a part takes the place of the whole one's, and is never given for the whole key of the same context"
    );
}

/// Asserts that a graph that `caches` kept, once `damage` has damaged it,
/// is read as nothing kept, and that a run writes over it. It checks that:
///
/// - a run keeps a graph and writes it;
/// - once damaged, the next run is given none;
/// - a graph kept again is given to the run after it.
///
/// `damage` is the adapter's own: a byte changed, the file cut short, or a
/// file of another kind in its place.
///
/// # Panics
///
/// Where the cache fails one of these.
pub fn assert_reads_a_damaged_graph_as_nothing(caches: &impl Caches, damage: impl FnOnce()) {
    let (here, one) = (place("/damaged-graph", "/damaged-graph"), key(EXTRACTOR, 1));
    assert_eq!(
        caches.keep_graph(&here, &one, &graph(1)),
        Stored::Written,
        "a run keeps a graph and writes it"
    );
    damage();
    assert_eq!(
        caches.graph(&here, &one),
        None,
        "once damaged, the next run is given none"
    );
    caches.keep_graph(&here, &one, &graph(2));
    assert_eq!(
        caches.graph(&here, &one),
        Some(graph(2)),
        "a graph kept again is given to the run after it"
    );
}

/// Asserts that a run whose cache `close` has closed to writing refuses
/// nothing when it keeps a graph, and that the next run is given the graph
/// that an earlier run kept. It checks that:
///
/// - a run keeps a graph and writes it;
/// - once closed, a run that keeps another graph is told that it was not
///   written, and why;
/// - the next run is given the graph that the earlier run kept.
///
/// # Panics
///
/// Where the cache fails one of these.
pub fn assert_refuses_nothing_when_a_graph_is_not_written(
    caches: &impl Caches,
    close: impl FnOnce(),
) {
    let (here, one) = (place("/closed-graph", "/closed-graph"), key(EXTRACTOR, 1));
    assert_eq!(
        caches.keep_graph(&here, &one, &graph(1)),
        Stored::Written,
        "a run keeps a graph and writes it"
    );
    close();
    assert!(
        matches!(caches.keep_graph(&here, &one, &graph(2)), Stored::NotWritten(why) if !why.is_empty()),
        "once closed, a run that keeps another graph is told that it was not written, and why"
    );
    assert_eq!(
        caches.graph(&here, &one),
        Some(graph(1)),
        "the next run is given the graph that the earlier run kept"
    );
}
