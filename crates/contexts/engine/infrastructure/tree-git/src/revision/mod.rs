// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tree at a fixed revision, read from its objects with no
//! checkout.
//!
//! `named.rs` finds the revision that a name names, and says why none is
//! found: a history that is cut, or a name that names nothing;
//! `objects.rs` reads an object by its id, on any thread; `listed.rs`
//! lists the revision's tree from its tree objects; `fixed.rs` holds
//! the tree's type; `ignored.rs` says which rule of the revision's own
//! ignores a path; and `merged.rs` gives the commits that a check is
//! asked between: a name's commit and when it was made, the merge bases
//! of two, and the default branch of the remote that the history follows.

mod fixed;
mod ignored;
mod listed;
mod merged;
mod named;
mod objects;

pub use fixed::FixedTree;
pub(crate) use fixed::fixed;
pub(crate) use merged::{commit, default_base, made, merge_bases};
