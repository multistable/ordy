// SPDX-License-Identifier: MIT OR Apache-2.0
//! The snapshot that `--snapshot` writes: a file made whole, and never one over another nor where it cannot be made.

use std::fs;
use std::io::Error;
use std::path::PathBuf;

use formats::Reason;

use super::write;

/// Returns a fresh folder `name` of this process's, under the system's folder for what is temporary.
///
/// # Errors
///
/// Where it cannot be made.
fn room(name: &str) -> Result<PathBuf, Error> {
    let room = std::env::temp_dir().join(format!("ordy-snapshot-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&room);
    fs::create_dir_all(&room)?;
    Ok(room)
}

/// The snapshot is written whole, in a file made where none stood.
///
/// Scenario: three bytes are written to `graph` in an empty folder.
///
/// Expected behavior:
/// - the write succeeds, and `graph` holds the three bytes.
#[test]
fn the_snapshot_is_written_whole_in_a_file_made_where_none_stood() {
    let room = room("made").unwrap();
    let file = room.join("graph");

    let written = write(&file.to_string_lossy(), &[1, 2, 3]);

    assert_eq!(written, Ok(()));
    assert_eq!(fs::read(&file).unwrap(), [1, 2, 3]);
    fs::remove_dir_all(&room).unwrap();
}

/// A file that stands is never written over: the write is refused `output_exists`, and the file is left as it was.
///
/// Scenario: `graph` holds `kept`, and three bytes are written to it.
///
/// Expected behavior:
/// - the write is refused `output_exists`, its file the path given;
/// - `graph` still holds `kept`.
#[test]
fn a_file_that_stands_is_never_written_over() {
    let room = room("stands").unwrap();
    let file = room.join("graph");
    fs::write(&file, "kept").unwrap();

    let refused = write(&file.to_string_lossy(), &[1, 2, 3]).unwrap_err();

    assert_eq!(refused.known(), Some(Reason::OutputExists));
    assert_eq!(fs::read_to_string(&file).unwrap(), "kept");
    fs::remove_dir_all(&room).unwrap();
}

/// A file that cannot be made is refused `unwritable_output`, with the folder it would stand in, and nothing is left.
///
/// Scenario: three bytes are written to `missing/graph`, in a folder that holds no `missing`.
///
/// Expected behavior:
/// - the write is refused `unwritable_output`, its folder `missing` under the room;
/// - the room still holds nothing.
#[test]
fn a_file_that_cannot_be_made_is_refused_and_nothing_is_left() {
    let room = room("unmade").unwrap();
    let file = room.join("missing").join("graph");

    let refused = write(&file.to_string_lossy(), &[1, 2, 3]).unwrap_err();

    assert_eq!(refused.known(), Some(Reason::UnwritableOutput));
    let folder = refused
        .details()
        .get("folder")
        .and_then(|folder| folder.as_str());
    assert_eq!(folder, Some(&*room.join("missing").to_string_lossy()));
    assert_eq!(fs::read_dir(&room).unwrap().count(), 0);
    fs::remove_dir_all(&room).unwrap();
}
