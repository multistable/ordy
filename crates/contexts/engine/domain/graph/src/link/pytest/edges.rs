// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edges of pytest's loading, given to a builder (2.66 of `docs/spec/graph.md`).

use std::collections::BTreeSet;

use super::folders::Folders;
use crate::build::Builder;
use crate::edge::{Certainty, Loads};
use crate::link::PARENT_PACKAGE;

/// The label of an edge from a test module or a conftest to a conftest
/// whose folder holds it, which pytest loads before it imports the one or
/// loads the other.
pub const CONFTEST: &str = "conftest";

/// Gives `builder` the edges of pytest's loading of each file at `from`,
/// among the paths whose folders `folders` holds, every path of a codebase
/// once: each certain, at import and with no line, an edge to a conftest
/// by [`CONFTEST`] and one to a package's file by [`PARENT_PACKAGE`]
/// (2.66).
pub(crate) fn give(folders: &Folders<'_>, from: &BTreeSet<&str>, builder: &mut Builder) {
    for path in from {
        let conftests = folders.conftests(path);
        let packages = folders.packages(path);
        let (certain, loads) = (Certainty::Certain, Loads::AtImport);
        builder.edges(path, &conftests, certain, loads, CONFTEST, None);
        builder.edges(path, &packages, certain, loads, PARENT_PACKAGE, None);
    }
}
