// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree's graph kept for the next run of its place, under the key of what linking read, and taken where the key is the same, or where linking reads every file whose bytes changed alike.
//!
//! `key.rs` holds the key: its context, every input of linking that is not
//! the tree, and what the tree holds, every entry and the content id of
//! each file whose bytes linking reads, which a settled stamp gives without
//! the bytes; `record.rs` what is kept, the key with the table of those
//! files, what the profile reads beside the graph and the snapshot, and its
//! bytes, written and read through the crate `encoded`; `taken.rs` the
//! graph taken where the key is the same, and the graph kept; `alike.rs` a
//! working tree's last graph taken again where the key differs only by the
//! content ids of files whose facts linking reads alike to those that the
//! cache still keeps for their last bytes. What is kept is a cache: a graph
//! is taken only where the key that this run computes is the key that it
//! was kept under, or where it differs only so, so that the answer is the
//! one that linking again would give.

mod alike;
mod key;
mod record;
mod taken;

#[cfg(test)]
mod tests;

pub(crate) use alike::{Alike, alike};
#[cfg(test)]
pub(crate) use key::Context;
#[cfg(test)]
pub(crate) use key::context;
pub(crate) use key::{LAZY, context_reading};
pub(crate) use record::Layer;
pub(crate) use taken::{Here, Missed, Taken, keep, taken};
