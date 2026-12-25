// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a caller asks of the root packages of a file of contracts beside their verdicts: the files that grimp reads of them, on which every answer rests, and, where one is not found, the roots that find it (5.5 and 2.7 of `docs/spec/compat.md`).

use std::collections::BTreeSet;
use std::slice::from_ref;

use graph::{Graph, Role};

use super::finder::{Paths, Table};
use crate::options::Options;

/// Returns the path of each file of `graph` that grimp reads of the root
/// packages of `options`, on the path of the folders `folders`: the files
/// of its modules.
///
/// # Errors
///
/// Why no contract is checked, as [`check`](crate::check()) says it.
pub fn read_files<'bytes, R: Role>(
    graph: &Graph<'bytes, R>,
    folders: &[String],
    options: &Options,
) -> Result<BTreeSet<&'bytes str>, String> {
    let table = Table::of(graph, folders, &options.roots());
    let table = table.map_err(|unbuilt| unbuilt.to_string())?;
    let files = table.names.keys();
    Ok(files.filter_map(|file| graph.path(*file)).collect())
}

/// What is known of the roots under which every root package is found, where those of a codebase lack one that a folder of it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Roots {
    /// These find them all, and no other folder does: one folder alone, or else the codebase's roots and then that folder.
    Found(Vec<String>),
    /// No one folder more finds them all, or more than one does, and which of them is meant is not known.
    Unsure,
}

/// Returns what is known of the roots under which every root package of
/// `options` is found in `graph`, where the folders `folders`, its roots,
/// lack one. None where no root package is missing, and none where no
/// folder of the codebase holds one that is.
#[must_use]
pub fn roots_that_find<R: Role>(
    graph: &Graph<'_, R>,
    folders: &[String],
    options: &Options,
) -> Option<Roots> {
    let (paths, packages) = (Paths::of(graph), options.roots());
    let holding = |package: &String| {
        let mut holding = paths.holding(package);
        holding.retain(|folder| paths.finds(from_ref(folder), from_ref(package)));
        holding
    };
    let missing = packages
        .iter()
        .filter(|package| !paths.names(folders, package));
    let held: Vec<BTreeSet<String>> = missing.map(holding).collect();
    if held.iter().any(BTreeSet::is_empty) {
        return None;
    }
    let mut roots = held.first()?.iter().filter_map(|folder| {
        let alone = vec![folder.clone()];
        let after = folders.iter().chain([folder]).cloned().collect();
        let mut tried = [alone, after].into_iter();
        tried.find(|roots| paths.finds(roots, &packages))
    });
    Some(match (roots.next(), roots.next()) {
        (Some(found), None) => Roots::Found(found),
        _ => Roots::Unsure,
    })
}
