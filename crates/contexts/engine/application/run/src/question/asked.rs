// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a question asks, in its own words, and why one is not answered.

use std::fmt;

use super::answer::Posed;
use super::unanswered::Unanswered;

/// Holds what a question asks: the set that it is asked of, the second set
/// of a `why`, and the point and the sets that narrow it, each as a text
/// that writes a selector, or a point, where it is given.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Question {
    /// The set asked of: the first set of `why`, and the one set of `reach`,
    /// of `dependents` and of `select`.
    pub asked: String,
    /// The second set of `why`.
    pub to: Option<String>,
    /// The point that the edges are followed up to.
    pub when: Option<String>,
    /// The set that each route avoids.
    pub avoiding: Option<String>,
    /// The set whose files and packages alone the answer keeps.
    pub only: Option<String>,
    /// The set whose files and packages the answer drops.
    pub exclude: Option<String>,
}

/// Names a part of a question that writes a selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    /// The set asked of.
    Asked,
    /// The second set of `why`.
    To,
    /// The set to avoid.
    Avoiding,
    /// The set kept.
    Only,
    /// The set dropped.
    Exclude,
}

/// Names why a question is not answered: its folder has no answer, or its
/// words ask nothing that can be answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unasked {
    /// The graph asked has no answer, as for any question of it.
    Unanswered(Unanswered),
    /// The point is none of the three.
    NoPoint {
        /// The point, as it was given.
        value: String,
    },
    /// A part writes no selector, or one that names the member in hand.
    NoSelector {
        /// The part.
        part: Part,
        /// The byte of the text at which it is refused, counted from 0.
        at: usize,
        /// Why, as the reading says it, the words of the text that it
        /// quotes cut and its own words whole.
        why: crate::Because,
    },
    /// A name of a set of the question, a path, a glob, a unit or an
    /// external package, names no file and no external package of the
    /// graph.
    NamesNothing {
        /// The part whose set writes the name.
        part: Part,
        /// The set's canonical form.
        selector: String,
        /// The canonical form of the set's first name that names nothing.
        name: String,
        /// Where the name is one path that is no glob, the set's canonical
        /// form with the name replaced, wherever the set writes it, by each
        /// of the graph's files nearest to it; where it is one external
        /// package, by each of the graph's packages nearest to it; each set
        /// none of whose names names nothing; at most three, the nearest
        /// first; none otherwise.
        nearest: Vec<String>,
        /// The question, as the program wrote it.
        posed: Box<Posed>,
    },
    /// The selector of a query holds a unit, at any depth, which a
    /// question does not know, since it reads no configuration.
    HoldsUnits {
        /// The selector's canonical form.
        selector: String,
    },
    /// The selector of a query holds missing names, which a query does not
    /// list, since no edge reaches one.
    HoldsMissing {
        /// The selector's canonical form.
        selector: String,
    },
}

impl fmt::Display for Unasked {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unanswered(unanswered) => unanswered.fmt(formatter),
            Self::NoPoint { value } => write!(
                formatter,
                "`{value}` is no point. Give `at-import`, `loaded` or `mentioned`."
            ),
            Self::NoSelector { part, at, why } => write!(
                formatter,
                "A part of the question, {part:?}, writes no selector, at byte {at}: {why}"
            ),
            Self::NamesNothing { name, .. } => write!(
                formatter,
                "`{name}` names nothing of the graph. Name a file or a package of it."
            ),
            Self::HoldsUnits { selector } => write!(
                formatter,
                "`{selector}` holds a unit, which a question does not know. Name the files by their paths."
            ),
            Self::HoldsMissing { selector } => write!(
                formatter,
                "`{selector}` holds missing names, which a query does not list. Leave `missing:` out."
            ),
        }
    }
}

impl std::error::Error for Unasked {}

impl From<Unanswered> for Unasked {
    fn from(unanswered: Unanswered) -> Self {
        Self::Unanswered(unanswered)
    }
}
