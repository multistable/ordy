// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why an overlay writes no snapshot.

use std::fmt;

/// Why an overlay writes no snapshot of the graph that it assumes.
///
/// A path that is no path of a file, and a name that is no dotted name,
/// are refused as they are said. Where the overlay is written, the paths
/// that it removes are judged first: each that the graph holds no file at,
/// in their order, and then each that the overlay names besides, in
/// theirs; then the paths that it adds, in theirs, then the cuts, in theirs, then the names of the
/// table overlaid, in theirs, then the missing imports kept, in theirs,
/// then the packages that edges go into, in theirs, and the first fault is
/// given; so the same overlay is refused in
/// the same way whatever order it was said in.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OverlayError {
    /// A path said is no path of a file of a codebase.
    NoPath {
        /// The path, as it was said.
        path: String,
    },
    /// A path that the overlay adds and a file of the graph overlaid stand
    /// one inside the other: one is a folder that holds the other.
    Nested {
        /// The path added.
        path: String,
        /// The file that holds it, or that it holds, the first in order.
        other: String,
    },
    /// A cut or a removal names a path at which the graph holds no file.
    NoFile {
        /// The path.
        path: String,
    },
    /// A path that the overlay removes is named by another thing that it
    /// assumes.
    Removed {
        /// The path.
        path: String,
    },
    /// A name said is no dotted name: one or more parts joined by dots,
    /// none of them empty.
    NoName {
        /// The name, as it was said.
        name: String,
    },
    /// A name of the table of names overlaid whose parent, the name less
    /// its last part, has no entry in it, as a freeze refuses it.
    Unparented {
        /// The name.
        name: String,
    },
    /// A missing import of a file kept is written from the top, and the
    /// first part of its name has no entry in the table of names
    /// overlaid, as a freeze refuses it.
    MissingName {
        /// The path of its file.
        path: String,
        /// Its name.
        name: String,
    },
    /// An edge given, or one of the graph's, goes into an external package
    /// whose name names none once the names are overlaid, as a freeze
    /// refuses it: one that gives something, or of several parts whose
    /// first gives nothing.
    ImportRoot {
        /// The package's name, as it was given.
        package: String,
    },
    /// The graph that the overlay assumes holds more than a snapshot
    /// counts.
    TooLarge,
}

impl fmt::Display for OverlayError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPath { path } => write!(
                formatter,
                "`{}` is no path of a file of a codebase: a path is the names of the folders from the codebase's top down to the file, and the file's own, joined by `/`. Name a file by such a path, with no empty name, no `.` or `..`, and no byte 0.",
                path.escape_debug()
            ),
            Self::Nested { path, other } => write!(
                formatter,
                "The overlay adds `{}`, and `{}` stands inside it or holds it, so that one path would be a file and a folder. Add a file at a path that no file of the graph stands under, and under no file.",
                path.escape_debug(),
                other.escape_debug()
            ),
            Self::NoFile { path } => write!(
                formatter,
                "A cut or a removal names `{}`, where the graph holds no file. Cut an import between two files of the graph, and remove a file that it holds.",
                path.escape_debug()
            ),
            Self::Removed { path } => write!(
                formatter,
                "The overlay removes `{}` and names it besides. Remove a file that nothing else that the overlay assumes names.",
                path.escape_debug()
            ),
            Self::NoName { name } => write!(
                formatter,
                "`{}` is no dotted name: a dotted name is one or more parts joined by dots, none of them empty. Give a module name or a name's giving by such a name.",
                name.escape_debug()
            ),
            Self::Unparented { name } => write!(
                formatter,
                "The table of names overlaid holds `{}` and no entry of its parent, the name less its last part. Give the parent what it gives, a package with no file where it has no file.",
                name.escape_debug()
            ),
            Self::MissingName { path, name } => write!(
                formatter,
                "`{}` keeps the missing import `{}`, whose first part has no entry in the table of names overlaid. Give the first part what it gives, or remove the file.",
                path.escape_debug(),
                name.escape_debug()
            ),
            Self::ImportRoot { package } => write!(
                formatter,
                "An edge goes into the external package `{}`, which names none once the names are overlaid: it gives something, or it has several parts and its first part gives nothing. Name an external package by the first part of a name, where that part gives nothing.",
                package.escape_debug()
            ),
            Self::TooLarge => write!(
                formatter,
                "The graph that the overlay assumes holds more files, edges, labels or text than a snapshot counts. Assume less, or freeze a part of the codebase."
            ),
        }
    }
}

impl std::error::Error for OverlayError {}
