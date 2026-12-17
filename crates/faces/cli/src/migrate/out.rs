// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that `rules migrate` writes: each made where nothing stands, or the configuration at the top written with what it held before what the migration declares; and never a file over another, nor one left in part.

use std::fs::{self, File, OpenOptions};
use std::io::{Error, ErrorKind, Write as _};
use std::path::{Path, PathBuf};

use ::run::{How, Text};

/// Why the files of a migration are not written: the file at which a step failed, by its path from the top, and what stopped it.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Unwritten {
    /// A file stands where one is made: one that the tree's listing leaves out, as a file that git ignores.
    Stands(String),
    /// The system refused a step, with what it said.
    Refused(String, String),
}

/// Writes each of `texts` at its path from the folder `top`. Where one step fails, the files made before it are taken away again, and the configuration that was followed is written back as it was.
///
/// # Errors
///
/// [`Unwritten`], with the file at which a step failed.
pub(super) fn write(top: &Path, texts: &[Text]) -> Result<(), Unwritten> {
    let mut done: Vec<(PathBuf, Option<Vec<u8>>)> = Vec::new();
    for text in texts {
        let path = top.join(&text.file);
        let placed = match text.how {
            How::Created => made(&path, &text.text).map(|()| None),
            How::Appended => followed(&path, &text.text).map(Some),
        };
        match placed {
            Ok(before) => done.push((path, before)),
            Err(error) => {
                undone(&done);
                let file = text.file.clone();
                let stands = text.how == How::Created
                    && error.kind() == ErrorKind::AlreadyExists
                    && !path.is_dir();
                return Err(if stands {
                    Unwritten::Stands(file)
                } else {
                    Unwritten::Refused(file, error.to_string())
                });
            }
        }
    }
    Ok(())
}

/// Opens the file at `path` to write it, where nothing stands there.
///
/// # Errors
///
/// What the system said, [`ErrorKind::AlreadyExists`] where something stands.
fn opened(path: &Path) -> Result<File, Error> {
    OpenOptions::new().write(true).create_new(true).open(path)
}

/// Makes the file at `path` with `text`, and takes it away where its text is not written whole.
///
/// # Errors
///
/// What the system said of the step that failed.
fn made(path: &Path, text: &str) -> Result<(), Error> {
    let mut file = opened(path)?;
    file.write_all(text.as_bytes()).inspect_err(|_| {
        let _ = fs::remove_file(path);
    })
}

/// Writes `text` at `path`, over the configuration that it follows, and returns the bytes that stood there: the text is written whole beside its place, with the permissions of the file that it takes the place of, and then moved into it.
///
/// # Errors
///
/// What the system said of the step that failed.
fn followed(path: &Path, text: &str) -> Result<Vec<u8>, Error> {
    let before = fs::read(path)?;
    let allowed = fs::metadata(path)?.permissions();
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let partial = path.with_file_name(format!(".{name}.partial"));
    made(&partial, text)?;
    fs::set_permissions(&partial, allowed)
        .and_then(|()| fs::rename(&partial, path))
        .inspect_err(|_| {
            let _ = fs::remove_file(&partial);
        })?;
    Ok(before)
}

/// Takes away each of `done` that was made, and writes back what each other held before.
fn undone(done: &[(PathBuf, Option<Vec<u8>>)]) {
    for (path, before) in done {
        let _ = match before {
            None => fs::remove_file(path),
            Some(bytes) => fs::write(path, bytes),
        };
    }
}
