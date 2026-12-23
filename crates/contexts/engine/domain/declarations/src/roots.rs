// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots that a configuration gives in its key `roots`, read alone, so that each command that builds a graph reads them and no fault of a rule refuses them (1.16 of `docs/spec/graph.md`, section 3 of `docs/spec/documents.md`).

use crate::document::{Table, Value};
use crate::fault::Reason;
use crate::why::Why;

/// The key of the configuration's top that gives the codebase's roots.
pub const ROOTS: &str = "roots";

/// What `roots` holds, as a fault of a value of another shape says it.
const WANTS: &str = "an array of folders, each by its path from the top";

/// The roots that a configuration gives: each folder by its path from the
/// codebase's top, as the profile writes it, `.` for the top, with the
/// line that writes it, in the order given; a folder given twice stands
/// twice, and is one root (1.20 of `docs/spec/graph.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Roots {
    /// The line of the key.
    pub line: u32,
    /// Each folder, with its line, in the order given.
    pub folders: Vec<(u32, String)>,
}

impl Roots {
    /// Returns the folders, in the order given.
    #[must_use]
    pub fn folders(&self) -> Vec<String> {
        self.folders
            .iter()
            .map(|(_, folder)| folder.clone())
            .collect()
    }
}

/// Why the roots that a configuration gives are refused, at the line of
/// the fault: what the file holds, and what to write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unrooted {
    /// The line at which the fault stands, from 1.
    pub line: u32,
    /// Why, in words that quote the file's text.
    pub why: Why,
}

impl Unrooted {
    /// Returns the fault of `folder`, given at `line`, under which the tree
    /// holds nothing: it is no folder of the tree.
    #[must_use]
    pub fn no_folder(line: u32, folder: &str) -> Self {
        let why = holds(folder).then(
            "`, which is no folder of the codebase's tree. Write the path of a folder that the tree holds, from its top.",
        );
        Self { line, why }
    }

    /// Returns the fault of `folder`, given at `line`, under which no file
    /// of the codebase stands, so that the codebase has no roots and is not
    /// read (1.19 of `docs/spec/graph.md`).
    #[must_use]
    pub fn no_file(line: u32, folder: &str) -> Self {
        let why = holds(folder).then(
            "`, under which no file of the codebase stands, so the codebase has no roots and is not read. Write a folder that holds a file that ends in `.py`, or take it out.",
        );
        Self { line, why }
    }
}

/// Returns the words that open a fault of the text `text` of `roots`.
fn holds(text: &str) -> Why {
    Why::words("`roots` holds `").quoting(text)
}

/// Returns the roots that `document`, a configuration's top, gives in its
/// key `roots`, read alone; none where it states none. Every other key is
/// passed over, so that a fault of a rule never refuses them.
///
/// # Errors
///
/// The fault on the first line that holds one, the first found on a line:
/// `roots` holds no array, an empty one, an item that is no text or an
/// empty text, or a text that is no folder's path from the top as the
/// profile writes one: its parts joined by `/`, none of them empty, `.` or
/// `..`, or `.` for the top itself.
///
/// # Examples
///
/// ```
/// use ordy_declarations::{Entry, Table, Value, roots};
///
/// let folders = [".", "src"].map(|folder| (2, Value::Text(folder.to_owned())));
/// let entry = Entry { key: "roots".to_owned(), line: 2, value: Value::List(folders.to_vec()) };
/// let document = Table { line: 1, entries: vec![entry] };
///
/// let given = roots(&document).unwrap().unwrap();
///
/// assert_eq!(given.folders(), [".", "src"]);
/// ```
pub fn roots(document: &Table) -> Result<Option<Roots>, Unrooted> {
    let Some(entry) = document.entry(ROOTS) else {
        return Ok(None);
    };
    let at = |line: u32, why: Why| Unrooted { line, why };
    let shape = |line: u32, value: &Value| {
        let holds = value.shape();
        let reason = Reason::Shape {
            key: ROOTS.to_owned(),
            wants: WANTS,
            holds,
        };
        at(line, Why::from(reason))
    };
    let empty = |line: u32| {
        let reason = Reason::Empty {
            key: ROOTS.to_owned(),
        };
        at(line, Why::from(reason))
    };
    let Value::List(items) = &entry.value else {
        return Err(shape(entry.line, &entry.value));
    };
    if items.is_empty() {
        return Err(empty(entry.line));
    }
    let mut faults: Vec<Unrooted> = Vec::new();
    let mut folders = Vec::new();
    for (line, item) in items {
        match item {
            Value::Text(text) if text.is_empty() => faults.push(at(
                *line,
                Why::words(
                    "`roots` holds an empty text, which names no folder. Write the folder's path from the codebase's top, `.` for the top itself.",
                ),
            )),
            Value::Text(text) => match folder(text) {
                Ok(folder) => folders.push((*line, folder)),
                Err(why) => faults.push(at(*line, why)),
            },
            Value::Whole(_)
            | Value::Boolean(_)
            | Value::List(_)
            | Value::Table(_)
            | Value::Other(_) => faults.push(shape(*line, item)),
        }
    }
    let first = faults.into_iter().reduce(|first, fault| {
        if fault.line < first.line {
            fault
        } else {
            first
        }
    });
    match first {
        Some(fault) => Err(fault),
        None => Ok(Some(Roots {
            line: entry.line,
            folders,
        })),
    }
}

/// Returns `text` as a folder's path from the codebase's top, as the
/// profile writes one.
///
/// # Errors
///
/// Why it is none: a path from the system's top, one that climbs above
/// the codebase's top, or one that the profile writes otherwise.
fn folder(text: &str) -> Result<String, Why> {
    if text.starts_with('/') {
        return Err(holds(text).then(
            "`, a path from the system's top. Write the folder's path from the codebase's top, `.` for the top itself.",
        ));
    }
    let mut parts: Vec<&str> = Vec::new();
    for part in text.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err(holds(text).then(
                        "`, which climbs above the codebase's top. Write a folder of the codebase, by its path from the top.",
                    ));
                }
            }
            part => parts.push(part),
        }
    }
    let written = if parts.is_empty() {
        ".".to_owned()
    } else {
        parts.join("/")
    };
    if written == text {
        Ok(written)
    } else {
        Err(holds(text)
            .then("`, a folder that the profile writes `")
            .quoting(&written)
            .then("`. Write it so."))
    }
}
