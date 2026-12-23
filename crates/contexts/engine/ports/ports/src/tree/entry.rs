// SPDX-License-Identifier: MIT OR Apache-2.0
//! What stands at a place of a tree, a file, a link or a nested tree, and
//! the token that stands for a file's bytes.

use std::fmt;

use super::path::TreePath;

/// Holds one place of a tree and what stands there.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Entry {
    /// The place, by its path from the tree's top.
    pub path: TreePath,
    /// What stands there.
    pub stands: Stands,
}

/// Names what stands at a place of a tree.
///
/// A tree's adapter follows nothing: a link is named with its target and
/// never read through, and a nested tree is named and never entered, so no
/// answer holds bytes from outside the tree.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stands {
    /// A file, whose bytes [`Tree::bytes`](super::Tree::bytes) gives and
    /// whose token [`Tree::tokens`](super::Tree::tokens) gives.
    File,
    /// A symbolic link, with its target as the link itself states it: a
    /// path that may point anywhere, inside the tree or out of it.
    Link(Vec<u8>),
    /// Another repository's tree that stands at this place, as a submodule
    /// does: its files are no files of this tree, and what
    /// [`Tree::nested`](super::Tree::nested) gives tells whether something
    /// moved in it.
    Nested,
}

/// Stands for a file's bytes, so that a file whose token is known need not
/// be read again.
///
/// A token is its tree's own. Two files of one tree, or of two trees that
/// one adapter gave of one place, carry equal tokens exactly where their
/// bytes are equal. Tokens of two adapters are never compared with each
/// other: each adapter states what its tokens are, and so how strong they
/// are. A token's bytes are for keeping and comparing, and mean nothing
/// else to a caller.
///
/// A token decides one thing: whether a file's bytes changed. It is never
/// the key under which what is known of a file is kept: that key is the
/// content id of the file's bytes, whatever its token is.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Token(Vec<u8>);

impl Token {
    /// Returns the token that holds `bytes`.
    pub fn new(bytes: impl Into<Vec<u8>>) -> Self {
        Self(bytes.into())
    }

    /// Returns the token's bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

/// Writes the token's first eight bytes in hexadecimal, which tell two
/// tokens apart for a person.
impl fmt::Debug for Token {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Token(")?;
        for byte in self.0.iter().take(8) {
            write!(formatter, "{byte:02x}")?;
        }
        formatter.write_str(")")
    }
}
