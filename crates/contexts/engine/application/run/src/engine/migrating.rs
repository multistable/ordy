// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a migration writes at the top of a tree and beneath it: each file's whole text, made, or following a configuration at the top that declares nothing; refused where a configuration declares something, where a file stands at a path at which one is made, and where a check would not read what is written (`docs/spec/migrate.md`).

use std::collections::BTreeSet;

use compat::Migration;
use declarations::Table;
use ports::{Entry, Projects, ReadThrough, Stands, Tree, TreeError, TreePath};

use super::judging::policed;
use crate::Because;
use crate::check::{self, Unjudged};
use crate::migrated::{How, Text, Unmigrated};
use crate::resolve::{self, Side};

/// The configuration's own file.
const OWN: &str = "ordy.toml";

/// The project's file that may hold the configuration as a table.
const PROJECT: &str = "pyproject.toml";

/// The keys of the table of `pyproject.toml` that holds the configuration.
const TABLE: [&str; 2] = ["tool", "ordy"];

/// The keys of a configuration that declare nothing: no rule, unit,
/// template, exception or accept.
const SAYING_NOTHING: [&str; 3] = ["format_version", "decline", "impact"];

/// A tree with its entries and the reading of it through its links.
type Listed<'a, T> = (&'a T, (&'a [Entry], &'a ReadThrough<'a>));

/// The configuration at the top: its file, its text, and the keys of the
/// table that holds it.
struct Top {
    /// The file, by its path from the top.
    file: &'static str,
    /// Its text.
    text: String,
    /// The keys that lead to the configuration's table: none for its own
    /// file.
    at: &'static [&'static str],
}

/// Returns the table at `at` of the file `file`, whose bytes are `bytes`,
/// as `projects` reads it: none where it holds none there.
///
/// # Errors
///
/// [`Unjudged::InvalidConfiguration`], where the file does not read as
/// TOML.
fn document(
    projects: &impl Projects,
    (file, bytes): (&str, &[u8]),
    at: &[&str],
) -> Result<Option<Table>, Unjudged> {
    projects
        .document(bytes, at)
        .map_err(|fault| Unjudged::InvalidConfiguration {
            file: file.to_owned(),
            line: Some(fault.line),
            why: Because::of(fault.why),
        })
}

/// Holds that `table`, the configuration of `file`, holds no key that
/// declares something: none but those in `nothing`.
///
/// # Errors
///
/// [`Unmigrated::AlreadyDeclared`], with the first that does, in the file's
/// order.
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

/// Returns the configuration at the top of `tree`, which holds `standing`,
/// where one stands and declares nothing.
///
/// # Errors
///
/// [`Unjudged::InvalidConfiguration`], where it does not read as TOML;
/// [`Unjudged::TwoConfigurations`], where both stand, `folder` naming the
/// folder asked of; [`Unmigrated::AlreadyDeclared`], with its first key
/// that declares something; and [`Unmigrated::OutputExists`], where it is
/// read through a link, over which nothing is written.
fn top(
    tree: &impl Tree,
    projects: &impl Projects,
    (own, project): &check::Standing,
    folder: &str,
) -> Result<Option<Top>, Unmigrated> {
    let own = own
        .as_ref()
        .map(|bytes| {
            document(projects, (OWN, bytes), &[]).map(|table| (table.unwrap_or_default(), bytes))
        })
        .transpose()?;
    let project = project
        .as_ref()
        .map(|bytes| {
            document(projects, (PROJECT, bytes), &TABLE).map(|table| table.map(|it| (it, bytes)))
        })
        .transpose()?
        .flatten();
    let (file, at, (table, bytes)) = match (own, project) {
        (Some(_), Some(_)) => {
            return Err(Unjudged::TwoConfigurations {
                folder: folder.to_owned(),
            }
            .into());
        }
        (Some(own), None) => (OWN, &[][..], own),
        (None, Some(project)) => (PROJECT, &TABLE[..], project),
        (None, None) => return Ok(None),
    };
    declaring(file, &table, &SAYING_NOTHING)?;
    let own_place = TreePath::new(file.as_bytes()).is_ok_and(|path| tree.bytes(&path).is_ok());
    if !own_place {
        return Err(Unmigrated::OutputExists {
            file: file.to_owned(),
        });
    }
    let text = String::from_utf8_lossy(bytes).into_owned();
    Ok(Some(Top { file, text, at }))
}

/// Holds that no local file of `tree`, which `through` reads through its
/// links, declares anything, and that none stands where `migration` makes
/// one.
///
/// # Errors
///
/// [`Unmigrated::OutputExists`], with the first, in the order of the
/// paths, that stands where one is made; [`Unmigrated::AlreadyDeclared`],
/// with the first that declares something; the refusal of a check that
/// reads the first that does not read; and `refused` of the tree's, where
/// one cannot be read.
fn locals(
    (tree, through): (&impl Tree, &ReadThrough<'_>),
    projects: &impl Projects,
    migration: &Migration,
    refused: &impl Fn(TreeError) -> Unjudged,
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
        let bytes = tree.bytes(standing.bytes_of).map_err(refused)?;
        let table = document(projects, (path, &bytes), &[])?.unwrap_or_default();
        declaring(path, &table, &["format_version"])?;
        check::local(&table, path)?;
    }
    Ok(())
}

/// Returns why no check would read the file `file` that the migration makes
/// in `tree`, whose entries are `entries`: a rule by which git ignores it,
/// so that the tree's listing leaves it out, or a link that leads to its
/// folder, beneath which it would stand at two paths; none where one would
/// read it.
///
/// # Errors
///
/// `refused` of the tree's refusal, where a file of rules cannot be read.
fn unseen(
    (tree, entries): (&impl Tree, &[Entry]),
    file: &str,
    refused: &impl Fn(TreeError) -> Unjudged,
) -> Result<Option<String>, Unjudged> {
    let Ok(path) = TreePath::new(file.as_bytes()) else {
        return Ok(None);
    };
    if let Some(rule) = tree.ignored(&path).map_err(refused)? {
        let (file, line) = (rule.file, rule.line);
        return Ok(Some(format!(
            "git ignores it, by line {line} of `{file}`, so that no check reads it"
        )));
    }
    let linked = entries.iter().find_map(|entry| {
        let link = entry.path.text()?;
        let beneath = file.strip_prefix(link)?.starts_with('/');
        (beneath && matches!(entry.stands, Stands::Link(_))).then_some(link)
    });
    Ok(linked.map(|link| {
        format!("`{link}` is a link, and a check would read the file where the link leads too")
    }))
}

/// Holds that a check reads `texts`, the migration's, over `standing`, what
/// the top holds.
///
/// # Errors
///
/// The refusal of a check that reads them, in the folder `folder`: of the
/// configuration at the top, and then of the first local file that does not
/// read.
fn read(
    projects: &impl Projects,
    folder: &str,
    (own, project): check::Standing,
    texts: &[Text],
) -> Result<(), Unjudged> {
    let planned = |file: &str| {
        let text = texts.iter().find(|text| text.file == file)?;
        Some(text.text.clone().into_bytes())
    };
    let standing = (planned(OWN).or(own), planned(PROJECT).or(project));
    let configuration = check::held(projects, standing, folder)?;
    policed(folder, configuration.as_ref())?;
    for text in texts {
        if text.file == OWN || text.file == PROJECT {
            continue;
        }
        let table = document(projects, (&text.file, text.text.as_bytes()), &[])?;
        check::local(&table.unwrap_or_default(), &text.file)?;
    }
    Ok(())
}

/// Returns each file that `migration` writes in `tree`, which `through`
/// reads through its links and whose entries are `entries`, with its whole
/// text: a local file made, and the configuration at the top made, or
/// following what it held where it stood and declared nothing, under its
/// table's keys.
///
/// # Errors
///
/// Those of [`check::standing`], [`top`] and [`locals`], in this order,
/// `folder` naming the folder asked of; [`Unmigrated::Unwritten`], where
/// `projects` writes no TOML, a value is none that TOML writes, or no check
/// would read a file that is made, as [`unseen`] says; and those of
/// [`read`].
pub(super) fn texts(
    (tree, (entries, through)): Listed<'_, impl Tree>,
    projects: &impl Projects,
    folder: &str,
    migration: &Migration,
) -> Result<Vec<Text>, Unmigrated> {
    let refused = |error| -> Unjudged { resolve::refused(folder, Side::Head)(error).into() };
    let standing = check::standing((tree, through), &refused)?;
    let top = top(tree, projects, &standing, folder)?;
    locals((tree, through), projects, migration, &refused)?;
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
            None => {
                if let Some(why) = unseen((tree, entries), file, &refused)? {
                    return Err(unwritten(why));
                }
                (How::Created, text)
            }
            Some(Top { text: held, .. }) => {
                let parted = if held.is_empty() || held.ends_with("\n\n") {
                    ""
                } else if held.ends_with('\n') {
                    "\n"
                } else {
                    "\n\n"
                };
                (How::Appended, format!("{held}{parted}{text}"))
            }
        };
        texts.push(Text {
            file: file.to_owned(),
            how,
            text,
        });
    }
    read(projects, folder, standing, &texts)?;
    Ok(texts)
}

#[cfg(test)]
mod tests;
