// SPDX-License-Identifier: MIT OR Apache-2.0
//! The checks' own proof: a cache that lies in one way fails the check
//! that it lies against, by the check's own words, and one that does not
//! lie passes every check. The caches that lie are in `planted.rs`, and
//! `tests/folders.rs` holds the checks of the memory of a tree's folders,
//! and `tests/recording.rs` that of a recording.

use super::planted::{Lie, planted};
use super::{
    assert_keeps_a_graph_for_the_next_run, assert_keeps_again_by_stamp_what_it_trusts,
    assert_keeps_each_place_apart, assert_keeps_for_the_next_run, assert_keeps_from_threads,
    assert_reads_a_damaged_graph_as_nothing, assert_reads_damage_as_nothing,
    assert_refuses_nothing_when_a_graph_is_not_written, assert_refuses_nothing_when_not_written,
    assert_starts_a_tree_from_a_part_only_where_no_whole_is_kept,
    assert_trusts_a_stamp_only_once_settled,
};

mod folders;
mod recording;

/// A cache that says that it wrote and keeps nothing fails the check.
///
/// Scenario: a cache that says that it wrote, and keeps nothing, is held to keeping for the next run.
///
/// Expected behavior:
/// - the check panics, saying that the next run reads a file kept with its stamp by that stamp and by its content id.
#[test]
#[should_panic(
    expected = "the next run reads a file kept with its stamp by that stamp and by its content id"
)]
fn a_cache_that_forgets_its_writes_fails_the_check() {
    assert_keeps_for_the_next_run(&planted(Lie::ForgetsWrites));
}

/// A cache that writes what it read beside what the run kept fails the check.
///
/// Scenario: a cache that writes what it read beside what the run kept is held to keeping for the next run.
///
/// Expected behavior:
/// - the check panics, saying that the next run reads only what the last run kept.
#[test]
#[should_panic(expected = "the next run reads only what the last run kept")]
fn a_cache_that_keeps_what_the_run_did_not_use_fails_the_check() {
    assert_keeps_for_the_next_run(&planted(Lie::KeepsWhatWasNotUsed));
}

/// A cache that gives a path's facts whatever stamp is asked fails the check.
///
/// Scenario: a cache that gives the facts kept for a path whatever stamp is asked is held to keeping for the next run.
///
/// Expected behavior:
/// - the check panics, saying that a stamp that differs from the one kept gives nothing.
#[test]
#[should_panic(expected = "a stamp that differs from the one kept gives nothing")]
fn a_cache_that_trusts_any_stamp_fails_the_check() {
    assert_keeps_for_the_next_run(&planted(Lie::TrustsAnyStamp));
}

/// A cache that gives a stamp's facts for whichever path is asked fails the check.
///
/// Scenario: a cache that gives the facts kept with a stamp for whichever path is asked is held to keeping for the next run.
///
/// Expected behavior:
/// - the check panics, saying that a stamp kept for another path gives nothing.
#[test]
#[should_panic(expected = "a stamp kept for another path gives nothing")]
fn a_cache_that_ignores_the_path_fails_the_check() {
    assert_keeps_for_the_next_run(&planted(Lie::IgnoresThePath));
}

/// A cache that gives what its own run kept fails the check.
///
/// Scenario: a cache that gives back what its own run kept is held to keeping for the next run.
///
/// Expected behavior:
/// - the check panics, saying that what a run keeps is not read back by that run.
#[test]
#[should_panic(expected = "what a run keeps is not read back by that run")]
fn a_cache_that_reads_back_its_own_keeps_fails_the_check() {
    assert_keeps_for_the_next_run(&planted(Lie::ReadsBackItsOwnKeeps));
}

/// A cache that writes when the run kept what it read fails the check.
///
/// Scenario: a cache that says that it wrote when the run kept what it read is held to keeping for the next run.
///
/// Expected behavior:
/// - the check panics, saying that a run that keeps what it read, as it read it, writes nothing.
#[test]
#[should_panic(expected = "a run that keeps what it read, as it read it, writes nothing")]
fn a_cache_that_writes_what_it_read_fails_the_check() {
    assert_keeps_for_the_next_run(&planted(Lie::SaysWrittenWhenUnchanged));
}

/// A cache that starts a tree from another repository's fails the check.
///
/// Scenario: a cache that starts a tree that no run wrote from the newest tree of any repository is held to keeping each place apart.
///
/// Expected behavior:
/// - the check panics, saying that a tree of another repository reads nothing of what was kept.
#[test]
#[should_panic(expected = "a tree of another repository reads nothing of what was kept")]
fn a_cache_that_starts_a_tree_from_another_repository_fails_the_check() {
    assert_keeps_each_place_apart(&planted(Lie::SeedsFromAnyRepository));
}

/// A cache that keeps every extractor's facts as one fails the check.
///
/// Scenario: a cache that keeps every extractor's facts as one is held to keeping each place apart.
///
/// Expected behavior:
/// - the check panics, saying that the same place read for another extractor reads nothing.
#[test]
#[should_panic(expected = "the same place read for another extractor reads nothing")]
fn a_cache_that_keeps_every_extractor_as_one_fails_the_check() {
    assert_keeps_each_place_apart(&planted(Lie::IgnoresTheExtractor));
}

/// A cache that starts a tree with another tree's stamps fails the check.
///
/// Scenario: a cache that starts a tree that no run wrote with the stamps of another tree is held to keeping each place apart.
///
/// Expected behavior:
/// - the check panics, saying that a tree that no run wrote reads its repository's facts by content id, and no stamp.
#[test]
#[should_panic(
    expected = "a tree that no run wrote reads its repository's facts by content id, and no stamp"
)]
fn a_cache_that_starts_a_tree_with_another_tree_s_stamps_fails_the_check() {
    assert_keeps_each_place_apart(&planted(Lie::SeedsStamps));
}

/// A cache that starts a tree from the oldest tree of its repository fails the check.
///
/// Scenario: a cache that starts a tree that no run wrote from the oldest tree of its repository is held to keeping each place apart.
///
/// Expected behavior:
/// - the check panics, saying that a third tree reads what the newest tree of the repository kept.
#[test]
#[should_panic(expected = "a third tree reads what the newest tree of the repository kept")]
fn a_cache_that_starts_a_tree_from_the_oldest_of_its_repository_fails_the_check() {
    assert_keeps_each_place_apart(&planted(Lie::SeedsFromTheOldest));
}

/// A cache that keeps only what the thread that made it keeps fails the check.
///
/// Scenario: a cache that keeps only what the thread that made it keeps is held to keeping from several threads.
///
/// Expected behavior:
/// - the check panics, saying that the run that kept from several threads writes.
#[test]
#[should_panic(expected = "the run that kept from several threads writes")]
fn a_cache_that_keeps_only_on_its_own_thread_fails_the_check() {
    assert_keeps_from_threads(&planted(Lie::KeepsOnlyItsOwnThread));
}

/// A cache that reads what was damaged fails the check.
///
/// Scenario: a cache that reads its store once it is damaged is held to reading damage as nothing.
///
/// Expected behavior:
/// - the check panics, saying that once damaged, the next run reads neither file.
#[test]
#[should_panic(expected = "once damaged, the next run reads neither file")]
fn a_cache_that_reads_what_was_damaged_fails_the_check() {
    let caches = planted(Lie::ReadsDamage);
    assert_reads_damage_as_nothing(&caches, || caches.damage());
}

/// A cache that writes nothing over a damaged store fails the check.
///
/// Scenario: a cache that writes nothing once its store is damaged is held to reading damage as nothing.
///
/// Expected behavior:
/// - the check panics, saying that the run after it reads that file.
#[test]
#[should_panic(expected = "the run after it reads that file")]
fn a_cache_that_writes_nothing_once_damaged_fails_the_check() {
    let caches = planted(Lie::StaysDamaged);
    assert_reads_damage_as_nothing(&caches, || caches.damage());
}

/// A cache that says that it wrote when closed to writing fails the check.
///
/// Scenario: a cache that says that it wrote when its store is closed to writing is held to refusing nothing.
///
/// Expected behavior:
/// - the check panics, saying that once closed, a run is told that it was not written, and why.
#[test]
#[should_panic(expected = "once closed, a run is told that it was not written, and why")]
fn a_cache_that_says_it_wrote_when_closed_fails_the_check() {
    let caches = planted(Lie::SaysWrittenWhenClosed);
    assert_refuses_nothing_when_not_written(&caches, || caches.close());
}

/// A cache that drops what was kept when closed to writing fails the check.
///
/// Scenario: a cache that drops what earlier runs kept when its store is closed to writing is held to refusing nothing.
///
/// Expected behavior:
/// - the check panics, saying that the next run reads the file that the earlier run kept, and not the other.
#[test]
#[should_panic(
    expected = "the next run reads the file that the earlier run kept, and not the other"
)]
fn a_cache_that_drops_what_was_kept_when_closed_fails_the_check() {
    let caches = planted(Lie::DropsWhenClosed);
    assert_refuses_nothing_when_not_written(&caches, || caches.close());
}

/// A cache that trusts every equal stamp fails the check.
///
/// Scenario: a cache that trusts every stamp equal to the one kept, settled or not, is held to trusting a stamp only once settled.
///
/// Expected behavior:
/// - the check panics, saying that a later run trusts no stamp of a file whose bytes were changed within SETTLED of that start.
#[test]
#[should_panic(
    expected = "a later run trusts no stamp of a file whose bytes were changed within SETTLED of that start"
)]
fn a_cache_that_trusts_every_equal_stamp_fails_the_check() {
    let caches = planted(Lie::TrustsEveryEqualStamp);
    assert_trusts_a_stamp_only_once_settled(|begun| caches.begun_at(begun));
}

/// A cache that trusts a stamp changed within the tick of its run fails the check.
///
/// Scenario: a cache that trusts a stamp whose file was changed before the run that kept it began, with no margin, is held to trusting a stamp only once settled.
///
/// Expected behavior:
/// - the check panics, saying that a later run trusts no stamp of a file whose bytes were changed within SETTLED of that start.
#[test]
#[should_panic(
    expected = "a later run trusts no stamp of a file whose bytes were changed within SETTLED of that start"
)]
fn a_cache_that_trusts_within_the_tick_fails_the_check() {
    let caches = planted(Lie::TrustsWithinTheTick);
    assert_trusts_a_stamp_only_once_settled(|begun| caches.begun_at(begun));
}

/// A cache that trusts a stamp of the future fails the check.
///
/// Scenario: a cache that trusts a stamp whose file was changed after the run that asks began is held to trusting a stamp only once settled.
///
/// Expected behavior:
/// - the check panics, saying that a run that began before a file was changed trusts no stamp of the future.
#[test]
#[should_panic(
    expected = "a run that began before a file was changed trusts no stamp of the future"
)]
fn a_cache_that_trusts_the_future_fails_the_check() {
    let caches = planted(Lie::TrustsTheFuture);
    assert_trusts_a_stamp_only_once_settled(|begun| caches.begun_at(begun));
}

/// A cache that writes nothing over stamps that it did not trust fails the check.
///
/// Scenario: a cache that says that nothing changed when the run kept what it read, with stamps that it did not trust, is held to trusting a stamp only once settled.
///
/// Expected behavior:
/// - the check panics, saying that a run that keeps the stamps that it did not trust, as it read them, writes them.
#[test]
#[should_panic(
    expected = "a run that keeps the stamps that it did not trust, as it read them, writes them"
)]
fn a_cache_that_keeps_unsettled_stamps_unwritten_fails_the_check() {
    let caches = planted(Lie::UnchangedOverUnsettledStamps);
    assert_trusts_a_stamp_only_once_settled(|begun| caches.begun_at(begun));
}

/// A cache that keeps nothing again by a stamp fails the check.
///
/// Scenario: a cache that keeps nothing again by a stamp is held to keeping again by a stamp what it trusts.
///
/// Expected behavior:
/// - the check panics, saying that the run after it gives the facts kept again by a trusted stamp.
#[test]
#[should_panic(expected = "the run after it gives the facts kept again by a trusted stamp")]
fn a_cache_that_forgets_what_is_kept_again_by_a_stamp_fails_the_check() {
    let caches = planted(Lie::ForgetsStampedKeeps);
    assert_keeps_again_by_stamp_what_it_trusts(|begun| caches.begun_at(begun));
}

/// A cache that keeps a file's facts again by any stamp, trusted or not, fails the check.
///
/// Scenario: a cache that keeps a path's facts again by any stamp asked is held to keeping again by a stamp what it trusts.
///
/// Expected behavior:
/// - the check panics, saying that a file whose stamp the run did not trust is not kept again.
#[test]
#[should_panic(expected = "a file whose stamp the run did not trust is not kept again")]
fn a_cache_that_keeps_again_by_any_stamp_fails_the_check() {
    let caches = planted(Lie::KeepsAgainByAnyStamp);
    assert_keeps_again_by_stamp_what_it_trusts(|begun| caches.begun_at(begun));
}

/// A cache that starts a tree that no run wrote from a part while a tree written whole is kept fails the check.
///
/// Scenario: a cache that makes a tree written as a part the one that a tree no run wrote starts from, whatever was written whole, is held to starting a tree from a part only where no whole is kept.
///
/// Expected behavior:
/// - the check panics, saying that a tree that no run wrote starts from the last tree written whole, never from a part.
#[test]
#[should_panic(
    expected = "a tree that no run wrote starts from the last tree written whole, never from a part"
)]
fn a_cache_that_starts_a_tree_from_a_part_fails_the_check() {
    assert_starts_a_tree_from_a_part_only_where_no_whole_is_kept(&planted(
        Lie::StartsTreesFromAPart,
    ));
}

/// A cache that never starts a tree that no run wrote from a part, even where no tree was written whole, fails the check.
///
/// Scenario: a cache that makes no tree written as a part the one that a tree no run wrote starts from is held to starting a tree from a part only where no whole is kept.
///
/// Expected behavior:
/// - the check panics, saying that a tree that no run wrote starts from a part where no tree was written whole.
#[test]
#[should_panic(
    expected = "a tree that no run wrote starts from a part where no tree was written whole"
)]
fn a_cache_that_never_starts_a_tree_from_a_part_fails_the_check() {
    assert_starts_a_tree_from_a_part_only_where_no_whole_is_kept(&planted(
        Lie::NeverStartsTreesFromAPart,
    ));
}

/// A cache that starts a tree that no run wrote from every tree of its repository fails the check.
///
/// Scenario: a cache that starts a tree no run wrote from the facts of every tree of its repository, the last written whole among them, is held to starting a tree from a part only where no whole is kept.
///
/// Expected behavior:
/// - the check panics, saying that a tree that no run wrote reads nothing that a part kept after a tree written whole.
#[test]
#[should_panic(
    expected = "a tree that no run wrote reads nothing that a part kept after a tree written whole"
)]
fn a_cache_that_starts_a_tree_from_every_tree_fails_the_check() {
    assert_starts_a_tree_from_a_part_only_where_no_whole_is_kept(&planted(
        Lie::StartsTreesFromEveryTree,
    ));
}

/// A cache that does not lie passes every check.
///
/// Scenario: caches that lie in no way are held to keeping for the next run, keeping each place apart, keeping from several threads, trusting a stamp only once settled, keeping again by a stamp only what they trust, starting a tree from a part only where no whole is kept, reading damage as nothing and refusing nothing when closed to writing, each on caches of their own.
///
/// Expected behavior:
/// - each check passes, its every outcome holding: what one run keeps is what the next reads, and nothing else;
/// - each place, repository and extractor is kept apart, and a tree that no run wrote starts from its repository's newest;
/// - what several threads keep at once is all kept;
/// - a stamp is trusted only once settled, and never from the future;
/// - a file's facts are kept again by its stamp where it is trusted, and by no other;
/// - a tree that no run wrote starts from a part only where no tree was written whole;
/// - what was damaged is read as nothing, and written over;
/// - a store closed to writing refuses nothing, and the next run reads what the earlier run kept.
#[test]
fn a_cache_that_does_not_lie_passes_every_check() {
    assert_keeps_for_the_next_run(&planted(Lie::None));
    assert_keeps_each_place_apart(&planted(Lie::None));
    assert_keeps_from_threads(&planted(Lie::None));
    let settled = planted(Lie::None);
    assert_trusts_a_stamp_only_once_settled(|begun| settled.begun_at(begun));
    let stamped = planted(Lie::None);
    assert_keeps_again_by_stamp_what_it_trusts(|begun| stamped.begun_at(begun));
    assert_starts_a_tree_from_a_part_only_where_no_whole_is_kept(&planted(Lie::None));
    let damaged = planted(Lie::None);
    assert_reads_damage_as_nothing(&damaged, || damaged.damage());
    let closed = planted(Lie::None);
    assert_refuses_nothing_when_not_written(&closed, || closed.close());
}

/// A cache that says that it kept a graph and keeps none fails the check.
///
/// Scenario: a cache that says that it kept a graph, and keeps none, is held to keeping a graph for the next run.
///
/// Expected behavior:
/// - the check panics, saying that a graph kept is written, and the next run is given its bytes as kept.
#[test]
#[should_panic(expected = "a graph kept is written, and the next run is given its bytes as kept")]
fn a_cache_that_forgets_its_graphs_fails_the_check() {
    assert_keeps_a_graph_for_the_next_run(&planted(Lie::ForgetsGraphs));
}

/// A cache that gives a place's graph whatever key is asked fails the check.
///
/// Scenario: a cache that gives a place's graph whatever key is asked is held to keeping a graph for the next run.
///
/// Expected behavior:
/// - the check panics, saying that another context, another extractor, another tree and another repository are given none.
#[test]
#[should_panic(
    expected = "another context, another extractor, another tree and another repository are given none"
)]
fn a_cache_that_ignores_the_graph_s_key_fails_the_check() {
    assert_keeps_a_graph_for_the_next_run(&planted(Lie::IgnoresTheGraphKey));
}

/// A cache that keeps one graph for each repository, whichever tree is asked, fails the check.
///
/// Scenario: a cache that keeps one graph for each repository is held to keeping a graph for the next run.
///
/// Expected behavior:
/// - the check panics, saying that another context, another extractor, another tree and another repository are given none.
#[test]
#[should_panic(
    expected = "another context, another extractor, another tree and another repository are given none"
)]
fn a_cache_that_keeps_one_graph_for_each_repository_fails_the_check() {
    assert_keeps_a_graph_for_the_next_run(&planted(Lie::KeepsGraphsByRepository));
}

/// A cache that gives a graph kept under a part's key for the whole key of the same context fails the check.
///
/// Scenario: a cache that gives a graph kept under the key of one extent for the key of the other is held to keeping a graph for the next run.
///
/// Expected behavior:
/// - the check panics, saying that a graph kept under the key of a part takes the place of the whole one's, and is never given for the whole key of the same context.
#[test]
#[should_panic(
    expected = "a graph kept under the key of a part takes the place of the whole one's, and is never given for the whole key of the same context"
)]
fn a_cache_that_ignores_the_extent_of_the_graph_s_key_fails_the_check() {
    assert_keeps_a_graph_for_the_next_run(&planted(Lie::IgnoresTheExtent));
}

/// A cache that gives a graph that was damaged fails the check.
///
/// Scenario: a cache that reads what was damaged is held to reading a damaged graph as nothing.
///
/// Expected behavior:
/// - the check panics, saying that once damaged, the next run is given none.
#[test]
#[should_panic(expected = "once damaged, the next run is given none")]
fn a_cache_that_reads_a_damaged_graph_fails_the_check() {
    let caches = planted(Lie::ReadsDamage);
    assert_reads_a_damaged_graph_as_nothing(&caches, || caches.damage());
}

/// A cache that writes no graph once damaged fails the check.
///
/// Scenario: a cache that writes nothing once damaged is held to reading a damaged graph as nothing.
///
/// Expected behavior:
/// - the check panics, saying that a graph kept again is given to the run after it.
#[test]
#[should_panic(expected = "a graph kept again is given to the run after it")]
fn a_cache_that_stays_damaged_fails_the_graph_s_check() {
    let caches = planted(Lie::StaysDamaged);
    assert_reads_a_damaged_graph_as_nothing(&caches, || caches.damage());
}

/// A cache that says that it wrote a graph when it was closed to writing fails the check.
///
/// Scenario: a cache that says that it wrote when it was closed to writing is held to refusing nothing when a graph is not written.
///
/// Expected behavior:
/// - the check panics, saying that once closed, a run that keeps another graph is told that it was not written, and why.
#[test]
#[should_panic(
    expected = "once closed, a run that keeps another graph is told that it was not written, and why"
)]
fn a_cache_that_says_a_graph_was_written_when_closed_fails_the_check() {
    let caches = planted(Lie::SaysWrittenWhenClosed);
    assert_refuses_nothing_when_a_graph_is_not_written(&caches, || caches.close());
}

/// A cache that drops the graphs kept when it was closed to writing fails the check.
///
/// Scenario: a cache that drops what was kept when it was closed to writing is held to refusing nothing when a graph is not written.
///
/// Expected behavior:
/// - the check panics, saying that the next run is given the graph that the earlier run kept.
#[test]
#[should_panic(expected = "the next run is given the graph that the earlier run kept")]
fn a_cache_that_drops_its_graphs_when_closed_fails_the_check() {
    let caches = planted(Lie::DropsWhenClosed);
    assert_refuses_nothing_when_a_graph_is_not_written(&caches, || caches.close());
}

/// A cache that does not lie passes every check of a graph.
///
/// Scenario: caches that lie in no way are held to keeping a graph for the next run, reading a damaged graph as nothing and refusing nothing when a graph is not written, each on caches of their own.
///
/// Expected behavior:
/// - a graph kept is given back to the next run of its place, under its key alone, and a graph kept later takes its place;
/// - a damaged graph is read as nothing, and written over;
/// - a store closed to writing refuses nothing, and the next run is given the graph that the earlier run kept.
#[test]
fn a_cache_that_does_not_lie_passes_every_check_of_a_graph() {
    assert_keeps_a_graph_for_the_next_run(&planted(Lie::None));
    let damaged = planted(Lie::None);
    assert_reads_a_damaged_graph_as_nothing(&damaged, || damaged.damage());
    let closed = planted(Lie::None);
    assert_refuses_nothing_when_a_graph_is_not_written(&closed, || closed.close());
}
