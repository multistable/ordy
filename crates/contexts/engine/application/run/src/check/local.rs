// SPDX-License-Identifier: MIT OR Apache-2.0
//! The local files of a check, found on the walk of the head's tree among the files that the codebase's reading may read, none in an environment: each `ordy.toml` in a folder beneath the top, read through its links as the top's is, and each `[tool.ordy]` of a `pyproject.toml` beneath the top, which is not read and is told (section 8 of `docs/spec/documents.md`, 15.1 of `docs/spec/rules.md`).

use declarations::{Local, Reason, Table as Document, read_local};
use graph::Selector;
use ports::{Projects, ReadThrough, Tree, TreeError};
use rules::Place;

use super::answer::{Misdeclared, Unjudged, Wrong};
use crate::Because;

/// The name of a local file.
const OWN: &str = "ordy.toml";

/// The name of the project's file, whose `[tool.ordy]` beneath the top is
/// not read.
const PROJECT: &str = "pyproject.toml";

/// The keys of the table of `pyproject.toml` that would hold a
/// configuration.
const TABLE: [&str; 2] = ["tool", "ordy"];

/// The local files and their findings: what each declares, in the order of
/// their paths, each file's document by its path, which a rule change
/// compares (3.12 of `docs/spec/check.md`), and a finding of each
/// `[tool.ordy]` beneath the top.
pub(crate) type Locals = (Vec<Local>, Vec<(String, Document)>, Vec<Misdeclared>);

/// Returns the local files of `tree`, which `through` reads through its
/// links, each read by `projects`, with its document, in the order of their paths, among the
/// files that the codebase's reading may read, so none in an environment
/// (1.80 of `docs/spec/graph.md`): every `ordy.toml` beneath the top, read
/// as a local file; and a finding,
/// `beneath_the_top`, of each `pyproject.toml` beneath the top that holds a
/// `[tool.ordy]`, which is not read. A `pyproject.toml` that does not read
/// as TOML is no configuration's, and is passed over.
///
/// # Errors
///
/// `refused` of the tree's refusal, where a file cannot be read;
/// [`Unjudged::InvalidConfiguration`], where a local file does not read as
/// TOML, or holds a fault of its text; [`Unjudged::UnknownKey`], where it
/// holds a key that its table does not: the first local file, in the order
/// of their paths, that holds one.
pub(crate) fn locals(
    (tree, through): (&impl Tree, &ReadThrough<'_>),
    projects: &impl Projects,
    refused: &impl Fn(TreeError) -> Unjudged,
) -> Result<Locals, Unjudged> {
    let mut locals = Vec::new();
    let mut documents = Vec::new();
    let mut found = Vec::new();
    for file in crate::build::standing(through) {
        let Some(path) = file.path.text() else {
            continue;
        };
        let Some((folder, name)) = path.rsplit_once('/') else {
            continue;
        };
        if name != OWN && name != PROJECT {
            continue;
        }
        let bytes = tree.bytes(file.bytes_of).map_err(refused)?;
        if name == PROJECT {
            if let Ok(Some(table)) = projects.document(&bytes, &TABLE) {
                found.push(beneath(folder, path, table.line));
            }
            continue;
        }
        let document = projects
            .document(&bytes, &[])
            .map_err(|fault| Unjudged::InvalidConfiguration {
                file: path.to_owned(),
                line: Some(fault.line),
                why: Because::of(fault.why),
            })?
            .unwrap_or_default();
        locals.push(read(&document, path)?);
        documents.push((path.to_owned(), document));
    }
    Ok((locals, documents, found))
}

/// Returns what `document`, the local file at `path`, declares.
///
/// # Errors
///
/// [`Unjudged::UnknownKey`] of its first unknown key, else
/// [`Unjudged::InvalidConfiguration`] of the fault on its first line that
/// holds one.
pub(crate) fn read(document: &Document, path: &str) -> Result<Local, Unjudged> {
    read_local(document, path).map_err(|fault| {
        if let Reason::UnknownKey {
            path: key, nearest, ..
        } = &fault.reason
        {
            return Unjudged::UnknownKey {
                file: path.to_owned(),
                key: key.clone(),
                nearest: nearest.clone(),
                line: fault.line,
            };
        }
        Unjudged::InvalidConfiguration {
            file: path.to_owned(),
            line: Some(fault.line),
            why: Because::of(fault.reason),
        }
    })
}

/// Returns the finding of the `[tool.ordy]` at `line` of the
/// `pyproject.toml` at `path`, in `folder`, beneath the top.
fn beneath(folder: &str, path: &str, line: u32) -> Misdeclared {
    Misdeclared {
        code: Selector::written_path(folder),
        place: Place {
            file: path.to_owned(),
            line,
        },
        what: Wrong::BeneathTheTop(Selector::written_path(path)),
        related: Vec::new(),
    }
}
