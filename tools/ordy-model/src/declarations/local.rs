// SPDX-License-Identifier: MIT OR Apache-2.0
//! The local files of a codebase, each an `ordy.toml` in a folder beneath the top: what each declares, and what it adds to the unit whose folder holds it, each read from section 8 of `docs/spec/documents.md` and section 15 of `docs/spec/rules.md`.

use std::collections::BTreeSet;

use crate::selector;

use super::document::{Table, Value};
use super::faults::{Fault, of_local};
use super::given::{Given, given};
use super::places::{Head, echoed, names_any, written_path};
use super::read::Declaration;
use super::resolve::{Found, Placed, Says, Unit};
use super::units::{Units, of_key};

/// What a local file declares: its path and its folder, the texts of its
/// grants with their lines, and its rules, each read from its folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Local {
    /// Its path, from the top.
    pub file: String,
    /// Its folder, from the top.
    pub folder: String,
    /// Its texts of `reads`, each with its line.
    pub reads: Vec<(u32, String)>,
    /// Its texts of `publishes`, each with its line.
    pub publishes: Vec<(u32, String)>,
    /// Its entries of `publishes` with a `to`: each with its line, its path
    /// and the texts of its `to`.
    pub publishes_to: Vec<(u32, String, Vec<String>)>,
    /// Its rules, each read as a template's.
    pub given: Vec<Given>,
    /// Its exceptions and accepts, each read from its folder (16.1).
    pub asides: Vec<super::aside::Aside>,
}

/// Where a local file's grants stand among those of its unit: its folder,
/// and how many texts of each key come before its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Beside {
    /// Its folder, from the top.
    pub folder: String,
    /// How many texts of `reads` come before its own.
    pub reads: usize,
    /// How many texts of `publishes` come before its own.
    pub publishes: usize,
    /// How many entries with a `to` come before its own.
    pub publishes_to: usize,
}

/// Returns the folder of `file`: all but its last part.
#[must_use]
pub fn folder_of(file: &str) -> &str {
    file.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// Returns what `document`, the top of the local file at `file`, declares.
///
/// # Errors
///
/// Returns every fault of its text, where it has one.
pub fn read_local(document: &Table, file: &str) -> Result<Local, BTreeSet<Fault>> {
    let folder = folder_of(file).to_owned();
    let found = of_local(document, &folder);
    if !found.is_empty() {
        return Err(found);
    }
    let owned = |key: &str| -> Vec<(u32, String)> {
        let texts = of_key(document, key).into_iter();
        texts.map(|(line, text)| (line, text.to_owned())).collect()
    };
    let mut publishes_to = Vec::new();
    if let Some(Value::List(items)) = document.entry("publishes").map(|entry| &entry.value) {
        for (line, item) in items {
            if let Value::Table(entry) = item
                && let Some(path) = entry.text("path")
            {
                let to = of_key(entry, "to").into_iter();
                let to = to.map(|(_, text)| text.to_owned()).collect();
                publishes_to.push((*line, path.to_owned(), to));
            }
        }
    }
    let mut given_rules = Vec::new();
    for key in ["forbid", "acyclic"] {
        for table in document.tables(key) {
            if let Some(mut read) = given(key, table) {
                read.file = Some(file.to_owned());
                given_rules.push(read);
            }
        }
    }
    given_rules.sort_by_key(|given| given.line);
    let asides = super::aside::asides(document, Some(file), &folder);
    Ok(Local {
        file: file.to_owned(),
        folder,
        reads: owned("reads"),
        publishes: owned("publishes"),
        asides,
        publishes_to,
        given: given_rules,
    })
}

/// What a local file adds to its unit: the unit's declaration with its
/// grants, where the unit has one; its rules, made for the unit; and the
/// findings of its texts.
pub(crate) type Added = (Option<Units>, Vec<Declaration>, Vec<Found>);

/// Returns what `local` adds to `unit`, declared by `units` where it is a
/// match's, on `head`, whose units are named `every`: each text that names
/// nothing is told, and each text of `publishes`, or `path`, that names
/// files and none of the unit's is told `outside` and left out; its rules
/// are made for the unit (15.2 to 15.4).
pub(super) fn beside(
    units: Option<&Units>,
    unit: &Unit,
    local: &Local,
    (head, every): (&Head<'_>, &BTreeSet<&str>),
) -> Added {
    let homes = [local.folder.clone()];
    let code = written_path(&local.folder);
    let read = |text: &str| selector::read(text, &unit.path).ok();
    let names = |text: &str| read(text).is_some_and(|set| names_any(&set, head.paths, every));
    let inside = |text: &str| read(text).is_some_and(|set| names_any(&set, &unit.files, every));
    let mut found = Vec::new();
    let mut tell = |line: u32, says: Says| {
        found.push(Found {
            line,
            code: code.clone(),
            says,
        });
    };
    let mut nothing: Vec<(u32, &str)> = Vec::new();
    nothing.extend(
        local
            .reads
            .iter()
            .map(|(line, text)| (*line, text.as_str())),
    );
    nothing.extend(
        local
            .publishes
            .iter()
            .map(|(line, text)| (*line, text.as_str())),
    );
    for (line, path, to) in &local.publishes_to {
        nothing.push((*line, path));
        nothing.extend(to.iter().map(|text| (*line, text.as_str())));
    }
    for (line, text) in nothing {
        if !names(text) {
            tell(line, Says::MatchesNothing(echoed(text, &homes)));
        }
    }
    let mut publishes = Vec::new();
    for (line, text) in &local.publishes {
        if names(text) && !inside(text) {
            tell(
                *line,
                Says::Outside(Some(echoed(text, &homes)), unit.name.clone()),
            );
        } else {
            publishes.push(text.clone());
        }
    }
    let mut publishes_to = Vec::new();
    for (line, path, to) in &local.publishes_to {
        if names(path) && !inside(path) {
            tell(
                *line,
                Says::Outside(Some(echoed(path, &homes)), unit.name.clone()),
            );
        } else {
            publishes_to.push((path.clone(), to.clone()));
        }
    }
    let rules = local
        .given
        .iter()
        .filter_map(|given| given.made(&unit.name, &unit.path))
        .collect();
    let merged = units.map(|units| {
        let mut merged = units.clone();
        merged.beside = Some(Beside {
            folder: local.folder.clone(),
            reads: units.reads.len(),
            publishes: units.publishes.len(),
            publishes_to: units.publishes_to.len(),
        });
        merged
            .reads
            .extend(local.reads.iter().map(|(_, text)| text.clone()));
        merged.publishes.extend(publishes);
        merged.publishes_to.extend(publishes_to);
        merged
    });
    (merged, rules, found)
}

/// Adds to `locals` and `found` each local file of `declarations` whose
/// folder is none of `homes`, the paths of the units made: told
/// `not_a_unit`, and named with no unit (15.1).
pub(super) fn unplaced(
    declarations: &super::read::Declarations,
    homes: &[&str],
    (locals, found): (&mut Vec<Placed>, &mut BTreeSet<Found>),
) {
    for local in &declarations.locals {
        if !homes.contains(&local.folder.as_str()) {
            found.insert(not_a_unit(local));
            let grants = local.reads.len() + local.publishes.len() + local.publishes_to.len();
            locals.push((local.file.clone(), Vec::new(), Vec::new(), grants));
        }
    }
}

/// Returns the finding of `local`, which stands in a folder that is no
/// unit (15.1).
fn not_a_unit(local: &Local) -> Found {
    let folder = written_path(&local.folder);
    Found {
        line: 1,
        code: folder.clone(),
        says: Says::NotAUnit(folder),
    }
}
