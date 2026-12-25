// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a caller asks of the root packages of a file of contracts beside their verdicts: the files that grimp reads of them, on which every answer rests, and, where one is not found, the roots that find it (5.5 and 2.7 of `docs/spec/compat.md`).

use std::collections::BTreeSet;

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

/// Returns the roots under which every root package of `options` is found
/// in `graph`, where the folders `folders`, its roots, lack one: one folder
/// more, alone where it finds them all, and else after `folders`. None
/// where no root package is missing, and none where no folder does so or
/// more than one does, since which of them is meant is not known.
#[must_use]
pub fn roots_that_find<R: Role>(
    graph: &Graph<'_, R>,
    folders: &[String],
    options: &Options,
) -> Option<Vec<String>> {
    let (paths, packages) = (Paths::of(graph), options.roots());
    let mut every = packages.iter();
    let missing = every.find(|package| !paths.names(folders, package))?;
    let mut roots = paths.holding(missing).into_iter().filter_map(|folder| {
        let alone = vec![folder.clone()];
        let after = folders.iter().cloned().chain([folder]).collect();
        let mut tried = [alone, after].into_iter();
        tried.find(|roots| paths.finds(roots, &packages))
    });
    let found = roots.next()?;
    roots.next().is_none().then_some(found)
}
