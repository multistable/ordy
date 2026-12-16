// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of recordings through its public surface, on files that each test writes under cargo's folder for a test's files, in a folder that is removed when the test ends: `suite.rs` holds it to the suite of a reader of recordings, and `read.rs` what a file is read as, each reason that it is not, and that a test's folder goes with what it holds.

use std::fs;
use std::path::{Path, PathBuf};

mod read;
mod suite;

/// Holds a folder made for one test, and removes it, with all that the test made in it, when the value is dropped, whether the test passed or panicked, so that no run leaves a file behind.
struct Fresh(PathBuf);

impl Fresh {
    /// Returns where the folder stands.
    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Fresh {
    fn drop(&mut self) {
        // The removal takes each entry by the handle of the folder that
        // holds it, never by its whole path, so that a chain of folders
        // whose whole path passes the system's limit goes too. A folder
        // that cannot be removed is left for the next run's `fresh`, which
        // removes it before it makes its own.
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Returns a folder for the test `name` that holds nothing, made anew, and removed when the value is dropped.
fn fresh(name: &str) -> Fresh {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("recordings-files")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    let made = fs::create_dir_all(&folder);
    assert!(made.is_ok(), "{} is made: {made:?}", folder.display());
    Fresh(folder)
}
