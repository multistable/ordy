// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule's two readings of a graph, strict and lenient, and the graph that each reads at each sign (5.1 of `docs/spec/rules.md`).

use graph::{Certainty, Followed, Signs};

/// One of a rule's two readings of a graph (5.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Reading {
    /// The possible graph at every positive place, the certain graph at
    /// every negative one.
    Strict,
    /// The certain graph at every positive place, the possible graph at
    /// every negative one.
    Lenient,
}

impl Reading {
    /// Returns the graph that the reading reads at a positive place.
    pub(crate) const fn positive(self) -> Certainty {
        match self {
            Self::Strict => Certainty::Possible,
            Self::Lenient => Certainty::Certain,
        }
    }

    /// Returns the other reading: the one at a place of the other sign.
    pub(crate) const fn flipped(self) -> Self {
        match self {
            Self::Strict => Self::Lenient,
            Self::Lenient => Self::Strict,
        }
    }

    /// Returns the signs of the reading, its walks following what
    /// `followed` follows where they are given nothing (1.9).
    pub(crate) const fn signs(self, followed: &Followed) -> Signs<'_> {
        Signs {
            positive: self.positive(),
            negative: self.flipped().positive(),
            followed,
        }
    }
}
