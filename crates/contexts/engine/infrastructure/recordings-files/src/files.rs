// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of recordings' files: a file's stamp as the system says it, and its bytes read as `recording.v0` into the impact's recording.

use std::fs::Metadata;
use std::io::ErrorKind;
use std::path::Path;

use formats::RecordingError;
use impact::{Actor, Ran, Recorded, Recording, Use};
use ports::{Recordings, RecordingsError, Stamp};

/// The number of this reader, raised whenever what it gives of a file may change: what a run keeps a recording under, beside the file's stamp.
pub const READER: u32 = 1;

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

    fn read(&self, file: &Path) -> Result<Recording, RecordingsError> {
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
            .map(recording)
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

/// Returns why the file at `file` was not read, as the system said: absent where nothing stands there, as where the system says that the path is too long and the folder that would hold the file does not hold it, as [`unlisted`] judges; refused, in the system's words, otherwise, as where that folder holds the file, or cannot be listed.
fn failed(file: &Path, error: &std::io::Error) -> RecordingsError {
    let nowhere = matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory);
    if nowhere || (error.kind() == ErrorKind::InvalidFilename && unlisted(file)) {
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

/// Returns whether the folder that would hold the last name of `path`, the folder where the process stands where `path` is that name alone, can be listed and does not hold the name. Where the system says that the folder's own path is too long, the folder is judged so in turn, so that a folder at which nothing stands holds nothing, and one that stands is never taken for none. No length is counted: the folder's listing is the system's own answer, on a system that counts a name's bytes and on one that counts its characters alike. An entry of a listing that cannot be read leaves it unknown, and so does a path that ends in no name.
fn unlisted(path: &Path) -> bool {
    let Some(name) = path.file_name() else {
        return false;
    };
    let folder = match path.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        Some(_) | None => Path::new("."),
    };
    match std::fs::read_dir(folder) {
        Ok(listing) => {
            let mut held = listing.map(|entry| entry.map(|entry| entry.file_name()));
            !held.any(|entry| entry.map_or(true, |held| held == name))
        }
        Err(error) if error.kind() == ErrorKind::InvalidFilename => unlisted(folder),
        Err(_) => false,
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
