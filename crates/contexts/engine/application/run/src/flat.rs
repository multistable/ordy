// SPDX-License-Identifier: MIT OR Apache-2.0
//! A freezing asked of a folder, in the engine's own words: the flat file of import-linter's contracts that its declarations freeze to, with its whole text, and what refuses it (`docs/spec/migrate.md`).

use compat::Listed;

use crate::check::Unjudged;
use crate::migrated::Text;

/// What a freezing answers of a folder: the flat file, how many contracts it holds, what of the declarations it wrote otherwise than declared or not at all, and the file that it makes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frozen {
    /// The flat file, by its path from the top, as `--config` reads one.
    pub file: String,
    /// How many contracts it holds.
    pub contracts: usize,
    /// What of the declarations it wrote otherwise than declared, or not at all, each by its place.
    pub listed: Vec<Listed>,
    /// Each file that the freezing makes, with its whole text: the flat file.
    pub texts: Vec<Text>,
}

/// Why a freezing writes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unfrozen {
    /// As a check in the native reading is refused by what stands: the
    /// folder, two configurations, one that does not read, or a key that
    /// its table does not hold.
    Unread(Unjudged),
    /// No configuration of the folder declares a rule or a unit, at the top
    /// or in a local file.
    NoConfiguration {
        /// The folder asked of.
        folder: String,
    },
    /// A file whose imports the flat file is written from was not read
    /// whole.
    UnreadFile {
        /// The first such file, by its path from the top.
        file: String,
        /// Why it was not, and how many such files there are.
        why: String,
    },
    /// The declarations hold no rule that a contract says, so that the
    /// flat file would hold no contract.
    NothingToFreeze {
        /// The folder asked of.
        folder: String,
        /// What is left out of it, with why, in the order of the places.
        listed: Vec<Listed>,
    },
    /// A file of the tree stands where the flat file would be made.
    OutputExists {
        /// The file, by its path from the top.
        file: String,
    },
}

impl From<Unjudged> for Unfrozen {
    fn from(unjudged: Unjudged) -> Self {
        Self::Unread(unjudged)
    }
}
