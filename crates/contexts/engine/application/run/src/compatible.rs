// SPDX-License-Identifier: MIT OR Apache-2.0
//! The compatible reading asked of a folder, in the engine's own words: what a check answers, and what refuses it (`docs/spec/compat.md`, section 2).

use compat::Report;

use crate::question::Unanswered;

/// What the compatible reading answers of a folder: the file read, and the report of its contracts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checked {
    /// The file that the contracts were read from, by its path from the top.
    pub file: String,
    /// The report of its contracts.
    pub report: Report,
}

/// Why a check gives no report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unchecked {
    /// The folder is refused as `profile` refuses it.
    Unanswered(Unanswered),
    /// No file that the reading looks for holds import-linter's contracts.
    NoFile {
        /// The folder asked of.
        folder: String,
        /// The file that was named, or the files looked for, one space apart.
        file: String,
    },
    /// The file of contracts does not read as import-linter reads it.
    Unread {
        /// The file, by its path from the top.
        file: String,
        /// Why, in import-linter's words where it has them.
        why: String,
        /// The codebase's roots under which every root package is found, where one is missing and one folder more finds it; none otherwise.
        roots: Vec<String>,
    },
    /// A file whose imports a migration is written from was not read whole.
    UnreadFile {
        /// The first such file, by its path from the top.
        file: String,
        /// Why it was not, and how many such files there are.
        why: String,
    },
}

impl From<Unanswered> for Unchecked {
    fn from(unanswered: Unanswered) -> Self {
        Self::Unanswered(unanswered)
    }
}
