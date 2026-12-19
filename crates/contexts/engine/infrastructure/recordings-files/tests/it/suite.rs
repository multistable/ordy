// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of recordings held to the suite of a reader of recordings, on a file that it rewrites.

use std::fs;

use ordy_recordings_files::RecordingFiles;
use ports_suite::recording::assert_reads_each_file_as_it_stands;

use crate::fresh;

/// The first line of a recording named `r1`, of a whole run with no actor.
const FIRST: &str =
    r#"{"format_version":1,"producer":"p 1","name":"r1","commit":"9a0b","whole":true,"actors":[]}"#;

/// The first line of a recording named `r22`, which the rewrite writes.
const SECOND: &str = r#"{"format_version":1,"producer":"p 1","name":"r22","commit":"9a0b","whole":true,"actors":[]}"#;

/// The reader reads each file as it stands, and a file rewritten as what it then holds.
///
/// Scenario: in a fresh folder, `r.jsonl` holds the recording `r1`, and `none.jsonl` stands nowhere; the reader is held to the suite, whose rewrite writes the recording `r22`, one byte longer, in the place of `r.jsonl`.
///
/// Expected behavior:
/// - a path where no file stands has no stamp, and reading it is refused as absent;
/// - the file has a stamp, and is read as a recording, the same asked twice;
/// - once rewritten, the file has another stamp, and is read as another recording.
#[test]
fn the_reader_reads_each_file_as_it_stands() {
    let folder = fresh("suite");
    let file = folder.path().join("r.jsonl");
    let absent = folder.path().join("none.jsonl");
    fs::write(&file, FIRST).unwrap_or_else(|error| panic!("the file is written: {error}"));

    assert_reads_each_file_as_it_stands(&RecordingFiles, &absent, &file, || {
        fs::write(&file, SECOND)
            .unwrap_or_else(|error| panic!("the file is written again: {error}"));
    });
}
