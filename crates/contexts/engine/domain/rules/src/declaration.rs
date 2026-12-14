// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule with what its declaration says beside it: its mode, why the rule holds, what to do with a breach, and where it is declared (section 12 of `docs/spec/rules.md`).

use crate::rule::Rule;

/// What a rule does with its new breaches (12.6, and 3.1 of
/// `docs/spec/record.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mode {
    /// `mode = "report"`: none refuses the change.
    Report,
    /// `mode = "hold"`: one that is certain refuses the change.
    Hold,
    /// `mode = "hold"` with `possible = "hold"`: each one refuses the
    /// change, a possible one too.
    HoldPossible,
}

/// Where a rule is declared: a file and the line at which its declaration
/// starts (12.1).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Place {
    /// The file, by its path from the codebase's top.
    pub file: String,
    /// The line, from 1.
    pub line: u32,
}

/// A rule as it is declared, by a file or, a default rule, by the program
/// itself (11.1 and 12.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    /// The rule.
    pub rule: Rule,
    /// What it does with its new breaches.
    pub mode: Mode,
    /// Why it holds, as its author says it, where the author does.
    pub why: Option<String>,
    /// What to do with a breach, as its author says it, where the author
    /// does.
    pub fix: Option<String>,
    /// Where it is declared; none for a default rule, which no file holds.
    pub place: Option<Place>,
}
