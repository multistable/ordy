// SPDX-License-Identifier: MIT OR Apache-2.0
//! What every adapter of a cache must do: `kept.rs` holds the places,
//! files and facts that the checks keep, `checks.rs` the checks that every
//! cache passes, `settled.rs` the one that it trusts a stamp only once
//! settled and the one that it keeps again by a stamp only what it trusts, `disk.rs` those of a cache whose store can be damaged or
//! closed to writing, `graph.rs` those of a tree's graph, `folders.rs` those of the memory of
//! a tree's folders, `recording.rs` that of a recording, and `planted.rs`
//! the caches that lie, each in one of the ways that `lie.rs` names, which
//! the checks' own tests hold them to.

mod checks;
mod disk;
mod folders;
mod graph;
mod kept;
mod recording;
mod settled;

#[cfg(test)]
mod lie;
#[cfg(test)]
mod planted;
#[cfg(test)]
mod tests;

pub use checks::{
    assert_keeps_each_place_apart, assert_keeps_for_the_next_run, assert_keeps_from_threads,
    assert_starts_a_tree_from_a_part_only_where_no_whole_is_kept,
};
pub use disk::{assert_reads_damage_as_nothing, assert_refuses_nothing_when_not_written};
pub use folders::{
    assert_keeps_folders_for_the_next_run, assert_reads_damaged_folders_as_nothing,
    assert_refuses_nothing_when_folders_are_not_written,
};
pub use graph::{
    assert_keeps_a_graph_for_the_next_run, assert_reads_a_damaged_graph_as_nothing,
    assert_refuses_nothing_when_a_graph_is_not_written,
};
pub use kept::EXTRACTOR;
pub use recording::assert_keeps_a_recording_for_the_next_run;
pub use settled::{
    assert_keeps_again_by_stamp_what_it_trusts, assert_trusts_a_stamp_only_once_settled,
};
