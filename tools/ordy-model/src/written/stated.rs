// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project's `pyproject.toml` states of its roots, read from its tables as text (1.23 to 1.31 of `docs/spec/graph.md`).
//!
//! The model reads no file: the file's tables are given as [`Value`]s, with
//! the paths of the tree's files and what stands beside the project's file.
//! It says what each backend's keys state, each root with the path judged
//! for it, and never whether the codebase holds a file there, which the
//! roots judge (1.32).

use std::collections::BTreeMap;

use super::beside::Beside;
use super::codebase::TOP;
use super::roots::{StatedRoot, States, joined};
use super::value::Value;

mod maturin;

/// What a project's file states of its roots, as this version reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reading {
    /// These roots, each with the path judged for it, in their order
    /// (1.29).
    Roots(Vec<StatedRoot>),
    /// Nothing that 1.25 to 1.28 read: the roots are inferred (1.18).
    Nothing,
    /// A form that this version does not read: the project is passed over
    /// (1.19, 1.31).
    NotRead,
    /// The file is invalid: the project is passed over (1.19, 1.30).
    Invalid,
}

impl Reading {
    /// Returns what the project states, as the roots are found from it:
    /// the folders read, nothing where nothing is read, a form not read,
    /// and an invalid file.
    #[must_use]
    pub fn states(&self) -> States {
        match self {
            Self::Roots(folders) => States::Roots(folders.clone()),
            Self::Nothing => States::Nothing,
            Self::NotRead => States::NotRead,
            Self::Invalid => States::Invalid,
        }
    }
}

/// The backend of a file that names none, as pip and uv build it (1.23).
const SETUPTOOLS: &str = "setuptools.build_meta";

/// A table of a project's file.
type Table = BTreeMap<String, Value>;

/// Marks a file that is invalid (1.30).
struct Invalid;

/// Returns the value at `keys` of `table`, one key a level down: none where a key is absent.
///
/// # Errors
///
/// Where a value on the way to the last key is no table (1.30).
fn at<'v>(table: &'v Table, keys: &[&str]) -> Result<Option<&'v Value>, Invalid> {
    let Some((last, above)) = keys.split_last() else {
        return Ok(None);
    };
    let mut table = table;
    for key in above {
        match table.get(*key) {
            Some(Value::Table(inner)) => table = inner,
            None => return Ok(None),
            Some(Value::Text(_) | Value::List(_) | Value::Other) => return Err(Invalid),
        }
    }
    Ok(table.get(*last))
}

/// Returns the folder that `path` names from the project's `folder`, a path from the tree's top (1.24); none where `path` begins with `/` or climbs above the top.
fn placed(folder: &str, path: &str) -> Option<String> {
    if path.starts_with('/') {
        return None;
    }
    let mut parts: Vec<&str> = if folder == TOP {
        Vec::new()
    } else {
        folder.split('/').collect()
    };
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            name => parts.push(name),
        }
    }
    Some(if parts.is_empty() {
        TOP.to_owned()
    } else {
        parts.join("/")
    })
}

/// Returns the texts of `value`, a list of texts.
///
/// # Errors
///
/// Where it is anything else (1.30).
fn texts(value: &Value) -> Result<Vec<&str>, Invalid> {
    let Value::List(items) = value else {
        return Err(Invalid);
    };
    items
        .iter()
        .map(|item| match item {
            Value::Text(text) => Ok(text.as_str()),
            Value::List(_) | Value::Table(_) | Value::Other => Err(Invalid),
        })
        .collect()
}

/// Returns the texts of the list at `keys`, where it is given.
///
/// # Errors
///
/// Where a value on the way is no table, or the value is no list of texts (1.30).
fn listed<'v>(table: &'v Table, keys: &[&str]) -> Result<Option<Vec<&'v str>>, Invalid> {
    at(table, keys)?.map(texts).transpose()
}

/// Returns the folders that `paths` name from the project's `folder` (1.24).
///
/// # Errors
///
/// Where one names a folder from the system's root or above the tree's top (1.30).
fn all_placed(folder: &str, paths: &[&str]) -> Result<Vec<String>, Invalid> {
    paths
        .iter()
        .map(|path| placed(folder, path).ok_or(Invalid))
        .collect()
}

/// Returns the reading of `stated`: each root with its path judged, once at its first place.
fn judging(stated: Vec<StatedRoot>) -> Reading {
    let mut kept: Vec<StatedRoot> = Vec::new();
    for one in stated {
        if !kept.contains(&one) {
            kept.push(one);
        }
    }
    Reading::Roots(kept)
}

/// Returns the reading of `folders`, each a root whose path judged is itself, once at its first place.
fn stating(folders: Vec<String>) -> Reading {
    let itself = |root: String| StatedRoot::itself(&root);
    judging(folders.into_iter().map(itself).collect())
}

/// Returns `folders` in the order of their paths as the system would write them from one folder above the tree: the top first, and a folder before what it holds (1.26, 1.28).
fn by_path(mut folders: Vec<String>) -> Vec<String> {
    folders.sort_by(|one, other| {
        let key = |path: &str| {
            if path == TOP {
                String::new()
            } else {
                format!("/{path}")
            }
        };
        key(one).cmp(&key(other))
    });
    folders
}

/// Returns what the one folder at `keys` states, read from the project's `folder` (1.28).
fn one(folder: &str, file: &Table, keys: &[&str]) -> Result<Reading, Invalid> {
    match at(file, keys)? {
        None => Ok(Reading::Nothing),
        Some(Value::Text(path)) => Ok(stating(vec![placed(folder, path).ok_or(Invalid)?])),
        Some(Value::List(_) | Value::Table(_) | Value::Other) => Err(Invalid),
    }
}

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
fn packages(folder: &str, file: &Table) -> Result<Packages, Invalid> {
    match at(file, &["tool", "setuptools", "packages"])? {
        None => Ok(Packages::None),
        Some(Value::Table(packages)) => match packages.get("find") {
            None => Ok(Packages::Bare),
            Some(Value::Table(find)) => {
                let wheres = find.get("where").map(texts).transpose()?;
                Ok(Packages::Found(
                    wheres
                        .map(|wheres| all_placed(folder, &wheres))
                        .transpose()?,
                ))
            }
            Some(Value::Text(_) | Value::List(_) | Value::Other) => Err(Invalid),
        },
        Some(names) => Ok(Packages::Listed {
            empty: texts(names)?.is_empty(),
        }),
    }
}

/// Returns the folders that `tool.setuptools.package-dir` of `file` gives, each by its name and read from the project's `folder`, where it is given.
///
/// # Errors
///
/// Where it is no table of texts, or a folder is written from the system's root or is above the tree's top (1.30).
fn package_dirs<'v>(
    folder: &str,
    file: &'v Table,
) -> Result<Option<Vec<(&'v str, String)>>, Invalid> {
    let Some(dirs) = at(file, &["tool", "setuptools", "package-dir"])? else {
        return Ok(None);
    };
    let Value::Table(dirs) = dirs else {
        return Err(Invalid);
    };
    dirs.iter()
        .map(|(name, dir)| match dir {
            Value::Text(dir) => Ok((name.as_str(), placed(folder, dir).ok_or(Invalid)?)),
            Value::List(_) | Value::Table(_) | Value::Other => Err(Invalid),
        })
        .collect::<Result<_, _>>()
        .map(Some)
}

/// Returns what a project of setuptools states (1.25, 1.30, 1.31): every key is judged before any is stated, and a `setup.py` or a `setup.cfg` among `beside`, a file or a link, makes the file of a form that is not read where it names no folder itself, by `where` or by the empty name of `package-dir`.
fn setuptools(folder: &str, file: &Table, beside: &[Beside]) -> Result<Reading, Invalid> {
    let dirs = package_dirs(folder, file)?.unwrap_or_default();
    let packages = packages(folder, file)?;
    let modules = listed(file, &["tool", "setuptools", "py-modules"])?;
    let root = dirs
        .iter()
        .find(|(name, _)| name.is_empty())
        .map(|(_, dir)| dir.clone());
    let stands = |name: &str| {
        beside.iter().any(|entry| match entry {
            Beside::File(found) | Beside::Link(found) => found == name,
        })
    };
    let folder_named = root.is_some() || matches!(packages, Packages::Found(Some(_)));
    let not_read = (!folder_named && (stands("setup.py") || stands("setup.cfg")))
        || dirs.iter().any(|(name, _)| !name.is_empty())
        || modules.as_ref().is_some_and(Vec::is_empty)
        || match &packages {
            Packages::Listed { empty } => *empty,
            Packages::Found(Some(wheres)) => wheres.is_empty(),
            Packages::Found(None) => root.is_some(),
            Packages::Bare => true,
            Packages::None => false,
        };
    if not_read {
        return Ok(Reading::NotRead);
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

/// The keys of hatchling's tables that place files in a way that this version does not read, where `dev-mode-dirs` names no folder (1.31).
const HATCH_NOT_READ: [&[&str]; 5] = [
    &["tool", "hatch", "build", "sources"],
    &["tool", "hatch", "build", "only-include"],
    &["tool", "hatch", "build", "dev-mode-exact"],
    &["tool", "hatch", "build", "targets", "wheel", "sources"],
    &["tool", "hatch", "build", "targets", "wheel", "only-include"],
];

/// The key of the wheel's own `dev-mode-dirs`, which a build in place reads before the build's, and this version does not (1.31).
const WHEEL_DIRS: &[&str] = &[
    "tool",
    "hatch",
    "build",
    "targets",
    "wheel",
    "dev-mode-dirs",
];

/// Returns the texts of hatchling's list at `keys`, where it is given.
///
/// # Errors
///
/// As [`listed`], and where a text is empty (1.30).
fn hatch_texts<'v>(file: &'v Table, keys: &[&str]) -> Result<Option<Vec<&'v str>>, Invalid> {
    let listed = listed(file, keys)?;
    if listed
        .as_ref()
        .is_some_and(|items| items.iter().any(|item| item.is_empty()))
    {
        return Err(Invalid);
    }
    Ok(listed)
}

/// Returns `path`, a path from a project's folder, with its parts `.` and empty dropped and each part `..` taken with the part before it, as hatchling normalises it: `.` where nothing is left, and a leading `..` kept.
fn normalised(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." if parts.last().is_some_and(|last| *last != "..") => {
                parts.pop();
            }
            name => parts.push(name),
        }
    }
    if parts.is_empty() {
        ".".to_owned()
    } else {
        parts.join("/")
    }
}

/// Returns the root that each of `packages` states, with the package as the path judged for it: the folder above the package as its path is normalised, which is the project's `folder` for a package of one part or for the project's folder itself. The packages are taken by the number of their parts and then by their paths, as normalised (1.26).
///
/// # Errors
///
/// Where a package is written from the system's root, is above the tree's top, or, as normalised, begins with a part `..` and so leaves the project's folder (1.30).
fn above_packages(folder: &str, packages: &[&str]) -> Result<Vec<StatedRoot>, Invalid> {
    let mut written = packages
        .iter()
        .map(|package| {
            let normal = normalised(package);
            let above = normal.rsplit_once('/').map_or("", |(above, _)| above);
            let judged = placed(folder, package).ok_or(Invalid)?;
            let root = placed(folder, above).ok_or(Invalid)?;
            let climbs = normal.split('/').next() == Some("..");
            let stated = StatedRoot::judged_by(&root, &judged)
                .filter(|_| !climbs)
                .ok_or(Invalid)?;
            Ok((normal.matches('/').count(), normal, stated))
        })
        .collect::<Result<Vec<_>, Invalid>>()?;
    written.sort_by(|one, other| (one.0, &one.1).cmp(&(other.0, &other.1)));
    Ok(written.into_iter().map(|(_, _, stated)| stated).collect())
}

/// Returns what a project of hatchling states (1.26, 1.30, 1.31): its `dev-mode-dirs` alone, where it gives them; and else the folder above every package that it names, with the package as the path judged for it, every key that it reads judged before any is stated.
fn hatchling(folder: &str, file: &Table) -> Result<Reading, Invalid> {
    let dirs = hatch_texts(file, &["tool", "hatch", "build", "dev-mode-dirs"])?
        .map(|dirs| all_placed(folder, &dirs))
        .transpose()?;
    if at(file, WHEEL_DIRS)?.is_some() {
        return Ok(Reading::NotRead);
    }
    if let Some(dirs) = dirs.filter(|dirs| !dirs.is_empty()) {
        return Ok(stating(by_path(dirs)));
    }
    let wheel = hatch_texts(
        file,
        &["tool", "hatch", "build", "targets", "wheel", "packages"],
    )?;
    let build = hatch_texts(file, &["tool", "hatch", "build", "packages"])?;
    let packages = wheel.or(build);
    let folders = packages
        .as_deref()
        .map(|packages| above_packages(folder, packages))
        .transpose()?;
    let mut not_read = false;
    for keys in HATCH_NOT_READ {
        not_read |= at(file, keys)?.is_some();
    }
    if not_read {
        return Ok(Reading::NotRead);
    }
    Ok(match folders {
        None => Reading::Nothing,
        Some(stated) if stated.is_empty() => stating(vec![folder.to_owned()]),
        Some(stated) => judging(stated),
    })
}

/// Returns what a project of flit-core states (1.27, 1.31): the folder, `src` or the project's own, under which the module that it names stands among `paths`, the tree's files, as a folder or as a file ending in `.py`.
fn flit(folder: &str, file: &Table, paths: &[String]) -> Result<Reading, Invalid> {
    let name = match at(file, &["tool", "flit", "module", "name"])? {
        None => return Ok(Reading::Nothing),
        Some(Value::Text(name)) => name,
        Some(Value::List(_) | Value::Table(_) | Value::Other) => return Err(Invalid),
    };
    if name.split('.').any(str::is_empty) {
        return Err(Invalid);
    }
    let module = name.replace('.', "/");
    let holds = |root: &str| {
        let place = joined(root, &module);
        paths.iter().any(|path| {
            *path == format!("{place}.py")
                || path
                    .strip_prefix(&place)
                    .is_some_and(|rest| rest.starts_with('/'))
        })
    };
    let src = joined(folder, "src");
    Ok(match (holds(&src), holds(folder)) {
        (true, false) => stating(vec![src]),
        (false, true) => stating(vec![folder.to_owned()]),
        (true, true) | (false, false) => Reading::NotRead,
    })
}

/// Returns what a project of poetry-core states (1.28): the folder that each table of its `packages` names under `from`, the project's own where it names none, in the order of their paths; nothing where `packages` is empty.
fn poetry(folder: &str, file: &Table) -> Result<Reading, Invalid> {
    let Some(packages) = at(file, &["tool", "poetry", "packages"])? else {
        return Ok(Reading::Nothing);
    };
    let Value::List(items) = packages else {
        return Err(Invalid);
    };
    if items.is_empty() {
        return Ok(Reading::Nothing);
    }
    let mut folders = Vec::new();
    for item in items {
        let Value::Table(item) = item else {
            return Err(Invalid);
        };
        folders.push(match item.get("from") {
            None => folder.to_owned(),
            Some(Value::Text(path)) => placed(folder, path).ok_or(Invalid)?,
            Some(Value::List(_) | Value::Table(_) | Value::Other) => return Err(Invalid),
        });
    }
    Ok(stating(by_path(folders)))
}

/// Returns what the project at `folder` states of its roots, read from `file`, the table of its `pyproject.toml`, or none where the file is no TOML; `paths` are the paths of every file that stands in the tree as it is read through its links, from its top, and `beside` each file and each link that stands in the project's folder beside its file (1.23 to 1.31).
///
/// The backend is the file's `build-system.build-backend`, setuptools'
/// where it names none; the keys of that backend's own table are read and
/// no others. Every key that a backend reads is judged before any is
/// stated: one that is invalid makes the file invalid, whatever its other
/// keys give, and one of a form that is not read makes it not read. Of the
/// tree, a reading asks only what tells it what the file states: setuptools',
/// whether one of its own two files stands beside the project's; flit-core's,
/// where the module that it names stands. No reading asks whether the
/// codebase holds a file at the path judged for a root that it states.
#[must_use]
pub fn stated(folder: &str, file: Option<&Value>, paths: &[String], beside: &[Beside]) -> Reading {
    let Some(Value::Table(file)) = file else {
        return Reading::Invalid;
    };
    let reading = || -> Result<Reading, Invalid> {
        let backend = match at(file, &["build-system", "build-backend"])? {
            None => SETUPTOOLS,
            Some(Value::Text(backend)) => backend.as_str(),
            Some(Value::List(_) | Value::Table(_) | Value::Other) => return Err(Invalid),
        };
        match backend {
            "setuptools.build_meta" | "setuptools.build_meta:__legacy__" => {
                setuptools(folder, file, beside)
            }
            "hatchling.build" => hatchling(folder, file),
            "flit_core.buildapi" => flit(folder, file, paths),
            "uv_build" => one(
                folder,
                file,
                &["tool", "uv", "build-backend", "module-root"],
            ),
            "poetry.core.masonry.api" => poetry(folder, file),
            "pdm.backend" => one(folder, file, &["tool", "pdm", "build", "package-dir"]),
            "maturin" => maturin::reading(folder, file),
            _ => Ok(Reading::NotRead),
        }
    };
    reading().unwrap_or(Reading::Invalid)
}
