// SPDX-License-Identifier: MIT OR Apache-2.0
//! The calls by a folder's handle, on folders that each test makes under
//! cargo's folder for a test's files: what opens beneath a folder, and what
//! is refused, made, renamed and removed in it.

#![cfg(unix)]

use std::io::{ErrorKind, Read as _};
use std::os::unix::fs::{MetadataExt as _, symlink};
use std::path::{Path, PathBuf};
use std::process::Command;

use ordy_handles::{Access, Folder, effective_user};

/// Returns a folder made afresh for the test `name`, which holds
/// `pkg/sub/b.py`.
fn fresh(name: &str) -> std::io::Result<PathBuf> {
    let place = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&place);
    std::fs::create_dir_all(place.join("pkg/sub"))?;
    std::fs::write(place.join("pkg/sub/b.py"), "b = 1\n")?;
    Ok(place)
}

/// A path beneath a folder opens only where no part of it is a link, and a pipe opens without waiting.
///
/// Scenario: a folder holds `pkg/sub/b.py`, `pkg/linked`, a link to `sub`, `pkg/b.py`, a link to `sub/b.py`, and `pkg/pipe`, a named pipe that no program writes to; each is asked beneath the folder, and `pkg/../pkg/sub/b.py` too.
///
/// Expected behavior:
/// - `pkg/sub/b.py` opens, and gives its bytes;
/// - `pkg/linked/b.py` and `pkg/b.py` are refused, each where one part is a link;
/// - `pkg/pipe` opens at once, and its handle says that it is no file;
/// - a path with a part `..` is refused as unsupported.
#[test]
fn a_path_beneath_a_folder_opens_only_where_no_part_is_a_link_and_a_pipe_opens_without_waiting() {
    let place = fresh("handles-beneath").expect("the folder is made");
    symlink("sub", place.join("pkg/linked")).expect("the link is made");
    symlink("sub/b.py", place.join("pkg/b.py")).expect("the link is made");
    let made = Command::new("mkfifo").arg(place.join("pkg/pipe")).status();
    assert!(
        made.is_ok_and(|status| status.success()),
        "the pipe is made"
    );
    let folder = Folder::at(&place).expect("the folder opens");

    let mut plain = folder
        .beneath(Path::new("pkg/sub/b.py"))
        .expect("the file opens");
    let through_folder = folder.beneath(Path::new("pkg/linked/b.py"));
    let through_file = folder.beneath(Path::new("pkg/b.py"));
    let pipe = folder
        .beneath(Path::new("pkg/pipe"))
        .expect("the pipe opens");
    let climbing = folder.beneath(Path::new("pkg/../pkg/sub/b.py"));

    let mut bytes = String::new();
    plain.read_to_string(&mut bytes).expect("the file is read");
    assert_eq!(bytes, "b = 1\n");
    assert!(through_folder.is_err());
    assert!(through_file.is_err());
    assert!(!pipe.metadata().expect("the pipe has a record").is_file());
    assert_eq!(
        climbing.map(|_| ()).map_err(|error| error.kind()),
        Err(ErrorKind::Unsupported)
    );
}

/// A folder's calls by its handle make, rename, open and remove what they name, and none goes through a link.
///
/// Scenario: in a fresh folder held by its handle, the folder `made` is made, a file `new` is made new and written, renamed to `kept`, opened to read, made new again under the same name, and removed; `pkg/linked`, a link to `sub`, is asked as a folder below `pkg`; and the user that the process runs as is asked.
///
/// Expected behavior:
/// - `made` stands as a folder, with the mode asked, as the mask lets it;
/// - `kept` holds what was written, and making it new again is refused as already there;
/// - once removed, `kept` stands no more;
/// - the link below `pkg` is refused, and `sub` below it opens;
/// - the user is the owner of the file that was made.
#[test]
fn a_folder_s_calls_make_rename_open_and_remove_what_they_name_through_no_link() {
    let place = fresh("handles-calls").expect("the folder is made");
    symlink("sub", place.join("pkg/linked")).expect("the link is made");
    let folder = Folder::at(&place).expect("the folder opens");

    let made = folder.folder_made("made", 0o700);
    let written = folder
        .made_new("new", 0o600)
        .and_then(|mut file| std::io::Write::write_all(&mut file, b"kept = 1\n"));
    let renamed = folder.renamed("new", "kept");
    let mut bytes = String::new();
    let read = folder
        .file("kept", Access::Read)
        .and_then(|mut file| file.read_to_string(&mut bytes));
    let again = folder.made_new("kept", 0o600).map(|_| ());
    let owner = std::fs::metadata(place.join("kept")).map(|metadata| metadata.uid());
    let removed = folder.removed("kept");
    let pkg = folder.below("pkg").expect("the folder opens");
    let linked = pkg.below("linked").map(|_| ());
    let sub = pkg.below("sub").map(|_| ());

    assert!(made.is_ok() && written.is_ok() && renamed.is_ok() && read.is_ok());
    let stood = std::fs::metadata(place.join("made"))
        .map(|metadata| (metadata.is_dir(), metadata.mode() & 0o077));
    assert_eq!(stood.ok(), Some((true, 0)));
    assert_eq!(bytes, "kept = 1\n");
    assert_eq!(
        again.map_err(|error| error.kind()),
        Err(ErrorKind::AlreadyExists)
    );
    assert_eq!(owner.ok(), Some(effective_user()));
    assert!(removed.is_ok() && !place.join("kept").exists());
    assert!(linked.is_err());
    assert!(sub.is_ok());
}
