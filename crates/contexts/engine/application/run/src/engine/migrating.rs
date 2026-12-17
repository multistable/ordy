// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a migration writes at the top of a tree and beneath it: each file's whole text, made, or following a configuration at the top that declares nothing; refused where a configuration declares something, or where a file stands at a path at which one is made (`docs/spec/migrate.md`).

use std::collections::BTreeSet;

use compat::Migration;
use declarations::Table;
use ports::{Projects, ReadThrough, Tree, TreeError, TreePath};

use crate::compatible::Unchecked;
use crate::migrated::{How, Text, Unmigrated};
use crate::question::unanswered;

/// The configuration's own file.
const OWN: &str = "ordy.toml";

/// The project's file that may hold the configuration as a table.
const PROJECT: &str = "pyproject.toml";

/// The keys of the table of `pyproject.toml` that holds the configuration.
const TABLE: [&str; 2] = ["tool", "ordy"];

/// The keys of a configuration that declare nothing: no rule, unit,
/// template, exception or accept.
const SAYING_NOTHING: [&str; 3] = ["format_version", "decline", "impact"];

/// The configuration at the top: its file, its bytes, and the keys of the
/// table that holds it.
struct Top {
    /// The file, by its path from the top.
    file: &'static str,
    /// Its bytes.
    bytes: Vec<u8>,
    /// The keys that lead to the configuration's table: none for its own
    /// file.
    at: &'static [&'static str],
}

/// Returns the bytes of the file at `path` of `tree`, the tree at
/// `folder`, none where no file stands there.
///
/// # Errors
///
/// The refusal of the folder, where the file cannot be read.
fn bytes(tree: &impl Tree, folder: &str, path: &TreePath) -> Result<Option<Vec<u8>>, Unmigrated> {
    match tree.bytes(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(TreeError::NoSuchFile { .. } | TreeError::NotAFile { .. }) => Ok(None),
        Err(refused) => Err(Unchecked::Unanswered(unanswered(folder, refused)).into()),
    }
}

/// Returns the bytes of the file `name` at the top of `tree`, as [`bytes`]
/// does.
///
/// # Errors
///
/// Those of [`bytes`].
fn at_top(tree: &impl Tree, folder: &str, name: &str) -> Result<Option<Vec<u8>>, Unmigrated> {
    match TreePath::new(name.as_bytes()) {
        Ok(path) => bytes(tree, folder, &path),
        Err(_) => Ok(None),
    }
}

/// Returns the table at `at` of the file `file`, whose bytes are `bytes`,
/// as `projects` reads it: none where it holds none there.
///
/// # Errors
///
/// [`Unmigrated::Invalid`], where the file does not read as TOML.
fn document(
    projects: &impl Projects,
    (file, bytes): (&str, &[u8]),
    at: &[&str],
) -> Result<Option<Table>, Unmigrated> {
    projects
        .document(bytes, at)
        .map_err(|fault| Unmigrated::Invalid {
            file: file.to_owned(),
            line: fault.line,
            why: fault.why,
        })
}

/// Returns the first key of `table`, the configuration of `file`, in the
/// file's order, that declares something: one not in `nothing`.
fn declaring(file: &str, table: &Table, nothing: &[&str]) -> Result<(), Unmigrated> {
    match table
        .entries
        .iter()
        .find(|entry| !nothing.contains(&entry.key.as_str()))
    {
        Some(entry) => Err(Unmigrated::AlreadyDeclared {
            file: file.to_owned(),
            line: entry.line,
            key: entry.key.clone(),
        }),
        None => Ok(()),
    }
}

/// Returns the configuration at the top of `tree`, where one stands and
/// declares nothing.
///
/// # Errors
///
/// [`Unmigrated::Invalid`], where it does not read as TOML;
/// [`Unmigrated::TwoConfigurations`], where both stand, `folder` naming
/// the folder asked of; [`Unmigrated::AlreadyDeclared`], with its first
/// key that declares something.
fn top(
    tree: &impl Tree,
    projects: &impl Projects,
    folder: &str,
) -> Result<Option<Top>, Unmigrated> {
    let own = at_top(tree, folder, OWN)?
        .map(|bytes| {
            Ok::<_, Unmigrated>((
                document(projects, (OWN, &bytes), &[])?.unwrap_or_default(),
                bytes,
            ))
        })
        .transpose()?;
    let project = at_top(tree, folder, PROJECT)?
        .map(|bytes| {
            Ok::<_, Unmigrated>(
                document(projects, (PROJECT, &bytes), &TABLE)?.map(|table| (table, bytes)),
            )
        })
        .transpose()?
        .flatten();
    let (file, at, (table, bytes)) = match (own, project) {
        (Some(_), Some(_)) => {
            return Err(Unmigrated::TwoConfigurations {
                folder: folder.to_owned(),
            });
        }
        (Some(own), None) => (OWN, &[][..], own),
        (None, Some(project)) => (PROJECT, &TABLE[..], project),
        (None, None) => return Ok(None),
    };
    declaring(file, &table, &SAYING_NOTHING)?;
    Ok(Some(Top { file, bytes, at }))
}

/// Holds that no local file of `tree`, which `through` reads through its
/// links, declares anything, and that none stands where `migration` makes
/// one.
///
/// # Errors
///
/// [`Unmigrated::OutputExists`], with the first, in the order of the
/// paths, that stands where one is made; [`Unmigrated::AlreadyDeclared`],
/// with the first that declares something; [`Unmigrated::Invalid`], with
/// the first that does not read as TOML; and the refusal of the folder
/// `folder`, where one cannot be read.
fn locals(
    (tree, through): (&impl Tree, &ReadThrough<'_>),
    projects: &impl Projects,
    (folder, migration): (&str, &Migration),
) -> Result<(), Unmigrated> {
    let made: BTreeSet<&str> = migration
        .files
        .iter()
        .map(|written| written.file.as_str())
        .collect();
    for standing in crate::build::standing(through) {
        let Some(path) = standing.path.text() else {
            continue;
        };
        if path.rsplit_once('/').is_none_or(|(_, name)| name != OWN) {
            continue;
        }
        if made.contains(path) {
            return Err(Unmigrated::OutputExists {
                file: path.to_owned(),
            });
        }
        let Some(bytes) = bytes(tree, folder, standing.bytes_of)? else {
            continue;
        };
        let table = document(projects, (path, &bytes), &[])?.unwrap_or_default();
        declaring(path, &table, &["format_version"])?;
    }
    Ok(())
}

/// Returns each file that `migration` writes in `tree`, which `through`
/// reads through its links, with its whole text: a local file made, and the
/// configuration at the top made, or following what it held where it
/// stood and declared nothing, under its table's keys.
///
/// # Errors
///
/// Those of [`top`] and [`locals`], in this order, `folder` naming the
/// folder asked of; and [`Unmigrated::Unwritten`], where `projects` writes
/// no TOML, or a value is none that TOML writes.
pub(super) fn texts(
    (tree, through): (&impl Tree, &ReadThrough<'_>),
    projects: &impl Projects,
    folder: &str,
    migration: &Migration,
) -> Result<Vec<Text>, Unmigrated> {
    let top = top(tree, projects, folder)?;
    locals((tree, through), projects, (folder, migration))?;
    let mut texts = Vec::new();
    for written in &migration.files {
        let at_top = written.file == OWN;
        let stood = top.as_ref().filter(|_| at_top);
        let (file, at) = stood.map_or((written.file.as_str(), &[][..]), |top| (top.file, top.at));
        let unwritten = |why: String| Unmigrated::Unwritten {
            file: file.to_owned(),
            why,
        };
        let text = projects
            .written(&written.document, at)
            .map_err(unwritten)?
            .ok_or_else(|| unwritten("the reader of projects' files writes no TOML".to_owned()))?;
        let (how, text) = match stood {
            None => (How::Created, text),
            Some(top) => {
                let held = String::from_utf8_lossy(&top.bytes);
                let parted = if held.is_empty() || held.ends_with("\n\n") {
                    ""
                } else if held.ends_with('\n') {
                    "\n"
                } else {
                    "\n\n"
                };
                let text = format!("{held}{parted}{text}");
                document(projects, (file, text.as_bytes()), at)?;
                (How::Appended, text)
            }
        };
        texts.push(Text {
            file: file.to_owned(),
            how,
            text,
        });
    }
    Ok(texts)
}

#[cfg(test)]
mod tests;
