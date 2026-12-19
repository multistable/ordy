// SPDX-License-Identifier: MIT OR Apache-2.0
//! The folder before the change: what the base holds of a folder that a
//! generator judges, read alike by the stage `schemas` of `verify` and by
//! `cargo xtask gen`. It is whether the base holds a release (`stands`),
//! the formats whose removal the change declares (`retired`), and the
//! folder as the commit that the change is measured from holds it, copied
//! under the target directory (`copied`). `gen` reads the three through
//! [`against`], so that it judges a schema against the base's, as `verify`
//! does, and never against a committed file that the branch changed itself.

use std::path::{Path, PathBuf};

use crate::base;
use crate::changed::{Change, Changed, HEAD, NO_DEFAULT_BASE, git};
use crate::changelog::form;
use crate::changelog::release::{entry, history};
use crate::context::Context;
use crate::finding::ToolFailure;
use crate::system::System;

/// What is read of the base's folder from git, as a failure of git names it.
const READING: &str = "the base's committed schemas";

/// What is listed from git to learn whether a release was made, as a
/// failure of git names it.
const RELEASES: &str = "what the base holds at `releases`";

/// Names what the base holds at `releases`, as far as the stage asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stands {
    /// What may be a release: a file of that name, or a name under the
    /// folder where an entry lies.
    Release,
    /// Nothing: no file of that name, and no folder.
    Nothing,
    /// A folder whose every name is one that the changelog calls no entry,
    /// since it opens with `.`.
    NoEntry,
}

impl Stands {
    /// Returns the sentence that the note adds where this holds the
    /// comparison back, of the base named `base`; none for what may be a
    /// release.
    pub(crate) fn uncompared(self, base: &str) -> Option<String> {
        let holds = match self {
            Self::Release => return None,
            Self::Nothing => format!("holds nothing at `{}`", entry::FOLDER),
            Self::NoEntry => format!(
                "holds at `{}` only names that open with `.`, none of them a release entry",
                entry::FOLDER
            ),
        };
        Some(format!(
            "It compared no schema with the one before the change: the base `{base}` {holds}, and before the first release no reader of a format exists."
        ))
    }
}

/// Returns what `base`, the base as it is named, holds at `releases` at
/// its tip. The listing is its own: the one name and every name
/// under it, a folder's too, and nothing there is read. A file of that
/// name, which the listing names alone, may be a release; so may a folder
/// that holds a name where an entry lies, by the changelog's own
/// [`history::is_entry`], which is any name directly under it that does
/// not open with `.`, be it a file, a folder or a link.
///
/// # Errors
///
/// Returns a failure of git when it cannot list the base.
pub(crate) fn stands(
    base: &str,
    context: &Context,
    system: &dyn System,
) -> Result<Stands, ToolFailure> {
    let listed = git(
        system,
        &context.root,
        &[
            "ls-tree",
            "-z",
            "-r",
            "-t",
            "--name-only",
            base,
            "--",
            entry::FOLDER,
        ],
        RELEASES,
    )?;
    let names: Vec<&str> = listed
        .stdout
        .split('\0')
        .filter(|name| !name.is_empty())
        .collect();
    if names.is_empty() {
        return Ok(Stands::Nothing);
    }
    let under: Vec<&str> = names
        .into_iter()
        .filter(|name| *name != entry::FOLDER)
        .collect();
    if under.is_empty() || under.iter().any(|path| history::is_entry(path)) {
        Ok(Stands::Release)
    } else {
        Ok(Stands::NoEntry)
    }
}

/// Returns the surfaces that a waiting file which the change adds declares
/// removed, sorted and once: a file of the kind `removed` that breaks, read
/// as the changelog reads it. Each is a format whose loss is no break.
///
/// # Errors
///
/// Returns a failure of git when it cannot list the base.
pub(crate) fn retired(
    paths: &[Changed],
    from: &str,
    context: &Context,
    system: &dyn System,
) -> Result<Vec<String>, ToolFailure> {
    let prefix = format!("{}/", form::FOLDER);
    let waiting: Vec<&str> = paths
        .iter()
        .filter(|changed| !changed.deleted && changed.path.starts_with(&prefix))
        .map(|changed| changed.path.as_str())
        .collect();
    if waiting.is_empty() {
        return Ok(Vec::new());
    }
    let held = base::files(system, &context.root, from, &waiting, READING)?;
    let mut found = Vec::new();
    for path in waiting
        .into_iter()
        .filter(|path| !held.iter().any(|held| held == path))
    {
        let Ok(text) = system.read(&context.root.join(path)) else {
            continue;
        };
        let said = form::read(path, &text).said;
        if said.kind.as_deref() == Some("removed") && said.breaks == Some(true) {
            found.extend(said.surfaces);
        }
    }
    found.sort();
    found.dedup();
    Ok(found)
}

/// Writes, under `scratch`'s folder `base`, the copy of `folder` that
/// `from`, the commit that the change is measured from, holds, every file
/// with the text that git gives, the copy's earlier files cleared first;
/// returns where the copy stands, or none where `from` holds no file in the
/// folder.
///
/// # Errors
///
/// Returns a failure of git when it cannot read the folder, and one of this
/// tool when the copy cannot be written.
pub(crate) fn copied(
    folder: &str,
    from: &str,
    scratch: &Path,
    context: &Context,
    system: &dyn System,
) -> Result<Option<PathBuf>, ToolFailure> {
    let held = base::files(system, &context.root, from, &[folder], READING).and_then(|files| {
        let files: Vec<&str> = files.iter().map(String::as_str).collect();
        base::texts(system, &context.root, from, &files, READING)
    })?;
    if held.is_empty() {
        return Ok(None);
    }
    let shown = folder.trim_end_matches('/');
    let copy = scratch.join("base").join(shown);
    let written = system.remove_folder(&copy).and_then(|()| {
        held.iter()
            .try_for_each(|(path, text)| system.write(&scratch.join("base").join(path), text))
    });
    match written {
        Ok(()) => Ok(Some(copy)),
        Err(why) => Err(ToolFailure::new(
            "xtask",
            &format!(
                "The base's copy of `{shown}` cannot be written to `{}`: {why}",
                copy.display()
            ),
            "Make the target directory writable, and run the command again.",
        )),
    }
}

/// Names what `gen` judges the schemas that a generator states against.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Against {
    /// The base's copy of the generator's folder, with the formats whose
    /// removal the change declares, and the sentence that says which base.
    Base {
        /// Where the copy stands.
        copy: PathBuf,
        /// The formats whose removal the change declares.
        retired: Vec<String>,
        /// The sentence that the generator's note adds.
        said: String,
    },
    /// Nothing, with the sentence that the generator's note adds to say why.
    Nothing(String),
}

/// Returns what `gen` judges the schemas of `folder` against: the folder as
/// the commit that the change is measured from holds it, as the stage
/// `schemas` judges a change, where the change is known, its base holds a
/// release and that commit holds a file in the folder; else nothing, and why.
/// `gen` measures the change against the default base alone, so a base
/// named [`HEAD`] is no base that it found: neither default names a commit,
/// and the branch's own last commit is never judged against.
///
/// # Errors
///
/// Returns a failure of git when it cannot list or read the base, and one of
/// this tool when the copy cannot be written.
pub fn against(
    folder: &str,
    context: &Context,
    system: &dyn System,
) -> Result<Against, ToolFailure> {
    let (base, from, paths) = match context.against() {
        Change::Known { base, .. } if base == HEAD => {
            return Ok(Against::Nothing(format!(
                "It judged no schema, since no base is known: {NO_DEFAULT_BASE}"
            )));
        }
        Change::Known { base, from, paths } => (base, from, paths),
        Change::Unknown(why) => {
            return Ok(Against::Nothing(format!(
                "It judged no schema, since no base is known: {why}"
            )));
        }
    };
    if let Some(why) = stands(base, context, system)?.uncompared(base) {
        return Ok(Against::Nothing(why));
    }
    let retired = retired(paths, from, context, system)?;
    let shown = folder.trim_end_matches('/');
    Ok(
        match copied(folder, from, &context.scratch("gen"), context, system)? {
            Some(copy) => Against::Base {
                copy,
                retired,
                said: format!(
                    "It judged the schemas against those of `{shown}` at `{from}`, where the change parted from the base `{base}`."
                ),
            },
            None => Against::Nothing(format!(
                "It judged no schema: `{from}`, where the change parted from the base `{base}`, holds no file under `{shown}`."
            )),
        },
    )
}
