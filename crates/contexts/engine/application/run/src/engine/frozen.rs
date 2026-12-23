// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase as read, linked under its roots and frozen, with what it says beside its facts and what linking found: the step that every graph that is not taken goes through.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use graph::{BuildError, Builder, Declaring, Snapshot, Spread, extends_its_path};
use ports::{Ignoring, TreeError, TreePath};

use super::building::{not_read, unbuilt};
use crate::build::{self, AsRead, IgnoredAt, Layer, Linked, Said};
use crate::question::Unanswered;

/// Returns the graph that `builder` holds, frozen and opened to be asked:
/// the one place where a graph is opened, so that a graph kept between
/// questions changes this alone.
///
/// # Errors
///
/// The [`BuildError`] of a content that makes no graph.
pub(super) fn opened(builder: Builder) -> Result<Snapshot, BuildError> {
    builder.freeze()
}

/// Which paths the tree's own rules ignore, as the tree answers.
type Ignores<'t> = &'t dyn Fn(&TreePath) -> Result<Option<Ignoring>, TreeError>;

/// Returns the graph of the codebase `read` from the files under `folder`, frozen, linked under the roots `given`, or under those that its projects state or that are inferred from them where none is given, each path ignored that `rules` ignores and each extension module declared that `declaring` declares, its files' statements read in pieces on `spread`, with what the codebase says beside its facts and what linking found.
///
/// # Errors
///
/// [`Unanswered::Unbuilt`], when the codebase has no roots for a fault of
/// the engine's own, a root given that holds no file or a project's folder
/// found twice, neither of which a command line gives, or when what it
/// links makes no graph.
pub(super) fn frozen(
    folder: &str,
    read: &AsRead,
    given: &[String],
    (rules, declaring): (Ignores<'_>, &Declaring<'_>),
    spread: &impl Spread,
) -> Result<(Snapshot, Said, Linked), Unanswered> {
    let files: Vec<&str> = read.files.iter().map(|(path, _)| path.as_str()).collect();
    let found = build::roots_found(&files, &read.projects, given)
        .map_err(|unfound| unbuilt(folder, &unfound))?;
    // Linking asks of each path once; the first refusal of the tree's is
    // the run's, once linking is done.
    let answers: RefCell<BTreeMap<String, Ignoring>> = RefCell::default();
    let failed: RefCell<Option<TreeError>> = RefCell::default();
    let ignored = |path: &str| {
        let Ok(asked) = TreePath::new(path.as_bytes().to_vec()) else {
            return false;
        };
        match rules(&asked) {
            Ok(Some(rule)) => {
                answers.borrow_mut().insert(path.to_owned(), rule);
                true
            }
            Ok(None) => false,
            Err(error) => {
                failed.borrow_mut().get_or_insert(error);
                false
            }
        }
    };
    let builder = build::linked(read, &found, (&ignored, declaring), spread)
        .map_err(|twice| unbuilt(folder, &twice))?;
    if let Some(error) = failed.into_inner() {
        return Err(not_read(folder, error.into()));
    }
    let answers = answers.into_inner();
    let ignored = builder.ignored().into_iter().filter_map(|each| {
        let by = answers.get(&each.at)?.clone();
        Some(IgnoredAt {
            file: each.file,
            name: each.name,
            loads: each.loads,
            at: each.at,
            by,
        })
    });
    let ignored = ignored.collect();
    let statements = builder.statements();
    let unresolved = builder.unresolved_calls();
    let mut paths = files;
    paths.sort_unstable();
    paths.dedup();
    // A codebase whose names asked the bytes do not count keeps none, and a change against it is linked whole.
    let extending: BTreeSet<String> = read
        .files
        .iter()
        .filter(|(path, facts)| path.ends_with("__init__.py") && extends_its_path(facts))
        .map(|(path, _)| path.clone())
        .collect();
    let layer = builder
        .asks_written(&paths)
        .map_or_default(|asks| Layer::of(&asks, &extending));
    let snapshot = opened(builder).map_err(|refused| unbuilt(folder, &refused))?;
    let linked = Linked {
        found,
        statements,
        ignored,
        layer,
    };
    Ok((snapshot, read.said(unresolved), linked))
}

/// Returns the graph `alike`, which the last run of the tree's place linked from a codebase that linking reads alike to `read`, the codebase read from the files under `folder` now, as [`frozen`] would link it again: its snapshot and what linking found, its roots found anew under the roots `given`, or under those that its projects state or that are inferred from them where none is given, with what `read` says beside its facts.
///
/// # Errors
///
/// Those of [`frozen`], where the codebase has no roots.
pub(super) fn again(
    folder: &str,
    read: &AsRead,
    given: &[String],
    alike: build::Alike,
) -> Result<(Snapshot, Said, Linked), Unanswered> {
    let files: Vec<&str> = read.files.iter().map(|(path, _)| path.as_str()).collect();
    let found = build::roots_found(&files, &read.projects, given)
        .map_err(|unfound| unbuilt(folder, &unfound))?;
    let linked = Linked {
        found,
        statements: alike.statements,
        ignored: alike.ignored,
        layer: alike.layer,
    };
    Ok((alike.snapshot, read.said(alike.unresolved), linked))
}

/// Returns the profile of the codebase `read` from the files at `revision` under `folder`, as [`frozen`] links it, with no graph kept or taken: what the tests ask of a codebase that no tree gives.
///
/// # Errors
///
/// Those of [`frozen`].
#[cfg(test)]
pub(super) fn answered(
    folder: &str,
    read: &AsRead,
    given: &[String],
    revision: ports::Revision,
) -> Result<crate::profile::Profile, Unanswered> {
    let (ignored, declaring) = (|_: &TreePath| Ok(None), Declaring::default());
    let (snapshot, said, linked) =
        frozen(folder, read, given, (&ignored, &declaring), &graph::InTurn)?;
    Ok(build::profiled(&snapshot, &said, &linked, revision))
}
