// SPDX-License-Identifier: MIT OR Apache-2.0
//! A table of one side's rule file, as the comparison holds it: its file, the folder that its texts are read from, the table, and what the side's reader made of it (3.12 of `docs/spec/check.md`).

use rules::Place;

use super::RuleFiles;
use super::meant::Meant;
use crate::document::Table;
use crate::local::folder_of;
use crate::read::Declarations;

/// A table of one side's rule file: its file, the folder that its texts
/// are read from, the table, what the side declares, and what its reader
/// made of the table.
#[derive(Clone, Copy)]
pub(super) struct Held<'d> {
    /// The file, by its path from the top.
    pub(super) file: &'d str,
    /// The folder that its texts are read from: the file's; none of a
    /// `[[units]]`, a template and its rules, whose texts each unit reads
    /// from its own.
    pub(super) home: Option<&'d str>,
    /// The table.
    pub(super) table: &'d Table,
    /// What the side declares, as the check read it.
    pub(super) read: &'d Declarations,
    /// What the reader made of the table, where it is a rule, a
    /// `[[units]]` or a template.
    pub(super) meant: Option<Meant<'d>>,
}

impl<'d> Held<'d> {
    /// Returns the local file at `path`, from the top, whose document is
    /// `document`, its texts read from its folder, of the side that
    /// declares `read`.
    pub(super) fn local(path: &'d str, document: &'d Table, read: &'d Declarations) -> Self {
        Self {
            file: path,
            home: Some(folder_of(path)),
            table: document,
            read,
            meant: None,
        }
    }

    /// Returns the table `table` of the same file, which its reader made
    /// into `meant`.
    pub(super) const fn of(self, table: &'d Table, meant: Option<Meant<'d>>) -> Self {
        Self {
            table,
            meant,
            ..self
        }
    }

    /// Returns it, its texts read from each unit's folder.
    pub(super) const fn unit(self) -> Self {
        Self { home: None, ..self }
    }

    /// Returns the place of its key `key`, or of the table where it holds
    /// none.
    pub(super) fn place(self, key: &str) -> Place {
        let line = self
            .table
            .entry(key)
            .map_or(self.table.line, |entry| entry.line);
        at(self.file, line)
    }
}

/// Returns the place at `line` of `file`.
pub(super) fn at(file: &str, line: u32) -> Place {
    Place {
        file: file.to_owned(),
        line,
    }
}

/// Returns the configuration's top of `files`, where one stands.
pub(super) fn top(files: &RuleFiles) -> Option<Held<'_>> {
    files.root.as_ref().map(|(path, table)| Held {
        file: path,
        home: Some(""),
        table,
        read: &files.declarations,
        meant: None,
    })
}
