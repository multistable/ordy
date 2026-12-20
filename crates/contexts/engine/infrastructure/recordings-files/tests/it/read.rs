// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a file of a recording is read as, through the published reader, and each reason that it is not; and that a test's folder goes, with a chain past the system's limit in it.

use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use impact::{Actor, Ran, Recorded, Recording};
use ordy_recordings_files::{READER, RecordingFiles};
use ports::{Deprecated, RecordingFile, Recordings, RecordingsError};

use crate::fresh;

/// A recording of part of a run with one actor of each key, whose paths are each used in one way.
const RECORDING: &str = concat!(
    r#"{"format_version":1,"producer":"example-recorder 1.0.0","name":"r7","commit":"9a0b","whole":false,"actors":[{"test":"tests/test_a.py"},{"folder":"tests"},{"run":true},{"file":"shop/files.py"}]}"#,
    "\n",
    r#"{"path":"shop/prices.yaml","opened":[0,3],"checked":[1]}"#,
    "\n",
    r#"{"path":"shop/plugins/tax.py","loaded":[0]}"#,
    "\n",
    r#"{"path":"**","listed":[2]}"#,
    "\n",
);

/// Writes `bytes` to the file `name` of `folder`, and returns its path.
fn written(folder: &Path, name: &str, bytes: &[u8]) -> std::path::PathBuf {
    let file = folder.join(name);
    let done = fs::write(&file, bytes);
    assert!(done.is_ok(), "{} is written: {done:?}", file.display());
    file
}

/// A file of a recording is read into the impact's own recording, each actor, use and path as the file states it, and a file of version 0 into the same recording, said to be of a deprecated version.
///
/// Scenario: a file holds a recording of part of a run, `r7` at `9a0b`, whose actors are a test, a folder, the run and a file, and whose three paths are opened and checked, loaded, and listed; a second file holds the same recording at version 0.
///
/// Expected behavior:
/// - the first is read as the recording made of the same parts: the name, the commit as its revision, a part of the suite, the four actors, and each path with its places; and as of no deprecated version;
/// - the second is read as the same recording, of the deprecated version 0, which 0.2.0 removes;
/// - the reader's number is `READER`, 2.
#[test]
fn a_file_is_read_into_the_impact_s_recording_as_it_states() {
    let made = fresh("read");
    let file = written(made.path(), "r.jsonl", RECORDING.as_bytes());
    let older = RECORDING.replacen("\"format_version\":1", "\"format_version\":0", 1);
    let older = written(made.path(), "r0.jsonl", older.as_bytes());
    let recorded = Recorded {
        name: "r7".to_owned(),
        revision: "9a0b".to_owned(),
        ran: Ran::Part,
        actors: vec![
            Actor::Test("tests/test_a.py".to_owned()),
            Actor::Folder("tests".to_owned()),
            Actor::Run,
            Actor::File("shop/files.py".to_owned()),
        ],
    };
    let expected = Recording::new(
        recorded,
        [
            (
                "shop/prices.yaml".to_owned(),
                [vec![0, 3], vec![], vec![], vec![1]],
            ),
            (
                "shop/plugins/tax.py".to_owned(),
                [vec![], vec![0], vec![], vec![]],
            ),
            ("**".to_owned(), [vec![], vec![], vec![2], vec![]]),
        ],
    );

    let (read, read_older) = (RecordingFiles.read(&file), RecordingFiles.read(&older));

    assert_eq!(read, Ok(RecordingFile::from(expected.clone())));
    assert_eq!(
        read_older,
        Ok(RecordingFile {
            recording: expected,
            deprecated: Some(Deprecated {
                version: 0,
                removed_in: "0.2.0".to_owned()
            })
        })
    );
    assert_eq!((RecordingFiles.reader(), READER), (2, 2));
}

/// Each reason that a file is not read as a recording is said apart: no file, no regular file, another version, and bytes that do not read.
///
/// Scenario: the reader is asked for a path where nothing stands, for a path beneath a file, for a folder, for a file whose first line states version 2, and for files that are not JSON and not UTF-8.
///
/// Expected behavior:
/// - nothing there and beneath a file are each absent, with no stamp;
/// - the folder is refused, as no file, with no stamp;
/// - version 2 is of an unknown version, which states `2`;
/// - the file that is not JSON is not read, with the reader's words for line 1; the one that is not UTF-8 is not read, as such.
#[test]
fn each_reason_that_a_file_is_not_read_is_said_apart() {
    let made = fresh("refused");
    let folder = made.path().to_path_buf();
    let absent = folder.join("none.jsonl");
    let beneath = written(&folder, "plain", b"x").join("r.jsonl");
    let version = written(
        &folder,
        "v2.jsonl",
        RECORDING
            .replacen("\"format_version\":1", "\"format_version\":2", 1)
            .as_bytes(),
    );
    let not_json = written(&folder, "bad.jsonl", b"{\"format_version\":");
    let not_text = written(&folder, "bytes.jsonl", &[0xFF, b'\n']);
    let said = |file: &Path| match RecordingFiles.read(file) {
        Err(RecordingsError::NotRead { said, .. }) => said,
        other => format!("{other:?}"),
    };

    assert_eq!(
        [&absent, &beneath].map(|file| (RecordingFiles.stamp(file), RecordingFiles.read(file))),
        [&absent, &beneath].map(|file| (None, Err(RecordingsError::Absent { file: file.clone() })))
    );
    assert_eq!(
        (RecordingFiles.stamp(&folder), RecordingFiles.read(&folder)),
        (
            None,
            Err(RecordingsError::Refused {
                file: folder.clone(),
                said: "it is no file".to_owned()
            })
        )
    );
    assert_eq!(
        RecordingFiles.read(&version),
        Err(RecordingsError::UnknownVersion {
            file: version.clone(),
            found: "2".to_owned()
        })
    );
    assert!(said(&not_json).starts_with("Line 1 of the recording is not JSON: "));
    assert_eq!(
        said(&not_text),
        "The recording is not UTF-8. Give the reader a recording of version 1."
    );
}

/// A path that the system refuses as too long is refused in the system's words, whatever stands there, and never taken for absent; a name that the system takes, where nothing stands, is absent.
///
/// Scenario: in a folder made empty, the reader is asked for the file at a name of 300 letters, at a name of 200 characters U+0085, 400 bytes, at `r.jsonl` beneath a folder of 300 letters, and at a path of 2,100 folders of one letter and a file beneath the folder, each name of which is within the limit; the system is asked what stands at each.
///
/// Expected behavior:
/// - the system refuses the name of 300 letters, the file beneath one and the long path as too long, and the name of 400 bytes where it counts a name's bytes, and finds nothing there where it counts its UTF-16 units, as macOS does;
/// - each that the system refuses is refused, with no stamp, in its words; the name of 400 bytes, where the system finds nothing there, is absent.
#[test]
fn a_path_that_the_system_refuses_as_too_long_is_refused_in_its_words() {
    let made = fresh("past-the-limit");
    let folder = made.path().to_path_buf();
    let paths = [
        folder.join("n".repeat(300)),
        folder.join("\u{85}".repeat(200)),
        folder.join("n".repeat(300)).join("r.jsonl"),
        folder.join("a/".repeat(2_100)).join("r.jsonl"),
    ];

    let told = paths.each_ref().map(|file| fs::metadata(file).map(|_| ()));
    let read = paths
        .each_ref()
        .map(|file| (RecordingFiles.stamp(file), RecordingFiles.read(file)));

    let kinds = told
        .each_ref()
        .map(|said| said.as_ref().map_err(std::io::Error::kind).copied());
    let (too_long, nothing) = (
        std::io::ErrorKind::InvalidFilename,
        std::io::ErrorKind::NotFound,
    );
    let bytes = if cfg!(target_os = "macos") {
        nothing
    } else {
        too_long
    };
    assert_eq!(
        kinds,
        [Err(too_long), Err(bytes), Err(too_long), Err(too_long)]
    );
    let answered = paths.into_iter().zip(told).map(|(file, told)| match told {
        Err(error) if error.kind() == too_long => {
            let said = error.to_string();
            (None, Err(RecordingsError::Refused { file, said }))
        }
        Err(_) | Ok(()) => (None, Err(RecordingsError::Absent { file })),
    });
    assert_eq!(read.to_vec(), answered.collect::<Vec<_>>());
}

/// Makes a file `r.jsonl` at the end of a chain of folders under a wide name in `folder`, as many letters `é` as a name of the system holds, 200 on macOS and 127 elsewhere, each named with 250 letters, until its path through them passes what the system reads as one path, 1,024 bytes on macOS and 4,096 elsewhere; the file is made through a link `j` in each folder of the chain, which leads to the next. Returns the wide name's folder and the file's whole path.
fn past_the_limit(folder: &Path) -> std::io::Result<(PathBuf, PathBuf)> {
    let mac = cfg!(target_os = "macos");
    let (limit, letters) = (if mac { 1024 } else { 4096 }, "b".repeat(250));
    let wide = folder.join("é".repeat(if mac { 200 } else { 127 }));
    fs::create_dir(&wide)?;
    let (mut reached, mut whole) = (wide.clone(), wide.clone());
    let mut resolved = fs::canonicalize(&wide)?.as_os_str().len();
    while resolved <= limit {
        fs::create_dir(reached.join(&letters))?;
        std::os::unix::fs::symlink(&letters, reached.join("j"))?;
        reached.push("j");
        whole.push(&letters);
        resolved += letters.len() + 1;
    }
    fs::write(reached.join("r.jsonl"), RECORDING)?;
    Ok((wide, whole.join("r.jsonl")))
}

/// A recording that stands at a path that the system will not take as a whole, through a wide name, is refused in the system's words, and is never taken for absent.
///
/// Scenario: in a folder made empty, a recording is made at the end of a chain of folders under a wide name, whose path through them passes what the system reads as one path, and the reader is asked for it by that whole path; the system is asked what stands at the wide name and at the whole path.
///
/// Expected behavior:
/// - the wide name stands, a folder, and the system says that the whole path is too long;
/// - the recording is refused, with no stamp, in those words.
#[test]
fn a_recording_past_the_limit_through_a_wide_name_is_refused() {
    let made = fresh("wide-past-the-limit");
    let folder = made.path().to_path_buf();
    let (wide, file) = past_the_limit(&folder).expect("the recording is made");
    let told = fs::metadata(&file).map(|_| ());

    let read = (RecordingFiles.stamp(&file), RecordingFiles.read(&file));

    assert!(wide.is_dir(), "{}", wide.display());
    let too_long = told.expect_err("the system reads no path that long");
    assert_eq!(too_long.kind(), std::io::ErrorKind::InvalidFilename);
    let said = too_long.to_string();
    assert_eq!(read, (None, Err(RecordingsError::Refused { file, said })));
}

/// A folder that a test made is removed when it is dropped, with a chain of folders in it whose whole path passes the system's limit, so that no run leaves behind a path that a copy of it under a longer one cannot make.
///
/// Scenario: in a folder made empty, a recording is made at the end of a chain of folders under a wide name, whose path through them passes what the system reads as one path, and the folder is dropped.
///
/// Expected behavior:
/// - the wide name stands, a folder, before the drop;
/// - once the folder is dropped, the system says that nothing stands where it stood.
#[test]
fn a_folder_that_a_test_made_is_removed_with_a_chain_past_the_limit_in_it() {
    let made = fresh("dropped-past-the-limit");
    let folder = made.path().to_path_buf();
    let (wide, _) = past_the_limit(&folder).expect("the recording is made");
    let stood = wide.is_dir();

    drop(made);

    assert!(stood, "{}", wide.display());
    assert_eq!(folder.try_exists().map_err(|error| error.kind()), Ok(false));
}

/// A file that the system does not let the run read is refused with the system's words, apart from a path where nothing stands.
///
/// Scenario: a file that holds a recording is set to the mode `000`, so that its owner may not read it, and is read; its mode is given back at the end.
///
/// Expected behavior:
/// - it is refused, not absent, and what is said is what the system says of reading it.
#[cfg(unix)]
#[test]
fn a_file_that_the_system_does_not_let_the_run_read_is_refused_with_its_words() {
    let made = fresh("denied");
    let folder = made.path().to_path_buf();
    let file = written(&folder, "denied.jsonl", RECORDING.as_bytes());
    let closed = fs::set_permissions(&file, fs::Permissions::from_mode(0o000));
    assert!(closed.is_ok(), "{} is closed: {closed:?}", file.display());

    let read = RecordingFiles.read(&file);
    let system = fs::read(&file).map_err(|error| error.to_string());
    let _ = fs::set_permissions(&file, fs::Permissions::from_mode(0o600));

    let said = system.expect_err("the system refuses to read a file of mode 000");
    assert_eq!(read, Err(RecordingsError::Refused { file, said }));
}
