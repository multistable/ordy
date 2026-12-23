// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree's rule files, as a check compares them with another tree's.

use crate::document::Table;
use crate::read::Declarations;

/// A tree's rule files: the document of the configuration at its top and
/// of each local file beneath it, with what they declare.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RuleFiles {
    /// The configuration at the top, where one stands: its file, by its
    /// path from the top, and its document, the file's whole or its table
    /// `[tool.ordy]`, each line the file's.
    pub root: Option<(String, Table)>,
    /// Each local file, by its path from the top, with its document, in
    /// the order of their paths.
    pub locals: Vec<(String, Table)>,
    /// What they declare.
    pub declarations: Declarations,
}
