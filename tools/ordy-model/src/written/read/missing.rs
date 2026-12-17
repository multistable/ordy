// SPDX-License-Identifier: MIT OR Apache-2.0
//! A missing import, how it fails and each statement that writes it, as a codebase as read keeps them (2.18, 2.27, 2.60 to 2.62 and 2.68 of `docs/spec/graph.md`).

use crate::graph::{Certainty, File, Loads};

use super::super::codebase::Raised;
use super::Statement;

/// A missing import of a file: a name that a statement looks up, which
/// the codebase holds in part and no further, or a relative name that
/// names nothing; one for each file, name and hop word, however many
/// statements write it (2.27).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Missing {
    /// The file whose statements write it.
    pub file: File,
    /// The dotted name that was looked up, or, for a relative name that
    /// names nothing, its dots, the module named after them and the name
    /// imported, joined by a dot: `.a.x` for `from .a import x`, `.x` for
    /// `from . import x`, and the dots and the module for a star.
    pub name: String,
    /// The hop word of where its statements stand.
    pub loads: Loads,
}

/// How a missing import fails (2.60 to 2.62 and 2.68): whether each statement that
/// writes it is caught, whether, for one of them on an order that counts,
/// the part that gives nothing is looked up in a module, the class that
/// its failure raises, whether a file on its way reaches one that
/// installs names, and how sure it is that it fails, possible where its
/// file would stand at an ignored path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fails {
    /// Whether every statement that writes it stands in a `try` clause
    /// that catches the class that its failure raises (2.60).
    pub caught: bool,
    /// Whether the part that gives nothing is looked up in a module, for
    /// a statement that writes it on an order that counts (2.61).
    pub in_a_module: bool,
    /// The class that its failure raises: a plain `ImportError` where a
    /// statement that writes it raises one on some order (2.60).
    pub raised: Raised,
    /// Whether a file that Python loads on the way to its missing part,
    /// for a statement that writes it on an order that counts, reaches at
    /// import a file that installs names, itself among them (2.62).
    pub installed: bool,
    /// How sure it is that it fails: possible where the file of its
    /// missing part would stand at a path that the repository's own ignore
    /// rules ignore, for a statement that writes it on an order that
    /// counts (2.68); certain otherwise.
    pub certainty: Certainty,
}

impl Default for Fails {
    /// Returns how a missing import fails that is not caught, is looked up
    /// in no module, raises `ModuleNotFoundError`, has no file on its way
    /// that installs names, and surely fails.
    fn default() -> Self {
        Self {
            caught: false,
            in_a_module: false,
            raised: Raised::default(),
            installed: false,
            certainty: Certainty::Certain,
        }
    }
}

/// A statement of a file that writes a missing import: one for each
/// statement and each missing import that it writes, kept beside the
/// missing imports so that the statements that write them can be counted
/// (2.18, 2.27).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Writing {
    /// The file whose statement writes the missing import.
    pub file: File,
    /// The missing import's name, as [`Missing`] keeps it.
    pub name: String,
    /// The statement's number in its file, where the caller gives one
    /// (2.18).
    pub statement: Statement,
}
