// SPDX-License-Identifier: MIT OR Apache-2.0
//! The census of the pin: what the reader reads of a project's file and of the tree around it, and what its reading says, each as a line, so that the pin's inputs are held to reach every line.

use std::collections::BTreeSet;

use ports::{Beside, Reading};
use toml::de::{DeTable, DeValue};

/// Every line of the census: the backend that a file names, the keys that
/// it gives, the tree around it, and the readings, the words of each form
/// not read and of each invalid file with what varies in them left out.
pub(crate) const CENSUS: [&str; 84] = [
    "no build backend",
    "a build backend that is no text",
    "the build backend `setuptools.build_meta`",
    "the build backend `setuptools.build_meta:__legacy__`",
    "the build backend `hatchling.build`",
    "the build backend `flit_core.buildapi`",
    "the build backend `uv_build`",
    "the build backend `poetry.core.masonry.api`",
    "the build backend `pdm.backend`",
    "the build backend `maturin`",
    "a build backend that is not read",
    "`tool.setuptools.package-dir` given",
    "`tool.setuptools.packages` given",
    "`tool.setuptools.py-modules` given",
    "`tool.hatch.build.dev-mode-dirs` given",
    "`tool.hatch.build.dev-mode-exact` given",
    "`tool.hatch.build.only-include` given",
    "`tool.hatch.build.targets.wheel.packages` given",
    "`tool.hatch.build.targets.wheel.sources` given",
    "`tool.flit.module.name` given",
    "`tool.uv.build-backend.module-root` given",
    "`tool.poetry.packages` given",
    "`tool.pdm.build.package-dir` given",
    "`tool.maturin.python-source` given",
    "`tool.maturin.module-name` given",
    "`tool.hatch.build.packages` given",
    "`tool.hatch.build.sources` given",
    "`tool.hatch.build.targets.wheel.dev-mode-dirs` given",
    "`tool.hatch.build.targets.wheel.only-include` given",
    "`tool.setuptools.packages.find.where` given",
    "`build-system` given",
    "`tool` given",
    "a project at the top",
    "a project in a folder",
    "a file beside the project's file",
    "a link beside the project's file",
    "a reading of one root",
    "a reading of several roots",
    "a root judged by a path under it",
    "a reading of nothing",
    "not read: the build backend `…` is not read",
    "not read: the module `…` stands under `src` and in the project's folder",
    "not read: the module `…` stands neither under `src` nor in the project's folder",
    "not read: `setup.py` stands beside the file",
    "not read: `setup.cfg` stands beside the file",
    "not read: `tool.setuptools.package-dir` gives a folder to the name `…`",
    "not read: `tool.setuptools.py-modules` is an empty list",
    "not read: `tool.setuptools.packages` is an empty list",
    "not read: `tool.setuptools.packages.find.where` is an empty list",
    "not read: `tool.setuptools.package-dir` gives the empty name a folder beside a `find` that gives no `where`",
    "not read: `tool.setuptools.packages` is a table that gives no `find`",
    "not read: `tool.hatch.build.targets.wheel.dev-mode-dirs` is given",
    "not read: `tool.hatch.build.only-include` is given",
    "not read: `tool.hatch.build.targets.wheel.only-include` is given",
    "not read: `tool.hatch.build.sources` is given",
    "not read: `tool.hatch.build.targets.wheel.sources` is given",
    "not read: `tool.hatch.build.dev-mode-exact` is given",
    "invalid: the file is not UTF-8 from its byte at offset …",
    "invalid: the file is no TOML: …",
    "invalid: `build-system.build-backend` holds a value of another kind than is read",
    "invalid: `tool.setuptools.packages` holds a value of another kind than is read",
    "invalid: `tool.setuptools.package-dir` holds a value of another kind than is read",
    "invalid: `tool.hatch.build.targets.wheel.packages` holds a value of another kind than is read",
    "invalid: `tool.poetry.packages` holds a value of another kind than is read",
    "invalid: `tool.flit.module.name` holds a value of another kind than is read",
    "invalid: `tool.hatch.build.targets.wheel.packages` holds an empty text",
    "invalid: `build-system` holds a value of another kind than is read",
    "invalid: `tool.hatch.build.dev-mode-dirs` holds a value of another kind than is read",
    "invalid: `tool.hatch.build.dev-mode-dirs` holds an empty text",
    "invalid: `tool.hatch.build.packages` holds a value of another kind than is read",
    "invalid: `tool.hatch.build.packages` holds an empty text",
    "invalid: `tool.hatch` holds a value of another kind than is read",
    "invalid: `tool.pdm.build.package-dir` holds a value of another kind than is read",
    "invalid: `tool.maturin.python-source` holds a value of another kind than is read",
    "invalid: `tool.maturin.module-name` holds a value of another kind than is read",
    "invalid: `tool.poetry.packages.from` holds a value of another kind than is read",
    "invalid: `tool.setuptools.packages.find.where` holds a value of another kind than is read",
    "invalid: `tool.setuptools.packages.find` holds a value of another kind than is read",
    "invalid: `tool.setuptools.py-modules` holds a value of another kind than is read",
    "invalid: `tool.uv.build-backend.module-root` holds a value of another kind than is read",
    "invalid: `tool` holds a value of another kind than is read",
    "invalid: the package `…` leaves the project's folder",
    "invalid: the folder `…` is named from the system's root",
    "invalid: the folder `…` is above the tree's top",
];

/// The words after which a reading quotes what varies: a backend's, a
/// module's, a package's, a folder's or a name's own.
const VARIES: [&str; 5] = ["backend `", "module `", "package `", "folder `", "name `"];

/// Returns `words`, a reading's words for a form not read or an invalid
/// file, with what varies in them written `…`: a name that `VARIES` quotes,
/// an offset, and the reader of TOML's own words.
fn kept(words: &str) -> String {
    if let Some((before, _)) = words.split_once("no TOML: ") {
        return format!("{before}no TOML: …");
    }
    if let Some((before, _)) = words.split_once("offset ") {
        return format!("{before}offset …");
    }
    let mut kept = String::new();
    let mut rest = words;
    while let Some((before, after)) = VARIES
        .iter()
        .filter_map(|opens| rest.find(opens).map(|at| at + opens.len()))
        .min()
        .and_then(|at| Some((rest.get(..at)?, rest.get(at..)?)))
    {
        kept.push_str(before);
        kept.push('…');
        rest = after
            .find('`')
            .and_then(|end| after.get(end..))
            .unwrap_or("");
    }
    kept.push_str(rest);
    kept
}

/// Returns the value at `key` of `table`, where it holds one.
fn get<'t, 'i>(table: &'t DeTable<'i>, key: &str) -> Option<&'t DeValue<'i>> {
    table
        .iter()
        .find(|(name, _)| name.get_ref() == key)
        .map(|(_, value)| value.get_ref())
}

/// Returns the value at `keys` of `table`, one key a level down, where
/// each table on the way holds the next.
fn at<'t, 'i>(table: &'t DeTable<'i>, keys: &[&str]) -> Option<&'t DeValue<'i>> {
    let (last, above) = keys.split_last()?;
    let mut table = table;
    for key in above {
        match get(table, key)? {
            DeValue::Table(inner) => table = inner,
            DeValue::String(_)
            | DeValue::Integer(_)
            | DeValue::Float(_)
            | DeValue::Boolean(_)
            | DeValue::Datetime(_)
            | DeValue::Array(_) => return None,
        }
    }
    get(table, last)
}

/// Returns the line of the build backend that `file`, a TOML table, names.
fn backend(file: &DeTable<'_>) -> String {
    match at(file, &["build-system", "build-backend"]) {
        None => "no build backend".to_owned(),
        Some(DeValue::String(name)) => {
            let named = format!("the build backend `{name}`");
            if CENSUS.contains(&named.as_str()) {
                named
            } else {
                "a build backend that is not read".to_owned()
            }
        }
        Some(
            DeValue::Integer(_)
            | DeValue::Float(_)
            | DeValue::Boolean(_)
            | DeValue::Datetime(_)
            | DeValue::Array(_)
            | DeValue::Table(_),
        ) => "a build backend that is no text".to_owned(),
    }
}

/// Returns the lines of each of `keys`, each a key's path, that `file`
/// gives.
fn keys(file: &DeTable<'_>, keys: &[&[&str]], lines: &mut BTreeSet<String>) {
    for path in keys {
        if at(file, path).is_some() {
            lines.insert(format!("`{}` given", path.join(".")));
        }
    }
}

/// Returns the lines of the census that the file of bytes `file` reaches:
/// the backend that it names and each of `paths`, each a key's path, that
/// it gives.
pub(crate) fn of_file(file: &[u8], paths: &[&[&str]]) -> BTreeSet<String> {
    let mut lines = BTreeSet::new();
    let parsed = std::str::from_utf8(file)
        .ok()
        .and_then(|text| DeTable::parse(text).ok());
    if let Some(table) = &parsed {
        lines.insert(backend(table.get_ref()));
        keys(table.get_ref(), paths, &mut lines);
    }
    lines
}

/// Returns the lines of the census that the reading `reading`, of the
/// file of the project at `folder` with `beside` beside it, reaches.
pub(crate) fn census(folder: &str, beside: &[Beside], reading: &Reading) -> BTreeSet<String> {
    let mut lines = BTreeSet::new();
    lines.insert(
        if folder == "." {
            "a project at the top"
        } else {
            "a project in a folder"
        }
        .to_owned(),
    );
    for entry in beside {
        lines.insert(
            match entry {
                Beside::File(_) => "a file beside the project's file",
                Beside::Link(_) => "a link beside the project's file",
            }
            .to_owned(),
        );
    }
    match reading {
        Reading::Roots(stated) => {
            lines.insert(
                if stated.len() == 1 {
                    "a reading of one root"
                } else {
                    "a reading of several roots"
                }
                .to_owned(),
            );
            if stated.iter().any(|root| root.root() != root.judged()) {
                lines.insert("a root judged by a path under it".to_owned());
            }
        }
        Reading::Nothing => {
            lines.insert("a reading of nothing".to_owned());
        }
        Reading::NotRead(words) => {
            lines.insert(format!("not read: {}", kept(words)));
        }
        Reading::Invalid(words) => {
            lines.insert(format!("invalid: {}", kept(words)));
        }
    }
    lines
}
