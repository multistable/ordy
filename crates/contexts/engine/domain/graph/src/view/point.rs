// SPDX-License-Identifier: MIT OR Apache-2.0
//! The three points that a view follows the edges up to.

use crate::edge::Loads;

/// A point that a view follows the edges up to, each including what the one
/// before it includes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Point {
    /// `at-import`: the edges that load at import.
    AtImport,
    /// `loaded`: the edges that load at import or later.
    Loaded,
    /// `mentioned`: every edge, those for types only among them.
    Mentioned,
}

impl Point {
    /// Returns the point that `word` names, as a selector, a question and a
    /// rule's key `when` write it; none where it is none of the three.
    #[must_use]
    pub fn named(word: &str) -> Option<Self> {
        match word {
            "at-import" => Some(Self::AtImport),
            "loaded" => Some(Self::Loaded),
            "mentioned" => Some(Self::Mentioned),
            _ => None,
        }
    }

    /// Returns whether the point includes an edge whose target `loads` so.
    #[must_use]
    pub const fn includes(self, loads: Loads) -> bool {
        match (self, loads) {
            (Self::AtImport | Self::Loaded | Self::Mentioned, Loads::AtImport)
            | (Self::Loaded | Self::Mentioned, Loads::Later)
            | (Self::Mentioned, Loads::ForTypes) => true,
            (Self::AtImport, Loads::Later | Loads::ForTypes) | (Self::Loaded, Loads::ForTypes) => {
                false
            }
        }
    }
}
