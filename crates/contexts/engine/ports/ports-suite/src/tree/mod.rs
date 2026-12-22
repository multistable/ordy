// SPDX-License-Identifier: MIT OR Apache-2.0
//! What every adapter of a tree must do.
//!
//! `prepared.rs` holds what a test says that its tree holds, and the two
//! trees that every adapter is given; `listing.rs` the checks of what a
//! tree lists and gives, to one thread and to several at once, `links.rs`
//! the check of its listing read through its links, with the tree that
//! every adapter is given for it and that tree's reading written out,
//! `refusals.rs` of what it refuses, `changes.rs` of what it tells of two
//! trees, `revisions.rs` of the trees that a history
//! gives and when its commits were made, and `folders.rs` of the working trees that stand at folders and that
//! hold them, of the histories that hold them, and of a name past a disk's limit, which is refused as unreadable;
//! `ignoring.rs` of which of the repository's own ignore rules a tree says
//! ignores a path, with the tree and the answers for it;
//! `asked.rs` holds what the checks ask a tree with; and `disk.rs` what
//! prepares a folder on disk, which starts no program.

mod asked;
mod changes;
mod disk;
mod folders;
mod ignoring;
mod links;
mod listing;
mod prepared;
mod refusals;
mod revisions;

#[cfg(test)]
mod tests;

pub use changes::{assert_follows_bytes, assert_tells};
pub use disk::{Folder, add, on_disk, write};
pub use folders::{
    assert_history_holds_from, assert_holds_from, assert_refuses_folders,
    assert_refuses_past_the_limit, assert_stands_at,
};
pub use ignoring::{AT_THE_TOP, IGNORED, IN_PKG, assert_ignores, ignored};
pub use links::{ThroughLinks, assert_reads_links_through};
pub use listing::{assert_gives_bytes_to_threads, assert_holds, assert_tokens_as_asked};
pub use prepared::{Placed, Prepared};
pub use refusals::assert_refuses;
pub use revisions::{
    assert_dates, assert_gives, assert_is_cut, assert_knows_no, assert_names_one_revision,
};
