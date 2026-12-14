// SPDX-License-Identifier: MIT OR Apache-2.0
//! The trait of what reads a recording of a run: [`Recordings`].

use std::path::Path;

use impact::Recording;

use super::error::RecordingsError;
use crate::tree::Stamp;

/// Reads a recording of a run from the file that a caller names, and says what the system says of the file.
///
/// A run takes a file's stamp before it reads the file, and keeps what it
/// read under that stamp, as it keeps a file's facts: once its stamp is
/// settled, as [`Stamp::settled`] says, a file that changes after its stamp
/// was taken has another stamp the next time.
pub trait Recordings {
    /// Returns the stamp of the file at `file`: none where no file stands there, or where the system says nothing of it.
    fn stamp(&self, file: &Path) -> Option<Stamp>;

    /// Returns the recording that the file at `file` holds, read whole, the same each time that the file is the same.
    ///
    /// # Errors
    ///
    /// [`RecordingsError::Absent`], when no file stands there, as where a
    /// name of its path, or the whole path, is longer than the system
    /// names, on every system;
    /// [`RecordingsError::Refused`], when the system refuses to read it;
    /// [`RecordingsError::UnknownVersion`], when its first line states a
    /// version that the reader does not read; [`RecordingsError::NotRead`],
    /// when it does not read as a recording of the version that it states.
    fn read(&self, file: &Path) -> Result<Recording, RecordingsError>;

    /// Returns the number of the reader, which changes whenever what it reads of a file may: what a run keeps a recording under, beside the file's stamp.
    fn reader(&self) -> u32;
}
