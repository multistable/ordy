// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a migration or a draft writes at the top of a tree and beneath it: each file's whole text, made, or following a configuration at the top that declares nothing; refused where a configuration declares something, where a file stands at a path at which one is made, where a check would refuse what is written, and where git ignores it or a link leads to it (`docs/spec/migrate.md` and section 4 of `docs/spec/init.md`).

mod drafting;

use std::collections::BTreeSet;

use compat::Migration;
use declarations::Table;
use graph::{Graph, Head};
use ports::{Entry, Lists, Projects, ReadThrough, Stands, Tree, TreeError, TreePath};

use super::judging::{matched, policed};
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
const SAYING_NOTHING: [&str; 4] = ["format_version", "decline", "impact", "roots"];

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

/// What stands at the top of a tree, where neither it nor any local file
/// declares anything.
struct Stood {
    /// What the top holds.
    standing: check::Standing,
    /// The configuration there, where one stands.
    top: Option<Top>,
}

/// Holds that no local file of `tree`, which `through` reads through its
/// links, declares anything, and that none stands at a path of `made`,
/// where one is made.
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
    made: &BTreeSet<&str>,
    refused: &impl Fn(TreeError) -> Unjudged,
) -> Result<(), Unmigrated> {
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

/// Returns why the file `file` is not written in `tree`, whose entries are
/// `entries`, whether or not it stands: a rule by which git ignores it, where
/// the tree does not list it, as it lists a file that git tracks whatever a
/// rule says; or a link that leads to its folder, beneath which a check would
/// read it at two paths; none where nothing speaks against it.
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
    let listed = entries.iter().any(|entry| entry.path == path);
    if !listed && let Some(rule) = tree.ignored(&path).map_err(refused)? {
        let (file, line) = (rule.file, rule.line);
        return Ok(Some(format!(
            "git ignores it, by line {line} of `{file}`, so that no commit carries the rules"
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

/// Holds that a check reads `texts`, those to write, over `standing`, what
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
    check::held(projects, standing, folder)?;
    for text in texts {
        if text.file == OWN || text.file == PROJECT {
            continue;
        }
        let table = document(projects, (&text.file, text.text.as_bytes()), &[])?;
        check::local(&table.unwrap_or_default(), &text.file)?;
    }
    Ok(())
}

/// Returns what stands at the top of `tree`, which `through` reads through
/// its links, where it declares nothing, no local file does, and none
/// stands at a path of `made`.
///
/// # Errors
///
/// Those of [`check::standing`], [`top`] and [`locals`], in this order,
/// `folder` naming the folder asked of.
fn stood(
    (tree, through): (&impl Tree, &ReadThrough<'_>),
    projects: &impl Projects,
    folder: &str,
    made: &BTreeSet<&str>,
) -> Result<Stood, Unmigrated> {
    let refused = |error| -> Unjudged { resolve::refused(folder, Side::Head)(error).into() };
    let standing = check::standing((tree, through), &refused)?;
    let top = top(tree, projects, &standing, folder)?;
    locals((tree, through), projects, made, &refused)?;
    Ok(Stood { standing, top })
}

/// Holds that a check takes the policy of the configuration that stands at
/// the top, as `stood` says, on `head`, the graph of the tree: it holds
/// every file of the tree, with its kind, whichever of them were read.
///
/// # Errors
///
/// Those of [`check::held`], of [`policed`] and of [`matched`], `folder`
/// naming the folder asked of.
fn settled(
    projects: &impl Projects,
    stood: &Stood,
    (folder, head): (&str, &Graph<'_, Head>),
) -> Result<(), Unjudged> {
    let read = check::held(projects, stood.standing.clone(), folder)?;
    policed(folder, read.as_ref())?.map_or(Ok(()), |policy| matched(&policy, head))
}

/// Returns each of `files`, its path from the top and its document, with
/// its whole text: a local file made, and the configuration at the top
/// made, or following what it held where it stood, as `stood` says, under
/// its table's keys; in `tree`, whose entries are `entries`, with their
/// lists as `lists` says.
///
/// # Errors
///
/// [`Unmigrated::Unwritten`], where `projects` writes no TOML, a value is
/// none that TOML writes, or a file is one that [`unseen`] speaks
/// against; and those of [`read`], `folder` naming the folder asked
/// of.
fn followed(
    (tree, entries): (&impl Tree, &[Entry]),
    projects: &impl Projects,
    folder: &str,
    stood: Stood,
    (files, lists): (&[(&str, &Table)], Lists),
) -> Result<Vec<Text>, Unmigrated> {
    let refused = |error| -> Unjudged { resolve::refused(folder, Side::Head)(error).into() };
    let Stood { standing, top } = stood;
    let mut texts = Vec::new();
    for (named, document) in files {
        let at_top = *named == OWN;
        let stood = top.as_ref().filter(|_| at_top);
        let (file, at) = stood.map_or((*named, &[][..]), |top| (top.file, top.at));
        let unwritten = |why: String| Unmigrated::Unwritten {
            file: file.to_owned(),
            why,
        };
        if let Some(why) = unseen((tree, entries), file, &refused)? {
            return Err(unwritten(why));
        }
        let text = projects
            .written(document, at, lists)
            .map_err(unwritten)?
            .ok_or_else(|| unwritten("the reader of projects' files writes no TOML".to_owned()))?;
        let (how, text) = match stood {
            None => (How::Created, text),
            Some(Top { text: held, .. }) => {
                let parted = if held.is_empty() || held.ends_with("\n\n") {
                    ""
                } else if held.ends_with('\n') {
                    "\n"
                } else {
                    "\n\n"
                };
                let text = format!("{held}{parted}{text}");
                (How::Appended { held: held.clone() }, text)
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

/// Returns each file that `migration` writes in `tree`, which `through`
/// reads through its links and whose entries are `entries`, with its whole
/// text, as [`followed`] says; `head` is the tree's graph, and the name of
/// its folder.
///
/// # Errors
///
/// Those of [`stood`], of [`settled`] and of [`followed`], in this order.
pub(super) fn texts(
    (tree, (entries, through)): Listed<'_, impl Tree>,
    projects: &impl Projects,
    (folder, head): (&str, &Graph<'_, Head>),
    migration: &Migration,
) -> Result<Vec<Text>, Unmigrated> {
    let files: Vec<(&str, &Table)> = migration
        .files
        .iter()
        .map(|written| (written.file.as_str(), &written.document))
        .collect();
    let made = files.iter().map(|(file, _)| *file).collect();
    let stood = stood((tree, through), projects, folder, &made)?;
    settled(projects, &stood, (folder, head))?;
    let files = (&files[..], Lists::Inline);
    followed((tree, entries), projects, folder, stood, files)
}

#[cfg(test)]
mod tests;
