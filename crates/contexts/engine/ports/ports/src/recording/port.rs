// SPDX-License-Identifier: MIT OR Apache-2.0
//! The trait of what reads a recording of a run: [`Recordings`].

use std::path::Path;

use impact::Recording;

use super::error::RecordingsError;
use crate::tree::Stamp;

/// What a reader gives of a file that reads: the recording that it holds, and, where it states a deprecated version of the format, that version and the release that removes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordingFile {
    /// The recording that the file holds.
    pub recording: Recording,
    /// The version that the file states, where it is deprecated: none where
    /// it is the format's own.
    pub deprecated: Option<Deprecated>,
}

/// A deprecated version of the format of a recording, which the reader reads until a later release removes it (6.4 of `docs/spec/impact.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Deprecated {
    /// The version that the file states.
    pub version: u32,
    /// The release that removes it.
    pub removed_in: String,
}

impl From<Recording> for RecordingFile {
    /// Returns the file of `recording`, which states the format's own version.
    fn from(recording: Recording) -> Self {
        Self {
            recording,
            deprecated: None,
        }
    }
}

/// Reads a recording of a run from the file that a caller names, and says what the system says of the file.
///
/// A run takes a file's stamp before it reads the file, and keeps what it
/// read under that stamp, as it keeps a file's facts: once its stamp is
/// settled, as [`Stamp::settled`] says, a file that changes after its stamp
/// was taken has another stamp the next time.
pub trait Recordings {
    /// Returns the stamp of the file at `file`: none where no file stands there, or where the system says nothing of it.
    fn stamp(&self, file: &Path) -> Option<Stamp>;

    /// Returns the recording that the file at `file` holds, read whole, the same each time that the file is the same, with the version that it states where that version is deprecated.
    ///
    /// # Errors
    ///
    /// [`RecordingsError::Absent`], when no file stands there;
    /// [`RecordingsError::Refused`], when the system refuses to read it;
    /// [`RecordingsError::UnknownVersion`], when its first line states a
    /// version that the reader does not read; [`RecordingsError::NotRead`],
    /// when it does not read as a recording of the version that it states.
    fn read(&self, file: &Path) -> Result<RecordingFile, RecordingsError>;

    /// Returns the number of the reader, which changes whenever what it reads of a file may: what a run keeps a recording under, beside the file's stamp.
    fn reader(&self) -> u32;
}
