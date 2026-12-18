// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that `rules migrate`, `init` and `rules freeze` write: the whole result where `--out` asks for it, and each file of the migration, the draft or the freezing, made where nothing stands, or the configuration at the top written with what it held before what is declared; never a file over another, nor over an edit saved since the file was read, nor one left in part, and where one step fails, everything put back, or said.

use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{Error, ErrorKind, Write as _};
use std::path::{Path, PathBuf};

use ::run::{How, Text};
use formats::{Refusal, echo};

/// Why the files of a migration are not written: the file at which a step failed, as the caller knows it, and what stopped it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Unwritten {
    /// A file stands where one is made: at `--out`, or one that the tree's listing leaves out.
    Stands(String),
    /// The system refused a step, with what it said; or what was written before the step could not be put back, with each file that was not and why.
    Refused(String, String),
}

impl Unwritten {
    /// Returns the refusal that says it, of a command that writes in `folder`, the folder asked of.
    pub(crate) fn refusal(&self, folder: &str) -> Refusal {
        match self {
            Self::Stands(file) => Refusal::output_exists(&echo(file)),
            Self::Refused(file, why) => {
                Refusal::unwritable_output(&echo(folder), &echo(&format!("{file}: {why}")))
            }
        }
    }
}

/// What was written at a path: a file made, or one that stood, with what it held.
struct Done<'a> {
    /// Where it was written.
    path: PathBuf,
    /// The file, as the caller knows it.
    file: String,
    /// What stood there, where something did.
    before: Option<Before<'a>>,
}

/// What stood at a path where a configuration was followed, and what was put in its place.
struct Before<'a> {
    /// What the file held.
    held: &'a str,
    /// What was written over it.
    written: &'a str,
    /// The permissions that it had.
    allowed: Permissions,
}

/// Writes `whole`, the path that `--out` names with the result's text, where it is asked, and then each of `texts` at its path from the folder `top`. Where one step fails, the files made before it are taken away again, and the configuration that was followed is put back as it was, by the means that wrote it.
///
/// # Errors
///
/// [`Unwritten`], with the file at which a step failed, and each file that could not be put back.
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
                before,
            }),
            Err(error) => {
                let stands =
                    held.is_none() && error.kind() == ErrorKind::AlreadyExists && !path.is_dir();
                let left = undone(&done);
                return Err(match (left.as_slice(), stands) {
                    ([], true) => Unwritten::Stands(file.to_owned()),
                    (left, _) => Unwritten::Refused(
                        file.to_owned(),
                        std::iter::once(error.to_string())
                            .chain(left.iter().cloned())
                            .collect::<Vec<_>>()
                            .join("; "),
                    ),
                });
            }
        }
    }
    Ok(())
}

/// Makes the file at `path` with `bytes`, as [`filled`] makes it.
///
/// # Errors
///
/// Those of [`filled`].
fn made(path: &Path, bytes: &[u8]) -> Result<(), Error> {
    filled(path, |file| file.write_all(bytes))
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
    Ok(Before {
        held,
        written: text,
        allowed,
    })
}

/// Puts `bytes` in the place of the file at `path`, which held `held`: they are written whole beside it, with the permissions `allowed`, and then moved into its place, so that what the file allows is not asked of it. The text beside it is made where none stands, so that of two runs at once one alone writes, and the file is read again at the last step, so that an edit saved since it was read is kept.
///
/// # Errors
///
/// What the system said of the step that failed; that a text stands beside the file, which is left as it is; or that the file holds anything else than `held`. Nothing that this run wrote is then left beside the file.
fn replaced(
    path: &Path,
    bytes: &[u8],
    (held, allowed): (&[u8], &Permissions),
) -> Result<(), Error> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let partial = path.with_file_name(format!(".{name}.partial"));
    made(&partial, bytes).map_err(|error| {
        if error.kind() == ErrorKind::AlreadyExists {
            Error::other(format!("`.{name}.partial` stands beside it, left by a stopped run or made by one that still writes"))
        } else {
            error
        }
    })?;
    fs::set_permissions(&partial, allowed.clone())
        .and_then(|()| unchanged(path, held))
        .and_then(|()| fs::rename(&partial, path))
        .inspect_err(|_| {
            let _ = fs::remove_file(&partial);
        })
}

/// Holds that the file at `path` still holds `held`.
///
/// # Errors
///
/// That it changed, or what the system said where it cannot be read.
fn unchanged(path: &Path, held: &[u8]) -> Result<(), Error> {
    if fs::read(path)? == held {
        return Ok(());
    }
    Err(Error::other(
        "it changed while the command ran, so what it holds is kept",
    ))
}

/// Takes away each of `done` that was made, and puts back what each other held before, by [`replaced`]; returns what is told of each that the system let it neither take away nor put back.
fn undone(done: &[Done<'_>]) -> Vec<String> {
    let undo = |done: &Done<'_>| {
        match &done.before {
        None => fs::remove_file(&done.path)
            .err()
            .map(|why| format!("`{}`, made before it, could not be taken away: {why}", done.file)),
        Some(before) => replaced(&done.path, before.held.as_bytes(), (before.written.as_bytes(), &before.allowed)).err().map(|why| {
            format!(
                "`{}`, written before it, could not be put back, and holds what the migration declares: {why}",
                done.file
            )
        }),
    }
    };
    done.iter().rev().filter_map(undo).collect()
}

#[cfg(test)]
mod tests;
