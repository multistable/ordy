// SPDX-License-Identifier: MIT OR Apache-2.0
//! A table of one side's rule file, as the comparison holds it: its file, the folder that its texts are read from, the table and its kind (3.12 of `docs/spec/check.md`).

use rules::Place;

use super::RuleFiles;
use super::defaulted::File;
use crate::document::Table;
use crate::keys::Keyed;
use crate::local::folder_of;

/// The folder that the texts of a `[[units]]`, of a template and of its
/// rules are read from on both sides, since each unit reads them from its
/// own folder: a stand-in deep enough that a grant's `..` climbs no higher
/// than the top, so that a path is compared as the documents resolve it.
const UNIT: &str = "ordy-unit-1/ordy-unit-2/ordy-unit-3/ordy-unit-4/ordy-unit-5/ordy-unit-6/ordy-unit-7/ordy-unit-8";

/// A table of one side's rule file: its file, the folder that its texts
/// are read from, the table and its kind.
#[derive(Clone, Copy)]
pub(super) struct Held<'d> {
    /// The file.
    pub(super) file: File<'d>,
    /// The folder that its texts are read from: the file's, or, of a
    /// `[[units]]`, a template and its rules, [`UNIT`].
    pub(super) home: &'d str,
    /// The table.
    pub(super) table: &'d Table,
    /// Its kind.
    pub(super) keyed: Keyed,
}

impl<'d> Held<'d> {
    /// Returns the local file at `path`, from the top, whose document is
    /// `document`, its texts read from its folder.
    pub(super) fn local(path: &'d str, document: &'d Table) -> Self {
        Self {
            file: File {
                path,
                document,
                local: true,
            },
            home: folder_of(path),
            table: document,
            keyed: Keyed::Local,
        }
    }

    /// Returns the table `table` of the same file, of the kind `keyed`.
    pub(super) const fn of(self, table: &'d Table, keyed: Keyed) -> Self {
        Self {
            table,
            keyed,
            ..self
        }
    }

    /// Returns the table `table` of the same file, of the kind `keyed`,
    /// whose texts each unit reads from its own folder.
    pub(super) const fn unit(self, table: &'d Table, keyed: Keyed) -> Self {
        Self {
            home: UNIT,
            ..self.of(table, keyed)
        }
    }

    /// Returns the place of its key `key`, or of the table where it holds
    /// none.
    pub(super) fn place(self, key: &str) -> Place {
        let line = self
            .table
            .entry(key)
            .map_or(self.table.line, |entry| entry.line);
        at(self.file.path, line)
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
        file: File {
            path,
            document: table,
            local: false,
        },
        home: "",
        table,
        keyed: Keyed::Top,
    })
}
