// SPDX-License-Identifier: MIT OR Apache-2.0
//! A draft asked of a folder, in the engine's own words: its units, and the configuration that declares them (`docs/spec/init.md`).

/// A unit of a draft, and what it reads outside itself, in the rules' own
/// words.
pub use rules::{Drafted, Needed};

use crate::migrated::Text;

/// What a draft answers of a folder: its units, every rule of which is kept as the code stands, and the file that declares them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draft {
    /// The configuration at the top that declares them, by its path from the top; nothing for a draft of no unit.
    pub file: Option<String>,
    /// Its units, in the order of their paths: none where no level of the package tree holds two.
    pub units: Vec<Drafted>,
    /// Each file that the draft writes, with its whole text: the configuration at the top, and none for a draft of no unit.
    pub texts: Vec<Text>,
}
