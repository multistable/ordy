// SPDX-License-Identifier: MIT OR Apache-2.0
//! How a walk along a history's first parents ended.

/// How a walk along a history's first parents ended
/// ([`super::Revisions::first_parents`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Walked {
    /// Where the history holds nothing further.
    Whole,
    /// Where the history cannot be read further here.
    Cut,
    /// Where the caller broke it.
    Stopped,
}
