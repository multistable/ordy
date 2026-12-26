// SPDX-License-Identifier: MIT OR Apache-2.0
//! A check in the native reading: the default rules, and the rules that the configuration declares, judged on the graph of a change's head and on the graph of each of its merge bases (`docs/spec/check.md`).
//!
//! [`answer`] holds the check's answer and its refusals in the engine's own
//! words; [`configured`] the configuration at the top, with what it
//! declares; [`unread`] the files that the change touches and the head
//! does not read whole; [`judging`] the rules judged on both graphs and
//! compared; [`nesting`] whether a rule's member units nest; and
//! [`message`] the line that says what a breach is; and [`unresolved`]
//! the unresolved calls that the rules leave unchecked.

mod answer;
mod aside;
mod configured;
mod finding;
mod judging;
mod local;
mod message;
mod nesting;
mod paired;
mod unread;
mod unresolved;

#[cfg(test)]
pub(crate) mod tests;

pub use answer::{
    Configured, Finding, IgnoredPath, Judged, Judgement, LocalFile, Misdeclared, Paid, RuleChanges,
    Totals, Undecided, Unjudged, Unset, Verdict, Wrong,
};
pub(crate) use configured::{Read, Standing, configuration, held, holding, rooted, standing};
pub use judging::Named;
pub(crate) use judging::{Moves, ruled_with};
pub(crate) use local::{locals, read as local};
#[cfg(test)]
pub(crate) use tests::ruled;
pub(crate) use unread::{changed, refused as unread_refused, unread_of};
