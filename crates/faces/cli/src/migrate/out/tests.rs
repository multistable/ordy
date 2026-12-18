// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each step of writing a migration held to what it leaves where it fails: a file half made, the text written beside a file that cannot take its place, and what could not be put back.

use std::collections::BTreeSet;
use std::fs;
use std::io::{Error, Write as _};
use std::path::{Path, PathBuf};

use ::run::{How, Text};

use super::{Before, Done, Unwritten, filled, replaced, undone, write};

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
/// Scenario: the text is to take the place of `ordy.toml`, where a folder that holds a file stands, so that the system refuses what follows once the text was written beside it.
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

    let refused = replaced(&path, b"a = 1\n", (b"", &allowed));

    assert!(refused.is_err());
    assert_eq!(
        held(&folder).unwrap(),
        BTreeSet::from(["ordy.toml".to_owned()])
    );
    fs::remove_dir_all(&folder).unwrap();
}

/// Returns the text of an `ordy.toml` that held `[impact]` when it was read, and that a declaration follows.
fn followed() -> Text {
    Text {
        file: "ordy.toml".to_owned(),
        how: How::Appended {
            held: "[impact]\n".to_owned(),
        },
        text: "[impact]\n\n[[units]]\n".to_owned(),
    }
}

/// A case of what stands in a folder: its name, each file there with what it holds, and what the refusal opens with.
type Standing<'a> = (&'a str, &'a [(&'a str, &'a str)], &'a str);

/// Nothing is written over a file that holds anything else than what was read of it, and a text left beside it by a stopped run is named.
///
/// Scenario: an `ordy.toml` whose text was made on `[impact]` holds a comment too once it is written; then it holds the whole text already, as another run at once leaves it; then it is gone; then it holds what was read, and `.ordy.toml.partial` stands beside it, as a run that was stopped leaves it; each with a local file to make after it.
///
/// Expected behavior:
/// - each is refused at `ordy.toml`: the first two since it changed while the command ran, the third in the system's words, and the last naming `.ordy.toml.partial`;
/// - each folder holds what it held, and no local file is made.
#[test]
fn nothing_is_written_over_what_was_not_read() {
    let local = Text {
        file: "local.toml".to_owned(),
        how: How::Created,
        text: "a = 1\n".to_owned(),
    };
    let texts = [followed(), local];
    let cases: [Standing<'_>; 4] = [
        (
            "edited",
            &[("ordy.toml", "# mine\n[impact]\n")],
            "it changed while the command ran",
        ),
        (
            "written",
            &[("ordy.toml", "[impact]\n\n[[units]]\n")],
            "it changed while the command ran",
        ),
        ("gone", &[], ""),
        (
            "stopped",
            &[("ordy.toml", "[impact]\n"), (".ordy.toml.partial", "[imp")],
            "`.ordy.toml.partial` stands beside it",
        ),
    ];

    for (name, stands, with) in cases {
        let folder = room(name).unwrap();
        for (file, text) in stands {
            fs::write(folder.join(file), text).unwrap();
        }

        let refused = write(&folder, &texts, None);

        let Err(Unwritten::Refused(file, why)) = refused else {
            panic!("{name}: {refused:?}");
        };
        assert_eq!(file, "ordy.toml", "{name}");
        assert!(why.starts_with(with), "{name}: {why}");
        let names: BTreeSet<String> = stands.iter().map(|(file, _)| (*file).to_owned()).collect();
        assert_eq!(held(&folder).unwrap(), names, "{name}");
        for (file, text) in stands {
            assert_eq!(
                fs::read_to_string(folder.join(file)).unwrap(),
                *text,
                "{name}"
            );
        }
        fs::remove_dir_all(&folder).unwrap();
    }
}

/// What was saved over a file that was followed is kept where the rest is undone, and told.
///
/// Scenario: an `ordy.toml` that held `[impact]` was written with a declaration after it, and then saved again by a person, before a later step fails.
///
/// Expected behavior:
/// - the file holds what the person saved, and is told as one that could not be put back, since it changed.
#[test]
fn what_is_saved_over_a_file_that_was_followed_is_not_undone() {
    let folder = room("saved").unwrap();
    let path = folder.join("ordy.toml");
    fs::write(&path, "[impact]\n\n[[units]]\n# mine\n").unwrap();
    let allowed = fs::metadata(&path).unwrap().permissions();

    let told = undone(&[Done {
        path: path.clone(),
        file: "ordy.toml".to_owned(),
        before: Some(Before {
            held: "[impact]\n",
            written: "[impact]\n\n[[units]]\n",
            allowed,
        }),
    }]);

    assert_eq!(told.len(), 1, "{told:?}");
    let first = told.first().map_or("", String::as_str);
    assert!(
        first.contains("it changed while the command ran"),
        "{first}"
    );
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "[impact]\n\n[[units]]\n# mine\n"
    );
    fs::remove_dir_all(&folder).unwrap();
}

/// What cannot be put back is told, and the rest is put back.
///
/// Scenario: of three files written, one made is gone, one made stands, and one that stood before is now a folder that holds a file, in whose place the system puts nothing.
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
        done(
            "stood",
            Some(Before {
                held: "a = 1\n",
                written: "a = 1\nb = 1\n",
                allowed,
            }),
        ),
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
