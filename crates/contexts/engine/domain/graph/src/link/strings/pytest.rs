// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that a child pytest loads by the items that it is given
//! (2.88 of `docs/spec/graph.md`): a file that an item names, and each test
//! module and conftest beneath a folder that one names, each item read
//! from the codebase's top and from each project's folder, the first that
//! holds it, since the folder that the program runs in is not worked out.

use std::collections::BTreeSet;

use crate::kind::{CONFTEST_FILE, test_module};
use crate::link::codebase::TOP;
use crate::link::read::Linking;
use crate::roots::Found;

/// The option of pytest's that collects every module beneath a folder that
/// it is given, and not its tests alone.
const DOCTESTS: &str = "--doctest-modules";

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

/// Returns each path that a child pytest given `items` reads a file or a
/// folder at, from the top and from each project's folder, each written
/// from the top after a `/`, as the names asked keep it: a file added or
/// removed at one of them, or beneath one, moves what the program loads.
pub(super) fn asked(linking: &Linking<'_, '_>, items: &[String]) -> BTreeSet<String> {
    let mut bases = vec![""];
    if let Found::Projects(projects) = linking.codebase.found {
        let folders = projects.iter().map(|(folder, _)| folder.as_str());
        bases.extend(folders.filter(|folder| *folder != TOP));
    }
    let paths = items.iter().filter(|item| *item != DOCTESTS);
    let paths = paths.filter_map(|item| plain(item));
    paths
        .flat_map(|path| {
            bases.iter().map(move |base| {
                if base.is_empty() {
                    format!("/{path}")
                } else {
                    format!("/{base}/{path}")
                }
            })
        })
        .collect()
}

/// Returns the files that a child pytest given `items`, run by the file at
/// `file`, loads, but that file: for each item that a file or a folder
/// bears, read from the top and then from each project's folder, the first
/// that bears it, that file, or each test module and conftest beneath that
/// folder, every module beneath it where `--doctest-modules` is among the
/// items; and whether some item names a file or a folder so, since one
/// that none does is an option's value, or a path in a folder that the
/// program runs in and that is not worked out.
pub(super) fn ran(
    linking: &Linking<'_, '_>,
    file: usize,
    items: &[String],
) -> (BTreeSet<usize>, bool) {
    let mut bases = vec![""];
    if let Found::Projects(projects) = linking.codebase.found {
        let folders = projects.iter().map(|(folder, _)| folder.as_str());
        bases.extend(folders.filter(|folder| *folder != TOP));
    }
    let doctests = items.iter().any(|item| item == DOCTESTS);
    let index = linking.lookups.index();
    let mut files = BTreeSet::new();
    let mut named = false;
    for item in items.iter().filter(|item| *item != DOCTESTS) {
        let found = plain(item).and_then(|path| {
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
                    test_module(path)
                        || path.rsplit('/').next() == Some(CONFTEST_FILE)
                        || doctests
                            && std::path::Path::new(path)
                                .extension()
                                .is_some_and(|extension| extension == "py")
                });
                (!beneath.is_empty()).then(|| collected.map(|(_, place)| *place).collect())
            })
        });
        if let Some(found) = found {
            files.extend(found);
            named = true;
        }
    }
    files.remove(&file);
    (files, named)
}
