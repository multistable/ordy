// SPDX-License-Identifier: MIT OR Apache-2.0
//! The folder before the change: what the base holds of a folder that a
//! generator judges, read alike by the stage `schemas` of `verify` and by
//! `cargo xtask gen`. It is whether the base holds a release (`stands`),
//! the formats whose removal the change declares (`retired`), the formats
//! that the newest release publishes (`held`), and the folder as the commit
//! that the change is measured from holds it, copied under the target
//! directory with each schema of a format so published (`copied`). `gen`
//! reads them through [`against`], so that it judges a schema against the
//! base's, as `verify` does, and never against a committed file that the
//! branch changed itself.
//!
//! A format is held from the release that publishes it: until then no
//! reader of it exists, as before the first release none of any format
//! does, and its schema may change in any way. The newest release is that
//! of the newest entry under `releases/`, and what it publishes is the
//! format that each schema of the folder states, as its tag holds it. Where
//! what it publishes is not known, every schema of the base is held: where
//! the tree holds no release entry, and where the newest entry's tag does
//! not stand in the clone at a commit that holds the entry, as between the
//! landing of a release's entry and its tag, made last, or in a clone that
//! lacks the newer tags. The stage `released` judges the goldens against
//! the newest entry whose tag stands, which only loosens what it judges;
//! here that would free what the release that comes next publishes.

use std::path::{Path, PathBuf};

use crate::base;
use crate::changed::{Change, Changed, HEAD, NO_DEFAULT_BASE, git};
use crate::changelog::form;
use crate::changelog::release::{entry, held as entries, history};
use crate::context::Context;
use crate::finding::ToolFailure;
use crate::system::System;

/// What is read of the base's folder from git, as a failure of git names it.
const READING: &str = "the base's committed schemas";

/// What is listed from git to learn whether a release was made, as a
/// failure of git names it.
const RELEASES: &str = "what the base holds at `releases`";

/// What is listed from git to find the newest release, as a failure of git
/// names it.
const TAGS: &str = "the tags of the releases";

/// What is read of the newest release's folder from git, as a failure of
/// git names it.
const PUBLISHED: &str = "the schemas that the newest release published";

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

/// Returns the format that the schema at `path`, of text `text`, states: its
/// `$id`, or its file's name without `.json` where it states none; none for
/// a file whose name does not end in `.json`, or that is not JSON, which
/// states no format.
pub(crate) fn format(path: &str, text: &str) -> Option<String> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let stem = name.strip_suffix(".json")?;
    let schema = serde_json::from_str::<serde_json::Value>(text).ok()?;
    Some(
        schema
            .get("$id")
            .and_then(serde_json::Value::as_str)
            .unwrap_or(stem)
            .to_owned(),
    )
}

/// Names which schemas of the base a change is held to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Held {
    /// Each that states a format of `formats`, sorted and once, which the
    /// release tagged `tag` publishes, and each that states none.
    Published {
        /// The newest release's tag.
        tag: String,
        /// The formats that it publishes.
        formats: Vec<String>,
    },
    /// Every one: the tree holds no release entry, so that which formats a
    /// release published is not known.
    Every,
    /// Every one: the newest entry, at `entry`, has no tag `tag` in the
    /// clone at a commit that holds it, so that what it publishes is not
    /// known.
    Untagged {
        /// The tag that its release takes.
        tag: String,
        /// The entry, by its path from the root.
        entry: String,
    },
}

impl Held {
    /// Returns whether the schema at `path`, of text `text`, is held: a
    /// schema that states no format is, since what is not known is held.
    fn holds(&self, path: &str, text: &str) -> bool {
        match (self, format(path, text)) {
            (Self::Every | Self::Untagged { .. }, _) | (Self::Published { .. }, None) => true,
            (Self::Published { formats, .. }, Some(format)) => formats.contains(&format),
        }
    }

    /// Returns the sentence that the note adds: the formats of the base's
    /// schemas that were `left` out, which the release does not publish, or
    /// why every schema was held where the newest entry has no tag; none
    /// where neither is so.
    pub(crate) fn said(&self, left: &[String]) -> Option<String> {
        let tag = match self {
            Self::Every => return None,
            Self::Untagged { tag, entry } => {
                return Some(format!(
                    "It held every schema of the base: no tag `{tag}` in this clone names a commit that holds the newest release entry, `{entry}`, so what that release publishes is not known."
                ));
            }
            Self::Published { tag, .. } => tag,
        };
        if left.is_empty() {
            return None;
        }
        let left: Vec<String> = left.iter().map(|format| format!("`{format}`")).collect();
        Some(format!(
            "It held {} to nothing, which `{tag}` does not publish: a format is held from the release that publishes it.",
            left.join(", ")
        ))
    }
}

/// Returns which schemas of `folder` a change is held to: those whose format
/// the newest release publishes, read from its tag; or every one, where the
/// tree holds no release entry, or where the newest entry's tag does not
/// stand in the clone at a commit that holds the entry.
///
/// # Errors
///
/// Returns a failure of git when it cannot list the tags or read the tag's
/// tree.
pub(crate) fn held(
    folder: &str,
    context: &Context,
    system: &dyn System,
) -> Result<Held, ToolFailure> {
    let (entries, _) = entries::gathered(&context.root, system);
    let Some(newest) = entries.iter().map(|entry| entry.version).max() else {
        return Ok(Held::Every);
    };
    let tag = format!("v{newest}");
    let entry = format!("{}/{newest}.toml", entry::FOLDER);
    let listed = git(system, &context.root, &["tag", "--list", "v*"], TAGS)?;
    let stands = listed.stdout.lines().any(|line| line.trim() == tag)
        && base::files(system, &context.root, &tag, &[&entry], PUBLISHED)?.contains(&entry);
    if !stands {
        return Ok(Held::Untagged { tag, entry });
    }
    let mut formats: Vec<String> = read(folder, &tag, PUBLISHED, context, system)?
        .iter()
        .filter_map(|(path, text)| format(path, text))
        .collect();
    formats.sort();
    formats.dedup();
    Ok(Held::Published { tag, formats })
}

/// Returns each file of `folder` that `at` holds, by its path from the
/// root, with the text that git gives; `reading` names what is read, as a
/// failure of git names it.
fn read(
    folder: &str,
    at: &str,
    reading: &str,
    context: &Context,
    system: &dyn System,
) -> Result<Vec<(String, String)>, ToolFailure> {
    base::files(system, &context.root, at, &[folder], reading).and_then(|files| {
        let files: Vec<&str> = files.iter().map(String::as_str).collect();
        base::texts(system, &context.root, at, &files, reading)
    })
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

/// What [`copied`] wrote of a folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Copied {
    /// Where the copy stands; none where no file was copied.
    pub(crate) at: Option<PathBuf>,
    /// The formats of the files that were not copied, since they are not
    /// held, sorted and once.
    pub(crate) left: Vec<String>,
}

/// Writes, under `scratch`'s folder `base`, the copy of `folder` that
/// `from`, the commit that the change is measured from, holds, each file
/// that `held` holds with the text that git gives, the copy's earlier files
/// cleared first; returns where the copy stands, none where no file is
/// copied, with the formats of the files left out.
///
/// # Errors
///
/// Returns a failure of git when it cannot read the folder, and one of this
/// tool when the copy cannot be written.
pub(crate) fn copied(
    folder: &str,
    from: &str,
    scratch: &Path,
    held: &Held,
    context: &Context,
    system: &dyn System,
) -> Result<Copied, ToolFailure> {
    let mut kept = Vec::new();
    let mut left = Vec::new();
    for (path, text) in read(folder, from, READING, context, system)? {
        if held.holds(&path, &text) {
            kept.push((path, text));
        } else {
            left.extend(format(&path, &text));
        }
    }
    left.sort();
    left.dedup();
    if kept.is_empty() {
        return Ok(Copied { at: None, left });
    }
    let shown = folder.trim_end_matches('/');
    let copy = scratch.join("base").join(shown);
    let written = system.remove_folder(&copy).and_then(|()| {
        kept.iter()
            .try_for_each(|(path, text)| system.write(&scratch.join("base").join(path), text))
    });
    match written {
        Ok(()) => Ok(Copied {
            at: Some(copy),
            left,
        }),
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
/// the commit that the change is measured from holds it, each schema of a
/// format that the newest release publishes (`held`), as the stage
/// `schemas` judges a change, where the change is known, its base holds a
/// release and that commit holds such a file in the folder; else nothing,
/// and why.
/// `gen` measures the change against the default base alone, so a base
/// named [`HEAD`] is no base that it found: neither default names a commit,
/// and the branch's own last commit is never judged against.
///
/// # Errors
///
/// Returns a failure of git when it cannot list or read the base or the
/// newest release, one where no release entry's tag stands in the clone,
/// and one of this tool when the copy cannot be written.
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
    let held = held(folder, context, system)?;
    let copied = copied(
        folder,
        from,
        &context.scratch("gen"),
        &held,
        context,
        system,
    )?;
    let shown = folder.trim_end_matches('/');
    let parted = format!("`{from}`, where the change parted from the base `{base}`");
    let said = held.said(&copied.left);
    Ok(match (copied.at, said) {
        (Some(copy), said) => Against::Base {
            copy,
            retired,
            said: [
                Some(format!(
                    "It judged the schemas against those of `{shown}` at {parted}."
                )),
                said,
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" "),
        },
        (None, Some(said)) if !copied.left.is_empty() => Against::Nothing(format!(
            "It judged no schema against those of `{shown}` at {parted}. {said}"
        )),
        (None, _) => Against::Nothing(format!(
            "It judged no schema: {parted}, holds no file under `{shown}`."
        )),
    })
}
