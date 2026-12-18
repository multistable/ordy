// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that `rules migrate` and `init` write: the whole result where `--out` asks for it, and each file of the migration or the draft, made where nothing stands, or the configuration at the top written with what it held before what is declared; never a file over another, nor one left in part, and where one step fails, everything put back, or said.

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

/// What was written at a path: a file made, or one that stood, with the bytes and the permissions that it had.
struct Done {
    /// Where it was written.
    path: PathBuf,
    /// The file, as the caller knows it.
    file: String,
    /// What stood there, where something did.
    before: Option<(Vec<u8>, Permissions)>,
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
    let mut done: Vec<Done> = Vec::new();
    let whole = whole.map(|(out, text)| (PathBuf::from(out), out, How::Created, text));
    let texts = texts.iter().map(|text| {
        let path = top.join(&text.file);
        (path, text.file.as_str(), text.how, text.text.as_str())
    });
    for (path, file, how, text) in whole.into_iter().chain(texts) {
        let placed = match how {
            How::Created => made(&path, text.as_bytes()).map(|()| None),
            How::Appended => followed(&path, text.as_bytes()).map(Some),
        };
        match placed {
            Ok(before) => done.push(Done {
                path,
                file: file.to_owned(),
                before,
            }),
            Err(error) => {
                let stands = how == How::Created
                    && error.kind() == ErrorKind::AlreadyExists
                    && !path.is_dir();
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

/// Writes `bytes` at `path`, over the configuration that they follow, and returns the bytes that stood there, with the permissions.
///
/// # Errors
///
/// What the system said of the step that failed.
fn followed(path: &Path, bytes: &[u8]) -> Result<(Vec<u8>, Permissions), Error> {
    let before = fs::read(path)?;
    let allowed = fs::metadata(path)?.permissions();
    replaced(path, bytes, &allowed)?;
    Ok((before, allowed))
}

/// Puts `bytes` in the place of the file at `path`: they are written whole beside it, with the permissions `allowed`, and then moved into its place, so that what the file allows is not asked of it.
///
/// # Errors
///
/// What the system said of the step that failed; nothing is then left beside the file.
fn replaced(path: &Path, bytes: &[u8], allowed: &Permissions) -> Result<(), Error> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let partial = path.with_file_name(format!(".{name}.partial"));
    made(&partial, bytes)?;
    fs::set_permissions(&partial, allowed.clone())
        .and_then(|()| fs::rename(&partial, path))
        .inspect_err(|_| {
            let _ = fs::remove_file(&partial);
        })
}

/// Takes away each of `done` that was made, and puts back what each other held before, by [`replaced`]; returns what is told of each that the system let it neither take away nor put back.
fn undone(done: &[Done]) -> Vec<String> {
    let undo = |done: &Done| {
        match &done.before {
        None => fs::remove_file(&done.path)
            .err()
            .map(|why| format!("`{}`, made before it, could not be taken away: {why}", done.file)),
        Some((bytes, allowed)) => replaced(&done.path, bytes, allowed).err().map(|why| {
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
