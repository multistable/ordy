// SPDX-License-Identifier: MIT OR Apache-2.0
//! The modules of the head that import-linter reads, each with its file, taken from the walk by which compat itself names them (3.5 of `docs/spec/compat.md`), so that a file frozen names the modules that it is judged on, such as `app.migrations.0001_initial`, which no import statement names.

use std::collections::BTreeSet;

use graph::{Graph, Role};

use super::{own, stem};
use crate::table::{Table, walked};

/// Returns the top-level package of `module`, the module of the file
/// `path`, and the folder that holds that package: none where the module is
/// of one file at the top, or its parts are not its path's last.
pub(super) fn package<'m>(path: &str, module: &'m str) -> Option<(&'m str, String)> {
    let top = module.split('.').next().unwrap_or(module);
    if !module.contains('.') && !own(path) {
        return None;
    }
    let parts: Vec<&str> = stem(path).split('/').collect();
    let cut = (parts.len() + 1).checked_sub(module.split('.').count())?;
    if parts.get(cut.checked_sub(1)?) != Some(&top) {
        return None;
    }
    Some((top, parts.get(..cut)?.join("/")))
}

/// Returns the modules that import-linter reads of `graph` where each
/// top-level package of it is a root package: a package found by the files
/// that the graph names below it, in the folder that holds them, since a
/// freezing is not given the folders of the roots' path; a file of two such
/// packages, of which one's folder holds the other's, by the inner.
pub(super) fn read<R: Role>(graph: &Graph<'_, R>) -> Table<R> {
    let packages: BTreeSet<(String, &str)> = graph
        .files()
        .filter_map(|file| package(graph.path(file)?, graph.module(file)?))
        .map(|(top, folder)| (folder, top))
        .collect();
    let inner_first = packages.iter().rev();
    walked(
        graph,
        inner_first.map(|(folder, top)| (*top, folder.as_str())),
    )
}
