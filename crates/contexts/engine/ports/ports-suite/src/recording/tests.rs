// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check's own proof: a reader that lies in one way fails the check by
//! its own words, and one that does not lie passes it.

use std::cell::Cell;
use std::path::Path;

use impact::{Ran, Recorded, Recording};
use ports::{RecordingFile, Recordings, RecordingsError, Stamp};

use super::assert_reads_each_file_as_it_stands;

/// How a planted reader lies, or that it does not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lie {
    /// It does not lie.
    None,
    /// It gives a stamp for a path where no file stands.
    StampsTheAbsent,
    /// It reads another recording each time that it is asked.
    ReadsAnewEachTime,
    /// It gives the first stamp of the file after it was rewritten.
    KeepsTheFirstStamp,
    /// It refuses to read the file that stands there.
    RefusesTheFile,
}

/// A reader of one file, `r.jsonl`, which a test rewrites, that lies as `lie` says.
struct Planted {
    /// How it lies.
    lie: Lie,
    /// How many times the file was written.
    written: Cell<u32>,
    /// How many times it has read.
    reads: Cell<u32>,
}

impl Planted {
    /// Returns a reader that lies as `lie` says, of a file written once.
    const fn new(lie: Lie) -> Self {
        Self {
            lie,
            written: Cell::new(1),
            reads: Cell::new(0),
        }
    }

    /// Writes the file again.
    fn rewrite(&self) {
        self.written.set(self.written.get() + 1);
    }
}

impl Recordings for Planted {
    fn stamp(&self, file: &Path) -> Option<Stamp> {
        let written = if self.lie == Lie::KeepsTheFirstStamp {
            1
        } else {
            self.written.get()
        };
        (file == Path::new("r.jsonl") || self.lie == Lie::StampsTheAbsent).then_some(Stamp {
            size: 10,
            modified: i128::from(written),
            changed: i128::from(written),
            device: 1,
            record: 1,
            mode: 0o644,
        })
    }

    fn read(&self, file: &Path) -> Result<RecordingFile, RecordingsError> {
        if file != Path::new("r.jsonl") {
            return Err(RecordingsError::Absent {
                file: file.to_path_buf(),
            });
        }
        if self.lie == Lie::RefusesTheFile {
            return Err(RecordingsError::Refused {
                file: file.to_path_buf(),
                said: "permission denied".to_owned(),
            });
        }
        self.reads.set(self.reads.get() + 1);
        let named = if self.lie == Lie::ReadsAnewEachTime {
            self.reads.get()
        } else {
            self.written.get()
        };
        let recorded = Recorded {
            name: format!("r{named}"),
            revision: "9a0b".to_owned(),
            ran: Ran::Whole,
            actors: Vec::new(),
        };
        Ok(Recording::new(recorded, []).into())
    }

    fn reader(&self) -> u32 {
        0
    }
}

/// Holds `planted` to the check, on the absent path `none.jsonl` and the file `r.jsonl`.
fn checked(planted: &Planted) {
    assert_reads_each_file_as_it_stands(
        planted,
        Path::new("none.jsonl"),
        Path::new("r.jsonl"),
        || {
            planted.rewrite();
        },
    );
}

/// A reader that does not lie passes the check.
///
/// Scenario: a reader that gives a stamp and a recording of `r.jsonl` alone, each changed when the file is rewritten, is held to the check.
///
/// Expected behavior:
/// - the check passes: the absent path has no stamp and is refused as absent, the file is read the same twice, and once rewritten it has another stamp and recording.
#[test]
fn a_reader_that_does_not_lie_passes_the_check() {
    let planted = Planted::new(Lie::None);

    assert_reads_each_file_as_it_stands(
        &planted,
        Path::new("none.jsonl"),
        Path::new("r.jsonl"),
        || {
            planted.rewrite();
        },
    );
}

/// A reader that gives a stamp for a path where no file stands fails the check.
///
/// Scenario: a reader that stamps every path is held to the check.
///
/// Expected behavior:
/// - the check panics, saying that a path where no file stands has no stamp, and reading it is refused as absent.
#[test]
#[should_panic(
    expected = "a path where no file stands has no stamp, and reading it is refused as absent"
)]
fn a_reader_that_stamps_a_path_where_no_file_stands_fails_the_check() {
    checked(&Planted::new(Lie::StampsTheAbsent));
}

/// A reader that refuses to read the file that stands there fails the check.
///
/// Scenario: a reader that stamps `r.jsonl` and refuses to read it, as the system may, is held to the check.
///
/// Expected behavior:
/// - the check panics, saying that the file has a stamp, and is read as a recording.
#[test]
#[should_panic(expected = "the file has a stamp, and is read as a recording")]
fn a_reader_that_refuses_the_file_that_stands_there_fails_the_check() {
    checked(&Planted::new(Lie::RefusesTheFile));
}

/// A reader that reads another recording each time fails the check.
///
/// Scenario: a reader whose recording is named for how many times it has read is held to the check.
///
/// Expected behavior:
/// - the check panics, saying that the file asked twice gives the same stamp and the same recording.
#[test]
#[should_panic(expected = "the file asked twice gives the same stamp and the same recording")]
fn a_reader_that_reads_anew_each_time_fails_the_check() {
    checked(&Planted::new(Lie::ReadsAnewEachTime));
}

/// A reader that gives the first stamp of a file that was rewritten fails the check.
///
/// Scenario: a reader whose stamp stays the first one whatever was written is held to the check.
///
/// Expected behavior:
/// - the check panics, saying that once rewritten, the file has another stamp, and is read as another recording.
#[test]
#[should_panic(
    expected = "once rewritten, the file has another stamp, and is read as another recording"
)]
fn a_reader_that_keeps_the_first_stamp_of_a_rewritten_file_fails_the_check() {
    checked(&Planted::new(Lie::KeepsTheFirstStamp));
}
