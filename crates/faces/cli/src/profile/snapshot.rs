// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `--snapshot` writes: the graph's snapshot, in a file made by the face's one writer where nothing stands, and never over another nor left in part (1.11 of `docs/spec/profile.md`).

use std::io::ErrorKind;
use std::path::Path;

use formats::{Refusal, echo};

use crate::migrate::made;

/// Writes `bytes` to a file made at `file`, a path from the current folder, as [`made`] makes one.
///
/// # Errors
///
/// `output_exists` where anything stands at `file`, which is left as it
/// was; `unwritable_output` where the file cannot be made or written, with
/// the folder that it would stand in, and what the system said before the
/// path, so that a long path never cuts the reason; nothing is left at `file`. A refusal is handed in a box, since it is larger than an
/// error is carried.
pub(super) fn write(file: &str, bytes: &[u8]) -> Result<(), Box<Refusal>> {
    made(Path::new(file), bytes).map_err(|error| {
        if error.kind() == ErrorKind::AlreadyExists {
            return Box::new(Refusal::output_exists(&echo(file)));
        }
        let folder = match Path::new(file).parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent.to_string_lossy().into_owned(),
            _ => ".".to_owned(),
        };
        Box::new(Refusal::unwritable_output(
            &echo(&folder),
            &echo(&format!("{error}: {file}")),
        ))
    })
}

#[cfg(test)]
mod tests;
