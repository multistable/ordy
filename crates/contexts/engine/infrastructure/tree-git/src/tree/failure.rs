// SPDX-License-Identifier: MIT OR Apache-2.0
//! The library's and the system's failures, said in the trait's words.

use std::io::ErrorKind;
use std::path::{Component, Path};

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

/// The most bytes that a name holds on a system that the crate is built
/// for: 255, where a system counts a name's bytes, and fewer than the
/// bytes of 256 characters, where it counts them.
const NAME: usize = 255;

/// Returns whether `error`, which the system gave where it was asked of
/// `path`, says that nothing stands there: no entry of that name; a part
/// of the path that is no folder; or a name too long, where a name of
/// `path` holds more than 255 bytes, at which nothing can stand on any
/// system, so that a name past one system's limit and within another's
/// is answered alike. A path too long only as a whole, each name of it
/// within the limit, may lead to what stands: the system does not say,
/// and that is no absence.
pub(super) fn absent(error: &std::io::Error, path: &Path) -> bool {
    let too_long = |part: Component| part.as_os_str().len() > NAME;
    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
        || (error.kind() == ErrorKind::InvalidFilename && path.components().any(too_long))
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
