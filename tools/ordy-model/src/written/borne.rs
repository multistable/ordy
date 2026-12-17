// SPDX-License-Identifier: MIT OR Apache-2.0
//! The dotted names that several files of a codebase bear, each with its files and with which of the two ways it is (2.53 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};

use crate::graph::File;

use super::codebase::Codebase;
use super::lookup::{Kind, Lookup};
use super::names::module_name;

/// How several files come to bear one name (2.53).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Way {
    /// They are the `__init__.py` files of one namespace package.
    NamespacePackage,
    /// They are a regular package or a module that several projects each
    /// hold.
    SeveralProjects,
}

/// A dotted name that several files bear (2.53).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Borne {
    /// Which of the two ways of 2.53 it is.
    pub way: Way,
    /// The files that bear the name, in the order of their paths.
    pub files: Vec<File>,
}

/// Returns whether `name` is, for the file `file` of `codebase`, a
/// namespace package of which several portions hold an `__init__.py`
/// (2.53): on an order that is allowed for the name and counts for the
/// file, the name gives an `__init__.py` that extends its path, and two
/// or more of the package's portions hold one.
fn of_several_files(name: &str, file: &str, codebase: &Codebase) -> bool {
    let parts: Vec<&str> = name.split('.').collect();
    let lookup = Lookup::of(file, codebase);
    let outcomes = lookup.outcomes(&parts);
    let walker = lookup.walker(&outcomes.allowed);
    outcomes.ways.iter().any(|way| {
        let extends = matches!(way.taken.last(), Some(Some((Kind::Extends, _))));
        !way.lacks && extends && walker.with_a_file(way) > 1
    })
}

/// Returns each dotted name that several files of `codebase` bear, with
/// those files in the order of their paths and with which way it is
/// (2.53): a file bears its module name (1.10, 1.11), and the files of
/// one name are the `__init__.py` files of a namespace package where,
/// for one of them, the name is a namespace package of which several
/// portions hold an `__init__.py`, and a regular package or a module of
/// several projects otherwise.
pub(super) fn borne(codebase: &Codebase) -> BTreeMap<String, Borne> {
    let mut bearers: BTreeMap<String, BTreeSet<&File>> = BTreeMap::new();
    for file in &codebase.files {
        if let Some(name) = module_name(file, codebase) {
            bearers.entry(name).or_default().insert(file);
        }
    }
    bearers
        .into_iter()
        .filter(|(_, files)| files.len() > 1)
        .map(|(name, files)| {
            let together = files
                .iter()
                .any(|file| of_several_files(&name, file, codebase));
            let way = if together {
                Way::NamespacePackage
            } else {
                Way::SeveralProjects
            };
            let files = files.into_iter().cloned().collect();
            (name, Borne { way, files })
        })
        .collect()
}
