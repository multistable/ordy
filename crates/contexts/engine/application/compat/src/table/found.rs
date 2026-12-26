// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a caller asks of the root packages of a file of contracts beside their verdicts: the files that grimp reads of them, on which every answer rests (5.5 of `docs/spec/compat.md`).

use std::collections::BTreeSet;

use graph::{Graph, Role};

use super::finder::Table;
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
