// SPDX-License-Identifier: MIT OR Apache-2.0
//! A missing import of a file as the graph keeps it, with how it fails (2.27, 2.60 to 2.62, 2.68 and 2.90 of `docs/spec/graph.md`).

use super::edges::{Certainty, Loads};
use super::given::File;

/// A missing import of a file (2.27 of `docs/spec/graph.md`): the name that
/// it looks up, its hop word, and how it fails (2.60 to 2.62, 2.68 and
/// 2.90).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Missing {
    /// The file whose statements write it.
    pub file: File,
    /// The name, as the graph keeps it.
    pub name: String,
    /// The hop word of where its statements stand.
    pub loads: Loads,
    /// Whether each statement that writes it stands in a `try` clause that
    /// catches an import's failure (2.60).
    pub caught: bool,
    /// Whether its missing part is looked up in a module (2.61).
    pub in_a_module: bool,
    /// Whether a file on its way reaches at import one that installs
    /// names (2.62).
    pub installed: bool,
    /// What the tree declares its missing part (2.90).
    pub declared: Declared,
    /// How sure it is that the name is missing: possible where the file
    /// of its missing part would stand at a path that the repository's own
    /// ignore rules ignore, so that the hop into the name that it writes is
    /// possible (2.68); certain otherwise.
    pub certainty: Certainty,
}

/// What the tree declares a missing import's missing part (2.90 of
/// `docs/spec/graph.md`): nothing, or an extension module, where a stub, or
/// a Cython source or a template of one, stands where the part's file
/// would stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Declared {
    /// Nothing that stands where the part's file would stand declares it.
    Nothing,
    /// A module that a build compiles, which is no file with the ending
    /// `.py`.
    ExtensionModule,
}

impl Declared {
    /// Whether the tree declares the part a module, which the build makes,
    /// so that an import of it writes no missing name (1.16 of
    /// `docs/spec/selector.md`).
    #[must_use]
    pub const fn is_a_module(self) -> bool {
        match self {
            Self::Nothing => false,
            Self::ExtensionModule => true,
        }
    }
}
