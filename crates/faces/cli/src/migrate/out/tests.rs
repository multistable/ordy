// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each step of writing a migration held to what it leaves where it fails: a file half made, the text written beside a file that cannot take its place, and what could not be put back.

use std::collections::BTreeSet;
use std::fs;
use std::io::{Error, Write as _};
use std::path::{Path, PathBuf};

use ::run::{How, Text};

use super::{Before, Done, GONE, Unwritten, filled, made, replaced, told, undone, write};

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

/// A file is made whole where nothing stood, and nothing that made it is left beside it.
///
/// Scenario: `graph` is made with three bytes in an empty folder.
///
/// Expected behavior:
/// - the file holds the three bytes, and the folder holds `graph` alone.
#[test]
fn a_file_is_made_whole_and_nothing_is_left_beside_it() {
    let folder = room("made").unwrap();

    let made = made(&folder.join("graph"), &[1, 2, 3]);

    assert!(made.is_ok(), "{made:?}");
    assert_eq!(fs::read(folder.join("graph")).unwrap(), [1, 2, 3]);
    assert_eq!(held(&folder).unwrap(), BTreeSet::from(["graph".to_owned()]));
    fs::remove_dir_all(&folder).unwrap();
}

/// What puts something at a path, for a test of what stands there.
type Stand = fn(&Path);

/// Nothing is made where anything stands: a file, a folder or a link that leads nowhere.
///
/// Scenario: in turn, `graph` is a file that holds `kept`, a folder, and, where the system makes links, a link to a path where nothing stands; three bytes are made at `graph`.
///
/// Expected behavior:
/// - each is refused as standing, `AlreadyExists`;
/// - the folder holds `graph` alone, and the file still holds `kept`.
#[test]
fn nothing_is_made_where_anything_stands() {
    let folder = room("stands").unwrap();
    let path = folder.join("graph");
    let mut standing: Vec<(&str, Stand)> = vec![
        ("a file", |path| fs::write(path, "kept").unwrap()),
        ("a folder", |path| fs::create_dir(path).unwrap()),
    ];
    #[cfg(unix)]
    standing.push(("a link", |path| {
        std::os::unix::fs::symlink(path.with_file_name("nowhere"), path).unwrap();
    }));
    for (what, stand) in standing {
        stand(&path);

        let refused = made(&path, &[1, 2, 3]);

        let kind = refused.map_err(|error| error.kind());
        assert_eq!(kind, Err(std::io::ErrorKind::AlreadyExists), "{what}");
        assert_eq!(
            held(&folder).unwrap(),
            BTreeSet::from(["graph".to_owned()]),
            "{what}"
        );
        if what == "a file" {
            assert_eq!(fs::read_to_string(&path).unwrap(), "kept");
        }
        let _ = fs::remove_file(&path).or_else(|_| fs::remove_dir(&path));
    }
    fs::remove_dir_all(&folder).unwrap();
}

/// A text that a stopped run left beside the path is kept, and no file is made.
///
/// Scenario: `.graph.partial` stands beside `graph`, as a run stopped while it wrote leaves it, and `graph` is made.
///
/// Expected behavior:
/// - the step is refused, and says that `.graph.partial` stands beside it;
/// - the folder holds `.graph.partial` alone, as it was.
#[test]
fn a_text_that_a_stopped_run_left_is_kept_and_nothing_is_made() {
    let folder = room("stopped").unwrap();
    fs::write(folder.join(".graph.partial"), "half").unwrap();

    let refused = made(&folder.join("graph"), &[1, 2, 3]);

    assert_eq!(
        refused.map_err(|error| error.to_string()),
        Err("`.graph.partial` stands beside it".to_owned())
    );
    assert_eq!(
        held(&folder).unwrap(),
        BTreeSet::from([".graph.partial".to_owned()])
    );
    assert_eq!(
        fs::read_to_string(folder.join(".graph.partial")).unwrap(),
        "half"
    );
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
/// Scenario: an `ordy.toml` whose text was made on `[impact]` holds a comment too once it is written; then it holds another text of the same length; then the whole text already, as another run at once leaves it; then it is gone; then it holds what was read, and `.ordy.toml.partial` stands beside it, as a run that was stopped leaves it; each with a local file to make after it.
///
/// Expected behavior:
/// - each is refused at `ordy.toml`: the first three since it changed while the command ran, the fourth in the system's words, and the last naming `.ordy.toml.partial`;
/// - each folder holds what it held, and no local file is made.
#[test]
fn nothing_is_written_over_what_was_not_read() {
    let local = Text {
        file: "local.toml".to_owned(),
        how: How::Created,
        text: "a = 1\n".to_owned(),
    };
    let texts = [followed(), local];
    let cases: [Standing<'_>; 5] = [
        (
            "edited",
            &[("ordy.toml", "# mine\n[impact]\n")],
            "it changed while the command ran",
        ),
        (
            "respelled",
            &[("ordy.toml", "# mine 1\n")],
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

        let Err(Unwritten::Refused { file, why, left }) = refused else {
            panic!("{name}: {refused:?}");
        };
        assert_eq!(file, "ordy.toml", "{name}");
        assert!(why.starts_with(with), "{name}: {why}");
        assert!(left.is_empty(), "{name}: {left:?}");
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

/// What a person saved over a file that was written is kept where the rest is undone, whether the file was followed or made, and told.
///
/// Scenario: an `ordy.toml` that held `[impact]` was written with a declaration after it, and three local files were made; then a person saves the first again, another text in the second, and another text of the same length in the third, before a later step fails.
///
/// Expected behavior:
/// - each of the three holds what the person saved, and is told, since it changed, the last written first;
/// - the fourth, which nobody edited, is taken away, and is not told.
#[test]
fn what_is_saved_over_a_file_that_was_written_is_not_undone() {
    let folder = room("saved").unwrap();
    let allowed = fs::metadata(&folder).unwrap().permissions();
    let written = "a = 1\n";
    let saved = [
        ("ordy.toml", "[impact]\n\n[[units]]\n# mine\n"),
        ("one.toml", "a = 1\n# mine\n"),
        ("two.toml", "b = 2\n"),
    ];
    for (name, text) in saved.iter().chain(&[("three.toml", written)]) {
        fs::write(folder.join(name), text).unwrap();
    }
    let made = |name: &str| Done {
        path: folder.join(name),
        file: name.to_owned(),
        written,
        before: None,
    };
    let followed = Done {
        written: "[impact]\n\n[[units]]\n",
        before: Some(Before {
            held: "[impact]\n",
            allowed,
        }),
        ..made("ordy.toml")
    };

    let told = undone(&[
        followed,
        made("one.toml"),
        made("two.toml"),
        made("three.toml"),
    ]);

    let changed = |name: &str| ("changed meanwhile, so kept".to_owned(), name.to_owned());
    assert_eq!(told, ["two.toml", "one.toml", "ordy.toml"].map(changed));
    let names = saved.map(|(name, _)| name.to_owned());
    assert_eq!(held(&folder).unwrap(), BTreeSet::from(names));
    for (name, text) in saved {
        assert_eq!(
            fs::read_to_string(folder.join(name)).unwrap(),
            text,
            "{name}"
        );
    }
    fs::remove_dir_all(&folder).unwrap();
}

/// What refused a step and why files stay are told before the files, and the path at which it was refused gives way to them.
///
/// Scenario: a step is refused at a short path, then at one of 73 characters, then at one of 300, where an `ordy.toml` and a local file of 200 characters stay, since they changed, then that local file alone; and at each where nothing stays.
///
/// Expected behavior:
/// - where what stays fits, one file or two, the line is the path, what refused the step, why the files stay, told once, and then their names;
/// - where the paths are too long for that, the first gives way, both causes are whole, and `ordy.toml` is named;
/// - the one file that stays, too long to be named whole, is cut, after the first words of why it stays;
/// - with nothing that stays, the line is the path and what refused the step, which is whole;
/// - no line holds more than 128 characters and the mark of a cut.
#[test]
fn each_cause_is_told_whole_however_long_the_paths() {
    let denied = "Permission denied (os error 13)";
    let kept = "changed meanwhile, so kept";
    let why = |length: usize, left: &[String]| {
        let left = left.iter().map(|file| (kept.to_owned(), file.clone()));
        let left: Vec<_> = left.collect();
        formats::echo(&told(&"f".repeat(length), denied, &left))
    };
    let top = "ordy.toml".to_owned();
    let long = [top.clone(), "g".repeat(200)];

    assert_eq!(
        why(50, std::slice::from_ref(&top)),
        format!("{}: {denied}; {kept}: `{top}`", "f".repeat(50))
    );
    assert_eq!(
        why(20, &[top.clone(), "a/ordy.toml".to_owned()]),
        format!(
            "{}: {denied}; {kept}: `{top}`, `a/ordy.toml`",
            "f".repeat(20)
        )
    );
    assert_eq!(why(73, &[]), format!("{}: {denied}", "f".repeat(73)));
    for told in [why(73, &long), why(300, &long)] {
        assert!(
            told.contains(&format!(": {denied}; {kept}: `{top}`")),
            "{told}"
        );
        assert!(told.chars().count() <= 129, "{told}");
    }
    let only = why(300, &long[1..]);
    assert!(
        only.contains(&format!("…: {denied}; changed meanwhile")),
        "{only}"
    );
    assert!(only.ends_with("ggg…`"), "{only}");
    let alone = why(300, &[]);
    assert!(alone.ends_with(&format!("…: {denied}")), "{alone}");
    assert!(alone.chars().count() <= 129, "{alone}");
}

/// What refused the step is whole and a file that stays is named, whatever reasons the undo tells.
///
/// Scenario: a step is refused at a path of 300 characters, by the system, by an edit or by a text that stands beside a `pyproject.toml`; three files are told, each that stays at a path of 50 characters and each that is gone at a short one, for every choice of three of the six reasons that the undo tells, one twice or thrice among them.
///
/// Expected behavior:
/// - each line gives what refused the step whole, then the first words of the reason why a file stays, and names that file, whole; or a file that is gone, where none stays;
/// - no line holds more than 128 characters and the mark of a cut.
#[test]
fn a_file_that_stays_is_named_whatever_reasons_are_told() {
    let folder = room("reasons").unwrap();
    let file = folder.join("pyproject.toml");
    fs::write(&file, "a").unwrap();
    let allowed = fs::metadata(&file).unwrap().permissions();
    let stopped = |held: &[u8]| replaced(&file, b"", (held, &allowed)).unwrap_err();
    let edited = stopped(b"b").to_string();
    fs::write(folder.join(".pyproject.toml.partial"), "").unwrap();
    let beside = stopped(b"a").to_string();
    fs::remove_dir_all(&folder).unwrap();
    let denied = Error::from_raw_os_error(13).to_string();
    let mut reasons = ["changed meanwhile, so kept", GONE]
        .map(str::to_owned)
        .to_vec();
    reasons.push(format!("not taken away, {denied}"));
    reasons.extend([&denied, &edited, &beside].map(|why| format!("not put back, {why}")));
    let name = |reason: &str| match reason {
        GONE => "h/ordy.toml".to_owned(),
        _ => format!("{}/ordy.toml", "g".repeat(40)),
    };

    for at in 0..3 * 6 * 6 * 6 {
        let why = [&denied, &edited, &beside][at % 3];
        let chosen = [at / 3 % 6, at / 18 % 6, at / 108].map(|at| &reasons[at]);
        let left = chosen.map(|reason| (reason.clone(), name(reason)));
        let told = formats::echo(&told(&"f".repeat(300), why, &left));
        let first = chosen.into_iter().find(|reason| *reason != GONE);
        let first = first.unwrap_or(chosen[0]);
        let lead = first.split(',').next().unwrap();
        assert!(told.contains(&format!("…: {why}; {lead}")), "{told}");
        assert!(told.contains(&format!(": `{}`", name(first))), "{told}");
        assert!(told.chars().count() <= 129, "{told}");
    }
}

/// What cannot be put back is told, and the rest is put back.
///
/// Scenario: of four files written, one made is gone, one made is now a folder, one made stands, and one that stood before is now the folder that holds that folder, in whose place the system puts nothing.
///
/// Expected behavior:
/// - the third is taken away;
/// - three are told, the last written first: the one that stood could not be put back, the second could not be taken away, and the first is gone.
#[test]
fn what_cannot_be_put_back_is_told() {
    let folder = room("undone").unwrap();
    fs::write(folder.join("made"), "").unwrap();
    fs::create_dir_all(folder.join("stood/in")).unwrap();
    let allowed = fs::metadata(&folder).unwrap().permissions();
    let done = |name: &str, before| Done {
        path: folder.join(name),
        file: name.to_owned(),
        written: "",
        before,
    };

    let told = undone(&[
        done("gone", None),
        done("stood/in", None),
        done("made", None),
        done(
            "stood",
            Some(Before {
                held: "a = 1\n",
                allowed,
            }),
        ),
    ]);

    let [(put, stood), (taken, within), (gone, first)] = told.as_slice() else {
        panic!("{told:?}");
    };
    assert_eq!([stood, within, first], ["stood", "stood/in", "gone"]);
    assert_eq!(gone, GONE);
    assert!(put.starts_with("not put back, "), "{put}");
    assert!(taken.starts_with("not taken away, "), "{taken}");
    assert_eq!(held(&folder).unwrap(), BTreeSet::from(["stood".to_owned()]));
    fs::remove_dir_all(&folder).unwrap();
}
