// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `--out` writes: the decision's record and the list of tests to run, in the folder that it names, and never an older list where it cannot write them, save where the system lets it be neither taken away nor emptied (1.6 of `docs/spec/impact.md`).

use std::fs::{self, OpenOptions};
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};

use ::run::Written;

/// The file that holds the decision's record.
const DECISION: &str = "decision.json";

/// The file that holds the tests to run.
const TESTS: &str = "tests.txt";

/// Writes `written` in the folder at `folder`, made where none stands: it
/// first takes away the list of tests that an earlier run left there, or
/// empties it where it cannot be taken away; then writes the decision's
/// record and the list each to a file beside it, and moves them into their
/// places, the record first, taking the record away again where the list
/// cannot follow it. So a list stands there only whole and only of this
/// answer, and the record of this answer only beside its list.
///
/// # Errors
///
/// What the system said of the first step that failed; where the earlier
/// list can be neither taken away nor emptied, it stays as it was.
pub(super) fn write(folder: &Path, written: &Written) -> Result<(), String> {
    fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    cleared(&folder.join(TESTS))?;
    let decision = partial(folder, DECISION, &written.decision)?;
    let tests = partial(folder, TESTS, &written.tests).inspect_err(|_| {
        let _ = fs::remove_file(&decision);
    })?;
    let placed = fs::rename(&decision, folder.join(DECISION)).and_then(|()| {
        fs::rename(&tests, folder.join(TESTS)).inspect_err(|_| {
            let _ = fs::remove_file(folder.join(DECISION));
        })
    });
    placed.map_err(|error: Error| {
        let _ = fs::remove_file(&decision);
        let _ = fs::remove_file(&tests);
        error.to_string()
    })
}

/// Takes away the file at `path`, or, where it cannot be taken away,
/// empties it in place; nothing where none stands there.
///
/// # Errors
///
/// What the system said of taking it away, where it can be neither taken
/// away nor emptied.
fn cleared(path: &Path) -> Result<(), String> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(path)
            .map(drop)
            .map_err(|_| error.to_string()),
    }
}

/// Writes `text` to the file beside the file `name` of `folder`, and returns
/// its path; takes it away where the write fails.
///
/// # Errors
///
/// What the system said of the write.
fn partial(folder: &Path, name: &str, text: &str) -> Result<PathBuf, String> {
    let partial = folder.join(format!(".{name}.partial"));
    fs::write(&partial, text).map_err(|error| {
        let _ = fs::remove_file(&partial);
        error.to_string()
    })?;
    Ok(partial)
}
