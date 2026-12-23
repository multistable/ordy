// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether a change edits a file that both its sides hold (4.3 of `docs/spec/check.md`).

use ports::{Tree, TreePath, lf_ends};

/// Returns whether the file at a path of one tree and the file at a path of
/// another, each a tree with the path, hold other bytes once each CRLF of
/// either is read as LF, as Python reads it, save in a file that git holds as
/// binary ([`lf_ends`]). A file whose bytes either tree cannot give is taken
/// as edited, so that nothing is passed over that could not be compared.
pub(crate) fn edited<H: Tree, B: Tree>(
    (tree, path): (&H, &TreePath),
    (base, was): (&B, &TreePath),
) -> bool {
    match (tree.bytes(path), base.bytes(was)) {
        (Ok(ours), Ok(theirs)) => ours != theirs && lf_ends(&ours) != lf_ends(&theirs),
        (Err(_), _) | (_, Err(_)) => true,
    }
}
