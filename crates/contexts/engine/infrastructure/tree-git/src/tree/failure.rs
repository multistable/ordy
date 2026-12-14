// SPDX-License-Identifier: MIT OR Apache-2.0
//! The library's and the system's failures, said in the trait's words.

use std::io::ErrorKind;
use std::path::Path;

use ports::{TreeError, TreePath};
use written::Written;

/// Returns the refusal of a read of `what` that failed for `why`, which is
/// the system's own text or this crate's, and never the library's.
pub(super) fn unreadable(what: &str, why: &dyn std::fmt::Display) -> TreeError {
    TreeError::Unreadable {
        what: what.to_owned(),
        why: why.to_string(),
    }
}

/// Returns whether `error`, which the system gave where it was asked of
/// `path`, says that nothing stands there: no entry of that name; a part
/// of the path that is no folder; or, where the system says that the path
/// is too long, the folder that would hold its last name does not hold
/// it, as [`unlisted`] judges. Where that folder holds the name, or cannot
/// be listed, the path may lead to what stands, and that is no absence.
/// No length is counted: the folder's listing is the system's own answer,
/// on a system that counts a name's bytes and on one that counts its
/// characters alike.
pub(super) fn absent(error: &std::io::Error, path: &Path) -> bool {
    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
        || (error.kind() == ErrorKind::InvalidFilename && unlisted(path))
}

/// Returns whether the folder that would hold the last name of `path`,
/// the folder where the process stands where `path` is that name alone,
/// can be listed and does not hold the name. Where the system says that
/// the folder's own path is too long, the folder is judged so in turn, so
/// that a folder at which nothing stands holds nothing, and one that
/// stands is never taken for none. An entry of a listing that cannot be
/// read leaves it unknown, and so does a path that ends in no name.
fn unlisted(path: &Path) -> bool {
    let Some(name) = path.file_name() else {
        return false;
    };
    let folder = match path.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        Some(_) | None => Path::new("."),
    };
    match std::fs::read_dir(folder) {
        Ok(listing) => {
            let mut held = listing.map(|entry| entry.map(|entry| entry.file_name()));
            !held.any(|entry| entry.map_or(true, |held| held == name))
        }
        Err(error) if error.kind() == ErrorKind::InvalidFilename => unlisted(folder),
        Err(_) => false,
    }
}

/// Returns why the library failed with `error`, in words that hold
/// nothing of a file of the repository's: the system's own, where the
/// system refused the library something; and otherwise no more than
/// `otherwise`, words of this crate's, since the library's own words may
/// hold a piece of what it read.
pub(crate) fn in_no_words_of_a_file(error: &gix::Error, otherwise: &str) -> String {
    match error.downcast_any_ref::<std::io::Error>() {
        Some(system) if system.raw_os_error().is_some() => system.to_string(),
        Some(_) | None => otherwise.to_owned(),
    }
}

/// Returns the refusal of a read of the file at `path` of the working tree
/// that failed for `why`.
pub(super) fn file(path: &TreePath, why: &dyn std::fmt::Display) -> TreeError {
    unreadable(&format!("The file `{path}` of the working tree"), why)
}

/// Returns the refusal of a listing of the folder at `path` of the working
/// tree, its top where `path` is empty, that failed for `why`.
pub(super) fn folder(path: &[u8], why: &dyn std::fmt::Display) -> TreeError {
    if path.is_empty() {
        return unreadable("The top folder of the working tree", why);
    }
    let named = Written(path);
    unreadable(&format!("The folder `{named}` of the working tree"), why)
}

/// Returns the refusal of a look at what stands at `path` of the working
/// tree that failed for `why`.
pub(super) fn place(path: &[u8], why: &dyn std::fmt::Display) -> TreeError {
    let named = Written(path);
    unreadable(
        &format!("What stands at `{named}` of the working tree"),
        why,
    )
}

/// Returns `path`, a place on disk, as a refusal writes a path: the way
/// in which the tree writes a path that is no text, each byte that is no
/// UTF-8 as `\x` and its two hexadecimal digits and a backslash as two.
pub(super) fn written(path: &Path) -> String {
    Written(path.as_os_str().as_encoded_bytes()).to_string()
}
