// SPDX-License-Identifier: MIT OR Apache-2.0
//! The content id: the SHA-256 of a file's bytes, which keys the file's
//! facts.

use std::fmt;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Holds the content id of a file's bytes: their SHA-256, as FIPS 180-4
/// states it.
///
/// SHA-256 gives the same 32 bytes for the same input on every platform,
/// and no one can make two inputs that share them, so two files with one
/// content id hold the same bytes, and a store keys facts by it alone.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ContentId([u8; 32]);

impl ContentId {
    /// Returns the content id of `bytes`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ordy_facts::ContentId;
    ///
    /// assert_eq!(
    ///     ContentId::of(b"abc").to_string(),
    ///     "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    /// );
    /// ```
    #[must_use]
    pub fn of(bytes: &[u8]) -> Self {
        Self(Sha256::digest(bytes).into())
    }

    /// Returns the id's 32 bytes, in the order that SHA-256 gives them.
    #[must_use]
    pub const fn bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Returns the id whose 32 bytes are `digest`, as [`ContentId::bytes`]
    /// gave them: an id kept as its bytes, read back.
    #[must_use]
    pub const fn from_digest(digest: [u8; 32]) -> Self {
        Self(digest)
    }
}

impl fmt::Display for ContentId {
    /// Writes the id as 64 hexadecimal digits in small letters, as
    /// `sha256sum` prints a digest.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0
            .iter()
            .try_for_each(|byte| write!(formatter, "{byte:02x}"))
    }
}

impl fmt::Debug for ContentId {
    /// Writes the id as `ContentId(` and its 64 digits.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "ContentId({self})")
    }
}
