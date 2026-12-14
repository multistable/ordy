// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of what reads a project's file: what stands for one in tests.

use std::collections::BTreeMap;

use declarations::{Entry, Table, Value};
use facts::ContentId;

use super::beside::Beside;
use super::document::NoDocument;
use super::port::{Projects, named_paths};
use super::reading::Reading;
use super::tool::Tool;

/// Holds, in memory, what each project's file states: the reading that a test gave for its bytes.
///
/// A file that the test gave nothing for states nothing. Its reader's
/// number is 0, or the one that a test gives. Whether a file is
/// UTF-8 is read from its bytes, whatever was given: bytes that are not
/// are an invalid file, as no adapter could read them. Which TOML and which
/// keys a file holds is the test's to give.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemoryProjects {
    /// The reading given for each file, by the content id of its bytes.
    given: BTreeMap<ContentId, Reading>,
    /// The number that it states as its reader's.
    reader: u32,
    /// The documents given for each file, by the content id of its bytes,
    /// each by the keys of its table: none where no table stands there, or
    /// why the file holds none.
    documents: BTreeMap<ContentId, DocumentsOf>,
    /// The tables given for each file, by the content id of its bytes,
    /// each by the keys that lead to it.
    tables: BTreeMap<ContentId, BTreeMap<Vec<String>, Tool>>,
    /// The keys given beneath each table of a file, in the order in which
    /// the file writes them, by the content id of its bytes, each by the
    /// keys that lead to the table.
    paths: BTreeMap<ContentId, BTreeMap<Vec<String>, Vec<String>>>,
}

/// What a file holds at the keys of its tables, by those keys, as
/// [`Projects::document`] answers.
type DocumentsOf = BTreeMap<Vec<String>, Result<Option<Table>, NoDocument>>;

impl MemoryProjects {
    /// Returns a form that reads every file as stating nothing.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            given: BTreeMap::new(),
            reader: 0,
            documents: BTreeMap::new(),
            tables: BTreeMap::new(),
            paths: BTreeMap::new(),
        }
    }

    /// Returns the form stating `reader` as its reader's number.
    #[must_use]
    pub const fn with_reader(mut self, reader: u32) -> Self {
        self.reader = reader;
        self
    }

    /// Returns the form with `reading` as what the file of `bytes` states.
    #[must_use]
    pub fn with(mut self, bytes: &[u8], reading: Reading) -> Self {
        self.given.insert(ContentId::of(bytes), reading);
        self
    }
}

impl MemoryProjects {
    /// Returns the form with `tool` as the table that the file of `bytes`
    /// holds for the tool `name`.
    #[must_use]
    pub fn with_tool(self, bytes: &[u8], name: &str, tool: Tool) -> Self {
        self.with_table(bytes, &["tool", name], tool)
    }
}

impl MemoryProjects {
    /// Returns the form with `document` as what the file of `bytes` answers
    /// for its table at `at`, as [`Projects::document`] answers: a table
    /// that the test gave nothing for stands nowhere.
    #[must_use]
    pub fn with_document(
        mut self,
        bytes: &[u8],
        at: &[&str],
        document: Result<Option<Table>, NoDocument>,
    ) -> Self {
        let at = at.iter().map(|key| (*key).to_owned()).collect();
        self.documents
            .entry(ContentId::of(bytes))
            .or_default()
            .insert(at, document);
        self
    }
}

impl MemoryProjects {
    /// Returns the form with what the file of `bytes` answers for its table
    /// at `at`, as [`MemoryProjects::with_document`] gives it, written as
    /// its keys alone: each key, in the order given, on its own line from
    /// the table's first, 1, and holding an empty table; or, where `keys` is
    /// why the file is invalid, that fault, at its first line.
    #[must_use]
    pub fn with_keys(
        self,
        bytes: &[u8],
        at: &[&str],
        keys: Result<Option<Vec<String>>, String>,
    ) -> Self {
        let document = match keys {
            Ok(keys) => Ok(keys.map(|keys| Table {
                line: 1,
                entries: (1..)
                    .zip(keys)
                    .map(|(line, key)| Entry {
                        key,
                        line,
                        value: Value::Table(Table {
                            line,
                            entries: Vec::new(),
                        }),
                    })
                    .collect(),
            })),
            Err(why) => Err(NoDocument { line: 1, why }),
        };
        self.with_document(bytes, at, document)
    }
}

impl MemoryProjects {
    /// Returns the form with `table` as the table that the file of `bytes`
    /// holds at the keys `at`, as [`Projects::table`] answers: a table that
    /// the test gave nothing for stands nowhere.
    #[must_use]
    pub fn with_table(mut self, bytes: &[u8], at: &[&str], table: Tool) -> Self {
        let at = at.iter().map(|key| (*key).to_owned()).collect();
        self.tables
            .entry(ContentId::of(bytes))
            .or_default()
            .insert(at, table);
        self
    }
}

impl MemoryProjects {
    /// Returns the form with `paths` as the keys beneath the table that the
    /// file of `bytes` holds at the keys `at`, in the order in which the
    /// file writes them, as [`Projects::paths`] answers; where the test
    /// gives none, they are those of the table that it gave, in the order of
    /// the names.
    #[must_use]
    pub fn with_paths(mut self, bytes: &[u8], at: &[&str], paths: &[&str]) -> Self {
        let at = at.iter().map(|key| (*key).to_owned()).collect();
        let paths = paths.iter().map(|path| (*path).to_owned()).collect();
        self.paths
            .entry(ContentId::of(bytes))
            .or_default()
            .insert(at, paths);
        self
    }
}

impl Projects for MemoryProjects {
    fn reading(&self, _: &str, file: &[u8], _: &[String], _: &[Beside]) -> Reading {
        if let Err(refused) = std::str::from_utf8(file) {
            return Reading::Invalid(format!(
                "the file is not UTF-8 from its byte at offset {}",
                refused.valid_up_to()
            ));
        }
        self.given
            .get(&ContentId::of(file))
            .cloned()
            .unwrap_or(Reading::Nothing)
    }

    fn document(&self, file: &[u8], at: &[&str]) -> Result<Option<Table>, NoDocument> {
        if let Err(refused) = std::str::from_utf8(file) {
            return Err(NoDocument {
                line: 1,
                why: format!(
                    "the file is not UTF-8 from its byte at offset {}",
                    refused.valid_up_to()
                ),
            });
        }
        let at: Vec<String> = at.iter().map(|key| (*key).to_owned()).collect();
        self.documents
            .get(&ContentId::of(file))
            .and_then(|tables| tables.get(&at))
            .cloned()
            .unwrap_or(Ok(None))
    }

    fn table(&self, file: &[u8], at: &[&str]) -> Result<Option<Tool>, String> {
        if let Err(refused) = std::str::from_utf8(file) {
            return Err(format!(
                "the file is not UTF-8 from its byte at offset {}",
                refused.valid_up_to()
            ));
        }
        let at: Vec<String> = at.iter().map(|key| (*key).to_owned()).collect();
        Ok(self
            .tables
            .get(&ContentId::of(file))
            .and_then(|tables| tables.get(&at))
            .cloned())
    }

    fn paths(&self, file: &[u8], at: &[&str]) -> Result<Option<Vec<String>>, String> {
        let table = self.table(file, at)?;
        let at: Vec<String> = at.iter().map(|key| (*key).to_owned()).collect();
        let given = self
            .paths
            .get(&ContentId::of(file))
            .and_then(|tables| tables.get(&at));
        Ok(table.map(|table| given.cloned().unwrap_or_else(|| named_paths(&table))))
    }

    fn reader(&self) -> u32 {
        self.reader
    }
}
