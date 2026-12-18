// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a project's file, as the engine asks for one.

use declarations::Table;
use ports::{Beside, Lists, NoDocument, Projects, Reading};

use crate::document::document;
use crate::layout::stated;
use crate::value::{paths_at, read, table_at};

/// The number of what the reader gives: raised with every change to what
/// [`ProjectFiles`] reads from the same folder, bytes, paths and entries
/// beside the file, so that what a cache keeps under it is never read for
/// what another reader gives. The pin of `tests/it/pinned.rs` fails where
/// what it gives over its inputs moves and this number does not.
pub const READER: u32 = 1;

/// Reads a project's `pyproject.toml` into what it states of its roots, by the keys of its build backend (1.23 to 1.31 of `docs/spec/graph.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProjectFiles;

impl Projects for ProjectFiles {
    fn reading(&self, folder: &str, file: &[u8], paths: &[String], beside: &[Beside]) -> Reading {
        match read(file) {
            Ok(table) => stated(folder, &table, paths, beside),
            Err(why) => Reading::Invalid(why),
        }
    }

    fn document(&self, file: &[u8], at: &[&str]) -> Result<Option<Table>, NoDocument> {
        document(file, at)
    }

    fn table(&self, file: &[u8], at: &[&str]) -> Result<Option<ports::Tool>, String> {
        table_at(file, at)
    }

    fn paths(&self, file: &[u8], at: &[&str]) -> Result<Option<Vec<String>>, String> {
        paths_at(file, at)
    }

    fn written(
        &self,
        document: &Table,
        at: &[&str],
        lists: Lists,
    ) -> Result<Option<String>, String> {
        crate::written::written_at(document, at, lists).map(Some)
    }

    fn reader(&self) -> u32 {
        READER
    }
}
