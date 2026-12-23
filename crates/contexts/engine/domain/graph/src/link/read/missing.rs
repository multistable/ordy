// SPDX-License-Identifier: MIT OR Apache-2.0
//! The missing imports that linking keeps once every file is read: each
//! installed where a file on its way reaches at import one that installs
//! names (2.62), ignored at the least path at which its file would stand
//! that a rule ignores (2.68), and an extension module where a stub or a
//! Cython source declares one where its file would stand (2.90 of
//! `docs/spec/graph.md`).

use std::collections::BTreeMap;

use super::super::fold::Pending;
use super::declaring::Declaring;
use crate::build::Builder;
use crate::edge::Certainty;
use crate::graph::Fails;

/// Gives `builder` each missing import of `pending`: installed where a
/// file on its way reaches at import one that installs names, `installs`
/// saying which files do and `at_import` holding the edges at import, each
/// a file's place and its target's; ignored where `ignored` ignores a
/// path at which its file would stand, `paths` giving each file's path by
/// its place and each path asked once; and an extension module where
/// `declaring` declares one where its file would stand.
pub(super) fn put<'paths>(
    builder: &mut Builder,
    pending: Vec<Pending>,
    (installs, at_import): (Vec<bool>, &[(usize, usize)]),
    paths: &dyn Fn(usize) -> Option<&'paths str>,
    (ignored, declaring): (&dyn Fn(&str) -> bool, &Declaring<'_>),
) {
    let tainted = tainted(installs, at_import);
    // Each path is asked once, whichever missing imports would have
    // their file there.
    let mut answers: BTreeMap<String, bool> = BTreeMap::new();
    for missing in pending {
        let Some(path) = paths(missing.file) else {
            continue;
        };
        let installed = missing
            .on_the_way
            .iter()
            .any(|file| tainted.get(*file).copied().unwrap_or(false));
        let mut asked = |at: &String| {
            *answers
                .entry(at.clone())
                .or_insert_with(|| ignored(at.as_str()))
        };
        let files = missing.would_be.iter().flat_map(|at| {
            let module = format!("{at}.py");
            [module, format!("{at}/__init__.py")]
        });
        let at = files.filter(|at| asked(at)).min();
        if let Some(at) = &at {
            builder.ignored_at(path, &missing.name, missing.loads, at);
        }
        // A Cython source in any folder is before a stub alone, and a stub
        // before nothing.
        let each = missing.would_be.iter().map(|at| declaring.declares(at));
        let fails = Fails {
            installed,
            declared: each.max().unwrap_or_default(),
            certainty: if at.is_some() {
                Certainty::Possible
            } else {
                Certainty::Certain
            },
            ..missing.fails
        };
        builder.missing(path, &missing.name, missing.loads, missing.line, fails);
    }
}

/// Returns, for each file by its place, whether it reaches at import a
/// file that installs names, itself among them (2.62): one walk back from
/// the installers, `installs` saying which files are, over the edges at
/// import `at_import`, each a file's place and its target's.
fn tainted(installs: Vec<bool>, at_import: &[(usize, usize)]) -> Vec<bool> {
    let mut back: Vec<Vec<usize>> = vec![Vec::new(); installs.len()];
    for (from, to) in at_import {
        if let Some(sources) = back.get_mut(*to) {
            sources.push(*from);
        }
    }
    let mut waiting: Vec<usize> = (0..installs.len())
        .filter(|file| installs.get(*file).copied().unwrap_or(false))
        .collect();
    let mut tainted = installs;
    while let Some(file) = waiting.pop() {
        for source in back.get(file).into_iter().flatten() {
            if let Some(slot) = tainted.get_mut(*source)
                && !*slot
            {
                *slot = true;
                waiting.push(*source);
            }
        }
    }
    tainted
}
