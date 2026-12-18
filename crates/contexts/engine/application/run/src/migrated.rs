// SPDX-License-Identifier: MIT OR Apache-2.0
//! A migration asked of a folder, in the engine's own words: the files that it writes, each with its whole text, and what refuses it (`docs/spec/migrate.md`).

use compat::Migration;

use crate::check::Unjudged;
use crate::compatible::Unchecked;

/// What a migration answers of a folder: the contract file read, what its contracts migrate to, and each file that it writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Migrated {
    /// The contract file read, by its path from the top.
    pub file: String,
    /// What its contracts migrate to.
    pub migration: Migration,
    /// Each file that it writes, in the order of the migration's files.
    pub texts: Vec<Text>,
}

/// A file that a migration or a draft writes: its path, how, and the whole text that it holds once written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    /// Its path from the top.
    pub file: String,
    /// Whether it is made, or follows what the file held.
    pub how: How,
    /// The whole text that it holds once written.
    pub text: String,
}

/// How a migration or a draft writes a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum How {
    /// No file stood there, and it is made.
    Created,
    /// The configuration at the top stood there and declared nothing, and
    /// what is declared follows what it held.
    Appended {
        /// What it held when it was read, with which the whole text opens:
        /// where it holds anything else once the text is written, the text is
        /// not put over it.
        held: String,
    },
}

impl How {
    /// Returns the word that the published language gives it.
    #[must_use]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Appended { .. } => "appended",
        }
    }
}

/// Why a migration, or a draft, writes nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unmigrated {
    /// As a check in the compatible reading is refused: the folder, no
    /// contract file, or one that does not read.
    Unchecked(Unchecked),
    /// A configuration already declares something, at `key`: the migration
    /// writes into an empty set of declarations alone.
    AlreadyDeclared {
        /// The file, by its path from the top.
        file: String,
        /// The line of the key.
        line: u32,
        /// The key, as the file names it.
        key: String,
    },
    /// A file stands where one would be made.
    OutputExists {
        /// The file, by its path from the top.
        file: String,
    },
    /// As a check in the native reading is refused by what stands, or by
    /// what would be written: two configurations, one that does not read, or
    /// a key that its table does not hold; or by a graph that is not built.
    Unread(Unjudged),
    /// A file is not written: the reader writes no TOML, a value is none
    /// that TOML writes, or git ignores the file or a link leads to where it would
    /// stand, since git ignores it or a link leads to its folder.
    Unwritten {
        /// The file, by its path from the top.
        file: String,
        /// Why.
        why: String,
    },
}

impl From<Unchecked> for Unmigrated {
    fn from(unchecked: Unchecked) -> Self {
        Self::Unchecked(unchecked)
    }
}

impl From<Unjudged> for Unmigrated {
    fn from(unjudged: Unjudged) -> Self {
        Self::Unread(unjudged)
    }
}
