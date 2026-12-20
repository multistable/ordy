// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of recordings' files: a file's stamp as the system says it, and its bytes read as `recording.v1`, or `recording.v0`, deprecated, into the impact's recording.

use std::fs::Metadata;
use std::io::ErrorKind;
use std::path::Path;

use formats::RecordingError;
use impact::{Actor, Ran, Recorded, Recording, Use};
use ports::{Deprecated, RecordingFile, Recordings, RecordingsError, Stamp};

/// The number of this reader, raised whenever what it gives of a file may change: what a run keeps a recording under, beside the file's stamp.
///
/// It is 2 since the reader gives the deprecated version that a file
/// states, which a run never keeps: a recording of version 0 that reader 1
/// kept is not taken, so that each run that reads one says so.
pub const READER: u32 = 2;

/// Reads recordings from files on the machine, in their published form.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RecordingFiles;

impl Recordings for RecordingFiles {
    fn stamp(&self, file: &Path) -> Option<Stamp> {
        std::fs::metadata(file)
            .ok()
            .filter(Metadata::is_file)
            .as_ref()
            .map(Stamp::of)
    }

    fn read(&self, file: &Path) -> Result<RecordingFile, RecordingsError> {
        let refused = |said: String| RecordingsError::Refused {
            file: file.to_path_buf(),
            said,
        };
        // A pipe or a device is never opened, so that a read never waits on a writer.
        match std::fs::metadata(file) {
            Ok(metadata) if !metadata.is_file() => return Err(refused("it is no file".to_owned())),
            Ok(_) => {}
            Err(error) => return Err(failed(file, &error)),
        }
        let bytes = std::fs::read(file).map_err(|error| failed(file, &error))?;
        formats::Recording::read(&bytes)
            .map(file_of)
            .map_err(|error| match error {
                RecordingError::UnknownVersion(found) => RecordingsError::UnknownVersion {
                    file: file.to_path_buf(),
                    found,
                },
                RecordingError::NotText
                | RecordingError::Empty
                | RecordingError::TooDeep { .. }
                | RecordingError::NotJson { .. }
                | RecordingError::NotAnObject { .. }
                | RecordingError::Field { .. }
                | RecordingError::Unheld { .. } => RecordingsError::NotRead {
                    file: file.to_path_buf(),
                    said: error.to_string(),
                },
            })
    }

    fn reader(&self) -> u32 {
        READER
    }
}

/// Returns why the file at `file` was not read, as the system said: absent where nothing stands there.
fn failed(file: &Path, error: &std::io::Error) -> RecordingsError {
    if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) {
        RecordingsError::Absent {
            file: file.to_path_buf(),
        }
    } else {
        RecordingsError::Refused {
            file: file.to_path_buf(),
            said: error.to_string(),
        }
    }
}

/// Returns what the published reader read: the impact's own recording, with the version that the file states where it is deprecated, and the release that removes it.
fn file_of(read: formats::Recording) -> RecordingFile {
    let deprecated = (read.version == formats::DEPRECATED_RECORDING_VERSION).then(|| Deprecated {
        version: read.version,
        removed_in: formats::DEPRECATED_RECORDING_REMOVED_IN.to_owned(),
    });
    RecordingFile {
        recording: recording(read),
        deprecated,
    }
}

/// Returns the impact's own recording of what the published reader read.
fn recording(read: formats::Recording) -> Recording {
    let actors = read
        .actors
        .into_iter()
        .map(|actor| match actor {
            formats::Actor::Test(path) => Actor::Test(path),
            formats::Actor::Folder(path) => Actor::Folder(path),
            formats::Actor::Run => Actor::Run,
            formats::Actor::File(path) => Actor::File(path),
        })
        .collect();
    let recorded = Recorded {
        name: read.name,
        revision: read.commit,
        ran: match read.ran {
            formats::Ran::Whole => Ran::Whole,
            formats::Ran::Part => Ran::Part,
        },
        actors,
    };
    let used = read.paths.into_iter().map(|used| {
        let by = Use::ALL.map(|each| {
            used.of(match each {
                Use::Opened => formats::Use::Opened,
                Use::Loaded => formats::Use::Loaded,
                Use::Listed => formats::Use::Listed,
                Use::Checked => formats::Use::Checked,
            })
            .to_vec()
        });
        (used.path, by)
    });
    Recording::new(recorded, used)
}
