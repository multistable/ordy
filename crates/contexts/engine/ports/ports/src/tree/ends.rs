// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether a file of one tree and a file of another differ by more than
//! their line ends: the one rule by which a file that git wrote into a
//! working tree with other line ends than its commit holds is no change.

use super::path::TreePath;
use super::port::Tree;

/// How many of a file's first bytes are looked at for a zero byte, which
/// makes the file binary.
const FIRST_FEW_BYTES: usize = 8000;

/// Returns whether git holds a file of `bytes` as binary, whose line ends
/// it never writes anew: whether a zero byte stands among its first 8,000.
#[must_use]
pub fn is_binary(bytes: &[u8]) -> bool {
    bytes.iter().take(FIRST_FEW_BYTES).any(|byte| *byte == 0)
}

/// Returns `bytes` with each CRLF read as LF, and nothing else read
/// otherwise: a lone CR stays as it is.
fn lf(bytes: &[u8]) -> impl Iterator<Item = u8> {
    let mut rest = bytes.iter().copied().peekable();
    std::iter::from_fn(move || {
        let byte = rest.next()?;
        let ends = (byte == b'\r').then(|| rest.next_if_eq(&b'\n')).flatten();
        Some(ends.unwrap_or(byte))
    })
}

/// Returns whether the file at a path of one tree and the file at a path of
/// another, each a tree with the path, differ by more than their line ends:
/// whether they hold other bytes once each CRLF of either is read as LF, as
/// Python reads it, and as git reads a file whose line ends it wrote anew.
///
/// A file that git holds as binary ([`is_binary`]) in either tree is
/// compared by its bytes. No attribute and no setting of git is read, so
/// that one pair of files gives one answer whoever asks. A file whose bytes
/// either tree cannot give is taken as edited, so that nothing is passed
/// over that could not be compared.
#[must_use]
pub fn edited<H: Tree, B: Tree>(
    (tree, path): (&H, &TreePath),
    (base, was): (&B, &TreePath),
) -> bool {
    match (tree.bytes(path), base.bytes(was)) {
        (Ok(ours), Ok(theirs)) if ours == theirs => false,
        (Ok(ours), Ok(theirs)) => {
            is_binary(&ours) || is_binary(&theirs) || !lf(&ours).eq(lf(&theirs))
        }
        (Err(_), _) | (_, Err(_)) => true,
    }
}
