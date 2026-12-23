// SPDX-License-Identifier: MIT OR Apache-2.0
//! A check in the native reading, in the engine's own words.

pub use crate::check::{
    Configured, Finding, IgnoredPath, Judged, Judgement, Misdeclared, Paid, RuleChanges, Totals,
    Undecided, Unjudged, Verdict, Wrong,
};
pub use crate::resolve::{BaseAsked, Side, Unresolved};
/// What a declared rule states of itself, what of it may match nothing,
/// and how many breaches of one standing a rule has, in the rules' own
/// words.
pub use rules::{Mode, Place, Split, Unmatched};
