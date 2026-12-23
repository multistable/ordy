// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project of setuptools states of its roots (1.25, 1.30 and 1.31 of `docs/spec/graph.md`).

use ports::{Beside, Reading};

use super::folders::{all_placed, placed, stating};
use super::keys::{Table, Why, at, listed, misread, quoted, texts};
use crate::value::Value;

/// The names of setuptools' own two files: a project beside whose file one stands, as a file or as a link, is described by that file too, in a form that this version does not read where its file names no folder itself (1.31).
const OWN: [&str; 2] = ["setup.py", "setup.cfg"];

/// Names what a project of setuptools gives under `tool.setuptools.packages`.
enum Packages {
    /// Nothing.
    None,
    /// A list of names: whether it is empty.
    Listed { empty: bool },
    /// A table that gives `find`, with the folders of its `where`, read from the project's folder, where it gives one.
    Found(Option<Vec<String>>),
    /// A table that gives no `find`.
    Bare,
}

/// Returns what `tool.setuptools.packages` of `file` gives, its folders read from the project's `folder`.
///
/// # Errors
///
/// Where it, its `find` or its `where` is of another kind than is read, or a folder of `where` is written from the system's root or is above the tree's top (1.30).
fn packages(folder: &str, file: &Table) -> Result<Packages, Why> {
    let packages_at = ["tool", "setuptools", "packages"];
    match at(file, &packages_at)? {
        None => Ok(Packages::None),
        Some(Value::Table(packages)) => match packages.get("find") {
            None => Ok(Packages::Bare),
            Some(Value::Table(find)) => {
                let where_at = ["tool", "setuptools", "packages", "find", "where"];
                let wheres = find
                    .get("where")
                    .map(|wheres| texts(wheres, &where_at))
                    .transpose()?
                    .map(|wheres| all_placed(folder, &wheres))
                    .transpose()?;
                Ok(Packages::Found(wheres))
            }
            Some(Value::Text(_) | Value::List(_) | Value::Other) => {
                Err(misread(&["tool", "setuptools", "packages", "find"]))
            }
        },
        Some(names) => Ok(Packages::Listed {
            empty: texts(names, &packages_at)?.is_empty(),
        }),
    }
}

/// Returns the folders that `tool.setuptools.package-dir` of `file` gives, each by its name and read from the project's `folder`, where it is given.
///
/// # Errors
///
/// Where it is no table of texts, or a folder is written from the system's root or is above the tree's top (1.30).
fn package_dirs<'v>(folder: &str, file: &'v Table) -> Result<Option<Vec<(&'v str, String)>>, Why> {
    let dirs_at = ["tool", "setuptools", "package-dir"];
    let Some(dirs) = at(file, &dirs_at)? else {
        return Ok(None);
    };
    let Value::Table(dirs) = dirs else {
        return Err(misread(&dirs_at));
    };
    dirs.iter()
        .map(|(name, dir)| match dir {
            Value::Text(dir) => Ok((name.as_str(), placed(folder, dir)?)),
            Value::List(_) | Value::Table(_) | Value::Other => Err(misread(&dirs_at)),
        })
        .collect::<Result<_, _>>()
        .map(Some)
}

/// Returns the first of setuptools' own two files, in their order, that stands among `beside`, as a file or as a link: a build reads it through a link as it reads a file (1.31).
fn own_beside(beside: &[Beside]) -> Option<&'static str> {
    OWN.into_iter().find(|own| {
        beside.iter().any(|entry| match entry {
            Beside::File(name) | Beside::Link(name) => name.as_str() == *own,
        })
    })
}

/// Returns which thing makes the form of a project of setuptools one that is not read (1.31), in this reader's words, and none where nothing does: the first, in this order, of one of its own two files `beside` the project's file, where the file names no folder itself, by a folder of `where` or by `root`, the folder given to the empty name; a folder that `dirs` give to a name that is not empty, the least such name; an empty list of `modules`; and what `packages` give, an empty list, an empty `where`, a `find` with no `where` beside `root`, or a table with no `find`.
fn not_read(
    beside: &[Beside],
    dirs: &[(&str, String)],
    modules: Option<&[&str]>,
    packages: &Packages,
    root: Option<&String>,
) -> Option<String> {
    let folder_named =
        root.is_some() || matches!(packages, Packages::Found(Some(wheres)) if !wheres.is_empty());
    if !folder_named && let Some(own) = own_beside(beside) {
        return Some(format!("`{own}` stands beside the file"));
    }
    let named = dirs
        .iter()
        .map(|(name, _)| *name)
        .filter(|name| !name.is_empty());
    if let Some(name) = named.min() {
        return Some(format!(
            "`tool.setuptools.package-dir` gives a folder to the name `{}`",
            quoted(name)
        ));
    }
    if modules.is_some_and(<[&str]>::is_empty) {
        return Some("`tool.setuptools.py-modules` is an empty list".to_owned());
    }
    let why = match packages {
        Packages::Listed { empty: true } => "`tool.setuptools.packages` is an empty list",
        Packages::Found(Some(wheres)) if wheres.is_empty() => {
            "`tool.setuptools.packages.find.where` is an empty list"
        }
        Packages::Found(None) if root.is_some() => {
            "`tool.setuptools.package-dir` gives the empty name a folder beside a `find` that gives no `where`"
        }
        Packages::Bare => "`tool.setuptools.packages` is a table that gives no `find`",
        Packages::Listed { empty: false } | Packages::Found(_) | Packages::None => return None,
    };
    Some(why.to_owned())
}

/// Returns what a project of setuptools states (1.25, 1.30, 1.31): every key is judged before any is stated. `beside` is what stands beside the project's file.
///
/// # Errors
///
/// Where the file is invalid (1.30).
pub(super) fn reading(folder: &str, file: &Table, beside: &[Beside]) -> Result<Reading, Why> {
    let dirs = package_dirs(folder, file)?.unwrap_or_default();
    let packages = packages(folder, file)?;
    let modules = listed(file, &["tool", "setuptools", "py-modules"])?;
    let root = dirs
        .iter()
        .find(|(name, _)| name.is_empty())
        .map(|(_, dir)| dir.clone());
    if let Some(why) = not_read(beside, &dirs, modules.as_deref(), &packages, root.as_ref()) {
        return Ok(Reading::NotRead(why));
    }
    let in_folder =
        matches!(packages, Packages::Found(None) | Packages::Listed { .. }) || modules.is_some();
    Ok(match (packages, root) {
        (Packages::Found(Some(wheres)), _) => stating(wheres),
        (_, Some(root)) => stating(vec![root]),
        _ if in_folder => stating(vec![folder.to_owned()]),
        _ => Reading::Nothing,
    })
}
