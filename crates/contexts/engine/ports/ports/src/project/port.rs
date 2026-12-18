// SPDX-License-Identifier: MIT OR Apache-2.0
//! The trait of what reads a project's file.

use declarations::Table;

use super::beside::Beside;
use super::document::NoDocument;
use super::reading::Reading;
use super::tool::{Tool, Value};

/// How the lists of a document are written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lists {
    /// Each list on the line of its key.
    Inline,
    /// A list of two entries or more with each entry on a line of its own,
    /// for a file that a person edits, and a shorter one on the line of its
    /// key.
    EntryALine,
}

/// Reads a project's `pyproject.toml` into what it states of its roots.
///
/// A reading never fails: an invalid file is
/// [`Reading::Invalid`], with why. It is a function of what it is given
/// alone: the same folder, bytes, paths and entries beside the file give
/// the same reading. It says what the file states, and never whether a
/// folder that the file states holds a file of the codebase, which the
/// graph judges (1.32 of `docs/spec/graph.md`).
pub trait Projects {
    /// Returns what the project at `folder` states of its roots, a path
    /// from the tree's top or `.` for the top, read from `file`, the bytes
    /// of its `pyproject.toml`. `paths` are the paths, from the top, of
    /// every file that stands once the tree is read through its links, a
    /// path through a link among them, and of no link that is left out;
    /// `beside` is each file that stands in the project's own folder
    /// beside its file, and each link that is left out there, by its
    /// name. Which of them a reading asks of is the
    /// reader's own: the engine names none.
    fn reading(&self, folder: &str, file: &[u8], paths: &[String], beside: &[Beside]) -> Reading;

    /// Returns the table that `file`, the bytes of a `pyproject.toml`,
    /// holds at `[tool.<name>]`, or none where it holds none; a reader that
    /// reads no tool's table answers none.
    ///
    /// # Errors
    ///
    /// Why the file is invalid, as a text: its bytes are not UTF-8, or they
    /// are no TOML.
    fn tool(&self, file: &[u8], name: &str) -> Result<Option<Tool>, String> {
        self.table(file, &["tool", name])
    }

    /// Returns the table that `file`, the bytes of a TOML file, holds at
    /// the keys `at`, each table under the one before, the file's own top
    /// where `at` is empty: each key as TOML gives its name, in the order
    /// in which the file writes them, and each value, each with its line;
    /// or none where the file holds nothing there, or a value that is no
    /// table under a key before the last. A reader that reads no TOML
    /// answers none.
    ///
    /// # Errors
    ///
    /// [`NoDocument`], where the file is invalid, as [`Projects::tool`]
    /// says, or where the last key holds a value that is no table, whose
    /// shape it names, as `` `tool.ordy` is an integer, not a table `` does.
    fn document(&self, file: &[u8], at: &[&str]) -> Result<Option<Table>, NoDocument> {
        let _ = (file, at);
        Ok(None)
    }

    /// Returns the table that `file`, the bytes of a TOML file, holds at
    /// the keys `at`, each table under the one before, the file's own top
    /// where `at` is empty, its values as TOML gives them; or none where
    /// the file holds nothing there, or a value that is no table. A reader
    /// that reads no TOML answers none.
    ///
    /// # Errors
    ///
    /// Why the file is invalid, as a text, as [`Projects::tool`] says.
    fn table(&self, file: &[u8], at: &[&str]) -> Result<Option<Tool>, String> {
        let _ = (file, at);
        Ok(None)
    }

    /// Returns every key beneath the table that `file`, the bytes of a TOML
    /// file, holds at the keys `at`, each by its path from that table: a
    /// key of a table under it after the table's path and a dot, and one of
    /// a table of a list after the list's path and the table's place,
    /// counted from 1, as `owes[2].tests`, and a name that is no bare key
    /// of TOML written as [`key_written`] writes it, as `"cei.ling"`; in the
    /// order in which the file writes them, or, by default, in the order of
    /// the names of the table that [`Projects::table`] gives; none where no
    /// table stands there.
    ///
    /// # Errors
    ///
    /// Why the file is invalid, as [`Projects::tool`] says.
    fn paths(&self, file: &[u8], at: &[&str]) -> Result<Option<Vec<String>>, String> {
        Ok(self.table(file, at)?.as_ref().map(named_paths))
    }

    /// Returns `document` written as the text of a TOML file, under the
    /// keys `at`, each table under the one before, the file's own top where
    /// `at` is empty, and its lists as `lists` says, so that
    /// [`Projects::document`] reads the same tables back at `at`, whatever
    /// `lists` is; none where this reader writes no TOML.
    ///
    /// # Errors
    ///
    /// Why it cannot be written, as a text: a value that TOML cannot write.
    fn written(
        &self,
        document: &Table,
        at: &[&str],
        lists: Lists,
    ) -> Result<Option<String>, String> {
        let _ = (document, at, lists);
        Ok(None)
    }

    /// Returns the number of what this reader gives, which moves with every
    /// change to the reading of some file: a graph kept from its readings
    /// is not this reader's where the number differs.
    fn reader(&self) -> u32;
}

/// Returns the name of a key as a path of [`Projects::paths`] writes it:
/// as it is, where it is a bare key of TOML, of ASCII letters, digits, `_`
/// and `-` alone; else quoted, as TOML quotes one, each quote and
/// backslash of it after a backslash, so that no name reads as two parts of
/// a path.
#[must_use]
pub fn key_written(name: &str) -> String {
    let bare = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-';
    if !name.is_empty() && name.bytes().all(bare) {
        return name.to_owned();
    }
    let escaped = name.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\"")
}

/// Returns every key beneath `table`, as [`Projects::paths`] writes one, in
/// the order of the names.
pub(super) fn named_paths(table: &Tool) -> Vec<String> {
    let mut paths = Vec::new();
    beneath(table, "", &mut paths);
    paths
}

/// Holds in `paths` each key beneath `table`, under `above`, as
/// [`Projects::paths`] writes one, in the order of the names.
fn beneath(table: &Tool, above: &str, paths: &mut Vec<String>) {
    for (key, value) in table {
        let path = format!("{above}{}", key_written(key));
        paths.push(path.clone());
        match value {
            Value::Table(inner) => beneath(inner, &format!("{path}."), paths),
            Value::List(items) => {
                for (place, item) in items.iter().enumerate() {
                    if let Value::Table(inner) = item {
                        beneath(inner, &format!("{path}[{}].", place + 1), paths);
                    }
                }
            }
            Value::Text(_) | Value::Boolean(_) | Value::Written(_) => {}
        }
    }
}
