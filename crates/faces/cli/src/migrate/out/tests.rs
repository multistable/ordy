// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each step of writing a migration held to what it leaves where it fails: a file half made, the text written beside a file that cannot take its place, and what could not be put back.

use std::collections::BTreeSet;
use std::fs;
use std::io::{Error, Write as _};
use std::path::{Path, PathBuf};

use super::{Done, filled, replaced, undone};

/// Returns a fresh folder `name` of this process's, under the system's folder for what is temporary.
///
/// # Errors
///
/// Where it cannot be made.
fn room(name: &str) -> Result<PathBuf, Error> {
    let room = std::env::temp_dir().join(format!("ordy-out-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&room);
    fs::create_dir_all(&room)?;
    Ok(room)
}

/// Returns the names of what stands in `folder`.
///
/// # Errors
///
/// Where it cannot be listed.
fn held(folder: &Path) -> Result<BTreeSet<String>, Error> {
    let entries = fs::read_dir(folder)?;
    entries
        .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
        .collect()
}

/// A file that cannot be written whole is taken away, so that none is left in part.
///
/// Scenario: a file is made in an empty folder, half its text is written, and then the system refuses the rest.
///
/// Expected behavior:
/// - the refusal is the system's, and the folder is empty.
#[test]
fn a_file_half_written_is_taken_away() {
    let folder = room("half").unwrap();

    let refused = filled(&folder.join("ordy.toml"), |file| {
        file.write_all(b"[[for")?;
        Err(Error::other("no space left"))
    });

    assert_eq!(
        refused.map_err(|error| error.to_string()),
        Err("no space left".to_owned())
    );
    assert_eq!(held(&folder).unwrap(), BTreeSet::new());
    fs::remove_dir_all(&folder).unwrap();
}

/// A text that cannot be moved into a file's place is not left beside it.
///
/// Scenario: the text is to take the place of `ordy.toml`, where a folder that holds a file stands, so that the system refuses the move after the text was written beside it.
///
/// Expected behavior:
/// - the step is refused, and the folder holds `ordy.toml` alone.
#[test]
fn a_text_that_cannot_take_its_place_is_not_left_beside_it() {
    let folder = room("beside").unwrap();
    let path = folder.join("ordy.toml");
    fs::create_dir_all(&path).unwrap();
    fs::write(path.join("mine"), "").unwrap();
    let allowed = fs::metadata(&folder).unwrap().permissions();

    let refused = replaced(&path, b"a = 1\n", &allowed);

    assert!(refused.is_err());
    assert_eq!(
        held(&folder).unwrap(),
        BTreeSet::from(["ordy.toml".to_owned()])
    );
    fs::remove_dir_all(&folder).unwrap();
}

/// What cannot be put back is told, and the rest is put back.
///
/// Scenario: of three files written, one made is gone, one made stands, and one that stood before is now a folder that holds a file, over which the system moves nothing.
///
/// Expected behavior:
/// - the second is taken away;
/// - two are told, the last written first: the one that stood could not be put back, and the one that is gone could not be taken away.
#[test]
fn what_cannot_be_put_back_is_told() {
    let folder = room("undone").unwrap();
    fs::write(folder.join("made"), "").unwrap();
    fs::create_dir_all(folder.join("stood/in")).unwrap();
    let allowed = fs::metadata(&folder).unwrap().permissions();
    let done = |name: &str, before| Done {
        path: folder.join(name),
        file: name.to_owned(),
        before,
    };

    let told = undone(&[
        done("gone", None),
        done("made", None),
        done("stood", Some((b"a = 1\n".to_vec(), allowed))),
    ]);

    let opens = |at: usize, with: &str| told.get(at).is_some_and(|told| told.starts_with(with));
    assert_eq!(told.len(), 2, "{told:?}");
    assert!(
        opens(0, "`stood`, written before it, could not be put back"),
        "{told:?}"
    );
    assert!(
        opens(1, "`gone`, made before it, could not be taken away"),
        "{told:?}"
    );
    assert_eq!(held(&folder).unwrap(), BTreeSet::from(["stood".to_owned()]));
    fs::remove_dir_all(&folder).unwrap();
}
