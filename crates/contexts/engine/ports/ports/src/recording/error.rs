// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why a recording is not read: each condition an alternative of [`RecordingsError`].

use std::fmt;
use std::path::PathBuf;

/// Why the file of a recording was not read as one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordingsError {
    /// No file stands at the path.
    Absent {
        /// The path, as it was given.
        file: PathBuf,
    },
    /// The system refused to read the file.
    Refused {
        /// The path, as it was given.
        file: PathBuf,
        /// What the system said.
        said: String,
    },
    /// The file's first line states a version that the reader does not read.
    UnknownVersion {
        /// The path, as it was given.
        file: PathBuf,
        /// What the line stated, as JSON, or `nothing`.
        found: String,
    },
    /// The file does not read as a recording of the version that it states.
    NotRead {
        /// The path, as it was given.
        file: PathBuf,
        /// What the reader said.
        said: String,
    },
}

impl fmt::Display for RecordingsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Absent { file } => write!(
                formatter,
                "No file stands at `{}`. Give the path of a recording's file.",
                file.display()
            ),
            Self::Refused { file, said } => write!(
                formatter,
                "The file `{}` could not be read: {said}. Give a recording's file that can be read.",
                file.display()
            ),
            Self::UnknownVersion { file, found } => write!(
                formatter,
                "The recording `{}` states `format_version` {found}, which this reader does not read. Give a recording of version 1.",
                file.display()
            ),
            Self::NotRead { file, said } => write!(
                formatter,
                "The file `{}` does not read as a recording: {said}",
                file.display()
            ),
        }
    }
}

impl std::error::Error for RecordingsError {}
