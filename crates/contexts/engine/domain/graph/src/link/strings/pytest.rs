// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that a child pytest loads by the paths that it is given
//! (2.88 of `docs/spec/graph.md`): a file that a path names, and each test
//! module and conftest beneath a folder that one names, each path read
//! from the codebase's top and from each project's folder, the first that
//! holds it, since the folder that the program runs in is not worked out.

use std::collections::BTreeSet;

use crate::kind::{CONFTEST_FILE, test_module};
use crate::link::codebase::TOP;
use crate::link::read::Linking;
use crate::roots::Found;

/// Returns `path` with each leading `./` and a trailing `/` taken off;
/// none where it starts at the system's root or climbs by `..`, which no
/// folder of the codebase is read from.
fn plain(path: &str) -> Option<&str> {
    let mut path = path.trim_end_matches('/');
    while let Some(rest) = path.strip_prefix("./") {
        path = rest;
    }
    let climbs = path.split('/').any(|part| part == "..");
    (!path.is_empty() && !path.starts_with('/') && !climbs).then_some(path)
}

/// Returns the files that a child pytest given `paths`, run by the file at
/// `file`, loads, but that file: for each path, the file that it names or
/// each test module and conftest beneath the folder that it names, read
/// from the top and then from each project's folder, the first that holds
/// it; and whether every path names a file or a folder so.
pub(super) fn ran(
    linking: &Linking<'_, '_>,
    file: usize,
    paths: &[String],
) -> (BTreeSet<usize>, bool) {
    let mut bases = vec![""];
    if let Found::Projects(projects) = linking.codebase.found {
        let folders = projects.iter().map(|(folder, _)| folder.as_str());
        bases.extend(folders.filter(|folder| *folder != TOP));
    }
    let index = linking.lookups.index();
    let mut files = BTreeSet::new();
    let mut every = true;
    for path in paths {
        let found = plain(path).and_then(|path| {
            bases.iter().find_map(|base| {
                let at = if base.is_empty() {
                    path.to_owned()
                } else {
                    format!("{base}/{path}")
                };
                if let Some(one) = index.first(&at) {
                    return Some(vec![one]);
                }
                let beneath = index.beneath(&at);
                let collected = beneath.iter().filter(|(path, _)| {
                    test_module(path) || path.rsplit('/').next() == Some(CONFTEST_FILE)
                });
                (!beneath.is_empty()).then(|| collected.map(|(_, place)| *place).collect())
            })
        });
        match found {
            Some(found) => files.extend(found),
            None => every = false,
        }
    }
    files.remove(&file);
    (files, every)
}
