// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why a file holds no document where one is asked of it.

/// Why a file holds no table at the keys asked, and at which line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoDocument {
    /// The line at which the file is at fault, from 1.
    pub line: u32,
    /// Why, in the words of what read it.
    pub why: String,
}
