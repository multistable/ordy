// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that `rules migrate`, `init`, `rules freeze` and `profile --snapshot` write: the whole result where `--out` asks for it, the snapshot, and each file of the migration, the draft or the freezing, made where nothing stands, or the configuration at the top written with what it held before what is declared; never a file over another, nor over an edit saved since the file was read, nor one left in part, even by a run that is stopped, and where one step fails, everything that nobody edited since put back, or said.

use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{Error, ErrorKind, Write as _};
use std::path::{Path, PathBuf};

use ::run::{How, Text};
use formats::{ECHO, Refusal, cut, echo};

/// The room that the reasons why files stay keep beside a long name: the words that each opens with, as `changed meanwhile`.
const LEAD: usize = 18;

/// What is told of a file that was written and that nothing stands at any more, as where a person took it away.
const GONE: &str = "gone meanwhile";

/// Why the files of a migration are not written: the file at which a step failed, as the caller knows it, and what stopped it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Unwritten {
    /// A file stands where one is made: at `--out`, or one that the tree's listing leaves out.
    Stands(String),
    /// A step was refused.
    Refused {
        /// The file at which it was.
        file: String,
        /// What refused it.
        why: String,
        /// Each file written before it that stays, after why it does, or that is [`GONE`].
        left: Vec<(String, String)>,
    },
}

impl Unwritten {
    /// Returns the refusal that says it, of a command that writes in `folder`, the folder asked of.
    pub(crate) fn refusal(&self, folder: &str) -> Refusal {
        match self {
            Self::Stands(file) => Refusal::output_exists(&echo(file)),
            Self::Refused { file, why, left } => {
                Refusal::unwritable_output(&echo(folder), &echo(&told(file, why, left)))
            }
        }
    }
}

/// Returns what is told of the step at `file` that `why` refused, where each of `left` stays: `why` whole, each reason once, and the files: those that stay before those that are gone, and of each the shortest first. The first is named before the reasons take their room, and `file` gives way to both.
fn told(file: &str, why: &str, left: &[(String, String)]) -> String {
    let size = |text: &str| text.chars().count();
    let mut left: Vec<&(String, String)> = left.iter().collect();
    left.sort_by_key(|(reason, file)| (reason == GONE, size(file)));
    let mut reasons: Vec<&str> = Vec::new();
    for (reason, _) in &left {
        if !reasons.contains(&reason.as_str()) {
            reasons.push(reason);
        }
    }
    let mut told = why.to_owned();
    if let Some((_, first)) = left.first() {
        let room = ECHO.saturating_sub(size(why) + size("…: ; …: `…`"));
        let name = cut(first, room.saturating_sub(LEAD));
        let reasons = cut(&reasons.join("; "), room.saturating_sub(size(&name)));
        told = format!("{why}; {reasons}: `{name}`");
    }
    let file = cut(file, ECHO.saturating_sub(size(&told) + size(": …")));
    let others = left.iter().skip(1);
    others.fold(format!("{file}: {told}"), |told, (_, name)| {
        format!("{told}, `{name}`")
    })
}

/// What was written at a path: a file made, or one that stood, with what it held.
struct Done<'a> {
    /// Where it was written.
    path: PathBuf,
    /// The file, as the caller knows it.
    file: String,
    /// What was written there.
    written: &'a str,
    /// What stood there, where something did.
    before: Option<Before<'a>>,
}

/// What stood at a path where a configuration was followed.
struct Before<'a> {
    /// What the file held.
    held: &'a str,
    /// The permissions that it had.
    allowed: Permissions,
}

/// Writes `whole`, the path that `--out` names with the result's text, where it is asked, and then each of `texts` at its path from the folder `top`. Where one step fails, the files made before it are taken away again, and the configuration that was followed is put back as it was, by the means that wrote it, save each that holds anything else by then than what was written.
///
/// # Errors
///
/// [`Unwritten`], with the file at which a step failed, and each file written before it that stays.
pub(crate) fn write(
    top: &Path,
    texts: &[Text],
    whole: Option<(&str, &str)>,
) -> Result<(), Unwritten> {
    let mut done: Vec<Done<'_>> = Vec::new();
    let whole = whole.map(|(out, text)| (PathBuf::from(out), out, None, text));
    let texts = texts.iter().map(|text| {
        let path = top.join(&text.file);
        let held = match &text.how {
            How::Created => None,
            How::Appended { held } => Some(held.as_str()),
        };
        (path, text.file.as_str(), held, text.text.as_str())
    });
    for (path, file, held, text) in whole.into_iter().chain(texts) {
        let placed = match held {
            None => made(&path, text.as_bytes()).map(|()| None),
            Some(held) => followed(&path, text, held).map(Some),
        };
        match placed {
            Ok(before) => done.push(Done {
                path,
                file: file.to_owned(),
                written: text,
                before,
            }),
            Err(error) => {
                let stands =
                    held.is_none() && error.kind() == ErrorKind::AlreadyExists && !path.is_dir();
                let left = undone(&done);
                return Err(if left.is_empty() && stands {
                    Unwritten::Stands(file.to_owned())
                } else {
                    let (file, why) = (file.to_owned(), error.to_string());
                    Unwritten::Refused { file, why, left }
                });
            }
        }
    }
    Ok(())
}

/// Makes the file at `path` with `bytes`, where nothing stands there, a file, a link or a folder: they are written whole beside it, by [`beside`], and the file there is then linked at `path`, which the system does only where nothing stands, and taken away. So no file is written over another, and a run stopped at any step leaves nothing at `path`.
///
/// # Errors
///
/// [`ErrorKind::AlreadyExists`] where anything stands at `path`; those of [`beside`]; and what the system said where the link cannot be made. Nothing that this run wrote is then left at `path` or beside it.
pub(crate) fn made(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    if fs::symlink_metadata(path).is_ok() {
        return Err(Error::new(
            ErrorKind::AlreadyExists,
            "something stands there",
        ));
    }
    let partial = beside(path, bytes)?;
    let linked = fs::hard_link(&partial, path);
    let _ = fs::remove_file(&partial);
    linked
}

/// Writes `bytes` whole, and to the disk, in a file beside `path`, `.<name>.partial`, made by [`filled`] where none stands, so that of two runs at once one alone writes; and returns its path.
///
/// # Errors
///
/// Those of [`filled`], save that a file beside `path` that stands, which is left as it is, is said by its name.
fn beside(path: &Path, bytes: &[u8]) -> Result<PathBuf, Error> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let partial = path.with_file_name(format!(".{name}.partial"));
    let written = filled(&partial, |file| {
        file.write_all(bytes).and_then(|()| file.sync_all())
    });
    written.map_err(|error| {
        if error.kind() == ErrorKind::AlreadyExists {
            Error::other(format!("`.{name}.partial` stands beside it"))
        } else {
            error
        }
    })?;
    Ok(partial)
}

/// Makes the file at `path`, where nothing stands there, and fills it with what `write` writes; takes it away where that fails, so that no file is left in part.
///
/// # Errors
///
/// What the system said of the step that failed, [`ErrorKind::AlreadyExists`] where something stands.
fn filled(path: &Path, write: impl FnOnce(&mut File) -> Result<(), Error>) -> Result<(), Error> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    write(&mut file).inspect_err(|_| {
        let _ = fs::remove_file(path);
    })
}

/// Writes `text` at `path`, over the configuration that it follows, which held `held` when it was read, and returns what stood there.
///
/// # Errors
///
/// What the system said of the step that failed.
fn followed<'a>(path: &Path, text: &'a str, held: &'a str) -> Result<Before<'a>, Error> {
    let allowed = fs::metadata(path)?.permissions();
    replaced(path, text.as_bytes(), (held.as_bytes(), &allowed))?;
    Ok(Before { held, allowed })
}

/// Puts `bytes` in the place of the file at `path`, which held `held`: they are written whole beside it, by [`beside`], with the permissions `allowed`, and then moved into its place, so that what the file allows is not asked of it. The file is read again at the last step, so that an edit saved since it was read is kept.
///
/// # Errors
///
/// What the system said of the step that failed; that a text stands beside the file, which is left as it is; or that the file holds anything else than `held`. Nothing that this run wrote is then left beside the file.
fn replaced(
    path: &Path,
    bytes: &[u8],
    (held, allowed): (&[u8], &Permissions),
) -> Result<(), Error> {
    let partial = beside(path, bytes)?;
    let moved = || {
        if unchanged(path, held)? {
            fs::rename(&partial, path)
        } else {
            Err(Error::other(
                "it changed while the command ran, so it is kept",
            ))
        }
    };
    fs::set_permissions(&partial, allowed.clone())
        .and_then(|()| moved())
        .inspect_err(|_| {
            let _ = fs::remove_file(&partial);
        })
}

/// Returns whether the file at `path` still holds `held`.
///
/// # Errors
///
/// What the system said where it cannot be read.
fn unchanged(path: &Path, held: &[u8]) -> Result<bool, Error> {
    Ok(fs::read(path)? == held)
}

/// Takes away each of `done` that was made, and puts back what each other held before, by [`replaced`], where each still holds what was written; returns each that stays, the last written first, with why, it holds anything else or the system refused the step, and each that is [`GONE`].
fn undone(done: &[Done<'_>]) -> Vec<(String, String)> {
    let undo = |done: &Done<'_>| {
        let written = done.written.as_bytes();
        let (step, undone) = match (unchanged(&done.path, written), &done.before) {
            (Ok(false), _) => {
                return Some(("changed meanwhile, so kept".to_owned(), done.file.clone()));
            }
            (Err(why), _) if why.kind() == ErrorKind::NotFound => {
                return Some((GONE.to_owned(), done.file.clone()));
            }
            (Ok(true), None) => ("taken away", fs::remove_file(&done.path)),
            (Ok(true), Some(before)) => (
                "put back",
                replaced(
                    &done.path,
                    before.held.as_bytes(),
                    (written, &before.allowed),
                ),
            ),
            (Err(why), None) => ("taken away", Err(why)),
            (Err(why), Some(_)) => ("put back", Err(why)),
        };
        let why = undone.err()?;
        Some((format!("not {step}, {why}"), done.file.clone()))
    };
    done.iter().rev().filter_map(undo).collect()
}

#[cfg(test)]
mod tests;
