// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of what reads a recording: what stands for one in tests.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use impact::Recording;

use super::error::RecordingsError;
use super::port::{RecordingFile, Recordings};
use crate::tree::Stamp;

/// Holds, in memory, the file of each recording that a test gave: its stamp, and the recording that it holds or why it is not read.
///
/// A path that the test gave nothing for holds no file. A file that the
/// test gives again stands in the place of the first, as a file written
/// again does. Its reader's number is 0, or the one that a test gives.
#[derive(Debug, Default)]
pub struct MemoryRecordings {
    /// Each file given, by its path.
    files: RefCell<BTreeMap<PathBuf, Given>>,
    /// The number that it states as its reader's.
    reader: u32,
    /// How many files it has read.
    read: RefCell<usize>,
}

/// One file that a test gave: its stamp, and what it reads as.
type Given = (Stamp, Result<Recording, RecordingsError>);

impl MemoryRecordings {
    /// Returns a form that holds no file.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the form stating `reader` as its reader's number.
    #[must_use]
    pub const fn with_reader(mut self, reader: u32) -> Self {
        self.reader = reader;
        self
    }

    /// Gives the file at `file`, of `stamp`, which reads as `read`, in the place of any given there.
    pub fn give(&self, file: &Path, stamp: Stamp, read: Result<Recording, RecordingsError>) {
        self.files
            .borrow_mut()
            .insert(file.to_path_buf(), (stamp, read));
    }

    /// Returns how many files the form has read.
    #[must_use]
    pub fn read_count(&self) -> usize {
        *self.read.borrow()
    }
}

impl Recordings for MemoryRecordings {
    fn stamp(&self, file: &Path) -> Option<Stamp> {
        self.files.borrow().get(file).map(|(stamp, _)| *stamp)
    }

    fn read(&self, file: &Path) -> Result<RecordingFile, RecordingsError> {
        *self.read.borrow_mut() += 1;
        self.files.borrow().get(file).map_or_else(
            || {
                Err(RecordingsError::Absent {
                    file: file.to_path_buf(),
                })
            },
            |(_, read)| read.clone().map(RecordingFile::from),
        )
    }

    fn reader(&self) -> u32 {
        self.reader
    }
}
