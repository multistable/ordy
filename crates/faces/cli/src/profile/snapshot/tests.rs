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

/// A folder that stands at the path is refused as a file is: `output_exists`, and left as it was.
///
/// Scenario: `graph` is a folder, and three bytes are written to it.
///
/// Expected behavior:
/// - the write is refused `output_exists`, and the room holds the folder `graph` alone, empty.
#[test]
fn a_folder_that_stands_is_refused_as_a_file_is() {
    let room = room("folder").unwrap();
    let file = room.join("graph");
    fs::create_dir(&file).unwrap();

    let refused = write(&file.to_string_lossy(), &[1, 2, 3]).unwrap_err();

    assert_eq!(refused.known(), Some(Reason::OutputExists));
    assert_eq!(fs::read_dir(&room).unwrap().count(), 1);
    assert_eq!(fs::read_dir(&file).unwrap().count(), 0);
    fs::remove_dir_all(&room).unwrap();
}

/// What a stopped run left beside the path is kept, and the write is refused `unwritable_output` with its name.
///
/// Scenario: `.graph.partial` stands beside `graph`, as a run stopped while it wrote leaves it, and three bytes are written to `graph`.
///
/// Expected behavior:
/// - the write is refused `unwritable_output`, its why naming `.graph.partial`;
/// - nothing stands at `graph`, and `.graph.partial` holds what it held.
#[test]
fn what_a_stopped_run_left_is_kept_and_named() {
    let room = room("stopped").unwrap();
    let file = room.join("graph");
    fs::write(room.join(".graph.partial"), "half").unwrap();

    let refused = write(&file.to_string_lossy(), &[1, 2, 3]).unwrap_err();

    assert_eq!(refused.known(), Some(Reason::UnwritableOutput));
    let why = refused.details().get("why").and_then(|why| why.as_str());
    assert!(
        why.is_some_and(|why| why.contains("`.graph.partial` stands beside it")),
        "{why:?}"
    );
    assert!(!file.exists());
    assert_eq!(
        fs::read_to_string(room.join(".graph.partial")).unwrap(),
        "half"
    );
    fs::remove_dir_all(&room).unwrap();
}

/// The reason comes before the path, so that a long path never cuts it.
///
/// Scenario: `.graph.partial` stands beside `graph`, in a folder whose name makes the path of `graph` 200 characters long, and three bytes are written to `graph`.
///
/// Expected behavior:
/// - the write is refused `unwritable_output`, its why opening with `` `.graph.partial` stands beside it ``.
#[test]
fn a_long_path_never_cuts_the_reason() {
    let room = room("long").unwrap();
    let length = room.to_string_lossy().chars().count() + "/".len() + "/graph".len();
    let folder = room.join("f".repeat(200 - length));
    fs::create_dir(&folder).unwrap();
    let file = folder.join("graph");
    fs::write(folder.join(".graph.partial"), "half").unwrap();
    assert_eq!(file.to_string_lossy().chars().count(), 200);

    let refused = write(&file.to_string_lossy(), &[1, 2, 3]).unwrap_err();

    assert_eq!(refused.known(), Some(Reason::UnwritableOutput));
    let why = refused.details().get("why").and_then(|why| why.as_str());
    assert!(
        why.is_some_and(|why| why.starts_with("`.graph.partial` stands beside it")),
        "{why:?}"
    );
    fs::remove_dir_all(&room).unwrap();
}
