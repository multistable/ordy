// SPDX-License-Identifier: MIT OR Apache-2.0
//! A check in the native reading: the default rules judged on the graph of a change's head and on the graph of each of its merge bases (`docs/spec/check.md`).
//!
//! [`answer`] holds the check's answer and its refusals in the engine's own
//! words; [`configured`] the configuration at the top; [`unread`] the files that the change
//! touches and the head does not read whole; and [`judging`] the rules
//! judged on both graphs and compared.

mod answer;
mod configured;
mod judging;
mod unread;

#[cfg(test)]
pub(crate) mod tests;

pub use answer::{
    Configured, Finding, IgnoredPath, Judged, Judgement, Paid, Split, Totals, Undecided, Unjudged,
    Verdict,
};
pub(crate) use configured::{configuration, configured};
pub(crate) use judging::{Moves, ruled};
pub(crate) use unread::{changed, refused as unread_refused};
