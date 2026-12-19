// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `--snapshot` writes: the graph's snapshot, in a file made where none stands, and never over another nor left in part (2.1 of `docs/spec/profile.md`).

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write as _};
use std::path::Path;

use formats::{Refusal, echo};

/// Writes `bytes` to a file made at `file`, a path from the current folder.
///
/// # Errors
///
/// `output_exists` where anything stands at `file`, which is left as it
/// was; `unwritable_output` where the file cannot be made or written, with
/// the folder that it would stand in and what the system said, and nothing
/// left at `file`. A refusal is handed in a box, since it is larger than an
/// error is carried.
pub(super) fn write(file: &str, bytes: &[u8]) -> Result<(), Box<Refusal>> {
    let path = Path::new(file);
    let folder = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_string_lossy().into_owned(),
        _ => ".".to_owned(),
    };
    let unwritable = |why: &std::io::Error| {
        Box::new(Refusal::unwritable_output(
            &echo(&folder),
            &echo(&format!("{file}: {why}")),
        ))
    };
    let mut made = match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(made) => made,
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            return Err(Box::new(Refusal::output_exists(&echo(file))));
        }
        Err(error) => return Err(unwritable(&error)),
    };
    made.write_all(bytes)
        .and_then(|()| made.sync_all())
        .map_err(|error| {
            let _ = fs::remove_file(path);
            unwritable(&error)
        })
}

#[cfg(test)]
mod tests;
