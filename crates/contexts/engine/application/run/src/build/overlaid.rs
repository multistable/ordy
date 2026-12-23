// SPDX-License-Identifier: MIT OR Apache-2.0
//! A head's graph written from its base's, where the change between them is one that the base's layer of names answers: the files that the change may move relinked on the head from their facts, read alone, the files removed taken away and the names that moved given, over the base's graph; or why the head is linked whole instead.
//!
//! The head written so is the head linked whole, byte for byte, as the
//! graph's tests hold; what the codebase says beside it is the base's,
//! with each file that the change touches or relinks read again. Its
//! statement counts and its missing imports at ignored paths are the
//! base's, which no answer of a change reads, so a head written so is
//! never kept.

use std::collections::{BTreeMap, BTreeSet};

use facts::Facts;
use graph::{
    Declaring, Found, Graph, Head, Moves, NameLayer, PathChange, Relinked, Relinking, Rows,
    Snapshot, UnresolvedCall, Within, basedirs, extends_its_path, head_overlay, kind, moves,
    names_moved,
};
use ports::{Cache, Changes, Parser, Projects, ReadThrough, Tree, TreePath};

use super::facts::{Read, ahead};
use super::kept::{LAZY, Layer};
use super::link::{Linked, roots_found};
use super::listed::{Listed, Said, Wanted, beside};
use super::read::Stated;
use super::readers::Readers;

/// How the head's files are read: by a parser, from a cache where one is
/// given, on the engine's readers.
type Reading<'r, P, C> = (&'r P, Option<&'r C>, &'r Readers);

/// The files relinked on the head, with those of them given their edges
/// beside their own and the files added, whose edges into them they gain.
type Beside<'b> = (
    &'b BTreeSet<&'b str>,
    (&'b BTreeSet<&'b str>, &'b BTreeSet<&'b str>),
);

/// What a head is written from: its base's graph, what the base's codebase
/// says beside it and what linking found of it.
pub(crate) struct Base<'b> {
    /// The base's graph.
    pub(crate) snapshot: &'b Snapshot,
    /// What the base's codebase says beside its facts.
    pub(crate) said: &'b Said,
    /// What linking found of the base, its layer of names among it.
    pub(crate) linked: &'b Linked,
}

/// Why a head is linked whole rather than written from its base: each a
/// case that the base's layer of names does not answer, or a refusal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Whole {
    /// The base keeps no layer of names, or its layer breaks its seal.
    NoLayer,
    /// The change adds, removes or changes a link, or a file that a path
    /// through a link reads, on either side.
    Links,
    /// A project's file was added, removed or changed, or what one states
    /// differs from the base's, as the head's standing paths and what
    /// stands beside it read it.
    Projects,
    /// The roots found of the head are not the base's.
    Roots,
    /// The change adds, removes or moves a path that may declare an
    /// extension module, a stub or a Cython source, on which whether a
    /// missing import of a file that is not relinked is one may turn
    /// (2.90 of `docs/spec/graph.md`).
    ExtensionModules,
    /// The bytes of a file that the head is written from could not be read.
    Unread,
    /// Relinking or the overlay refused, or the rounds came to no end.
    Refused,
}

impl Whole {
    /// Returns the word of why the head is linked whole, as a count of the
    /// heads that a run had says it.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            Self::NoLayer => "no layer",
            Self::Links => "links",
            Self::Projects => "projects",
            Self::Roots => "roots",
            Self::ExtensionModules => "extension modules",
            Self::Unread => "unread",
            Self::Refused => "refused",
        }
    }
}

/// Returns the head's graph written from `base`: the head the tree `tree`,
/// listed as `listed` through `through`, the change from the base
/// `changes`, its files read by `parser`, from `cache` where it keeps them,
/// on `readers`, its projects' files by `projects`, under the roots
/// `given`; with what its codebase says beside its facts and what linking
/// found of it.
///
/// # Errors
///
/// [`Whole`], why the head is linked whole instead.
pub(crate) fn overlaid<T: Tree + Sync>(
    (tree, listed, through): (&T, &Listed<'_>, &ReadThrough<'_>),
    base: &Base<'_>,
    changes: &Changes,
    (parser, cache, readers): (&(impl Parser + Sync), Option<&impl Cache>, &Readers),
    (projects, given): (&impl Projects, &[String]),
) -> Result<(Snapshot, Said, Linked), Whole> {
    let graph: Graph<'_, Head> = Graph::of(base.snapshot);
    let bytes_of = listed.bytes_of();
    if links_moved(&bytes_of, base.said, changes) {
        return Err(Whole::Links);
    }
    if declaring_moved(changes) {
        return Err(Whole::ExtensionModules);
    }
    let of: BTreeMap<&str, &TreePath> = bytes_of
        .iter()
        .map(|(path, of)| (path.as_str(), of))
        .collect();
    let base_paths: Vec<&str> = graph.files().filter_map(|file| graph.path(file)).collect();
    let (asks, extending) = base.linked.layer.read(&base_paths).ok_or(Whole::NoLayer)?;
    if projects_moved(listed, base.said, changes)
        || projects_read((tree, listed, through), projects)? != base.said.projects
    {
        return Err(Whole::Projects);
    }
    let head_paths: Vec<&str> = bytes_of.iter().map(|(path, _)| path.as_str()).collect();
    let found = roots_found(&head_paths, &base.said.projects, given).map_err(|_| Whole::Roots)?;
    if found != base.linked.found {
        return Err(Whole::Roots);
    }
    let before: BTreeSet<&str> = base_paths.iter().copied().collect();
    let after: BTreeSet<&str> = head_paths.iter().copied().collect();
    let other_bytes: BTreeSet<&str> = changes.changed.iter().filter_map(TreePath::text).collect();
    let edited: BTreeSet<&str> = before
        .intersection(&after)
        .copied()
        .filter(|path| other_bytes.contains(path))
        .collect();
    let roots: Vec<String> = found.roots().into_iter().map(|root| root.folder).collect();
    let roots: Vec<&str> = roots.iter().map(String::as_str).collect();
    let basedirs = basedirs(&before);
    let layer = NameLayer {
        roots: &roots,
        basedirs: &basedirs,
        asks: &asks,
    };
    let change = PathChange {
        base: &before,
        head: &after,
        edited: &edited,
    };
    let Moves { whole, beside } = moves(&change, &layer, &graph);
    let added: BTreeSet<&str> = after.difference(&before).copied().collect();
    let mut linking: BTreeSet<&str> = added.iter().chain(&edited).copied().collect();
    linking.extend(whole.iter().chain(&beside).map(String::as_str));
    let opened: BTreeSet<&str> = beside.iter().map(String::as_str).collect();
    let mut read: BTreeMap<String, Facts> = BTreeMap::new();
    let wanted: Vec<&str> = linking.iter().copied().collect();
    read_facts((tree, &of), (parser, cache, readers), &wanted, &mut read)?;
    let extending = extending_on_the_head(&extending, (&before, &after), &edited, &read);
    let files = head_paths.iter().map(|path| (*path, kind(path))).collect();
    let relinking = Relinking::of(files, &found, LAZY, &|path| extending.contains(path))
        .map_err(|_| Whole::Refused)?;
    let relinking = (&relinking, (&linking, (&opened, &added)));
    let declaring = Declaring::of(listed.standing.iter().map(String::as_str));
    let head = ((tree, &declaring), &of);
    let rows = relinked(relinking, head, (parser, cache, readers), &mut read)?;
    let moved = names_moved(&change, &layer, &projects_of(&found));
    let within = moved.as_ref().map_or(Within::Every, Within::Moved);
    let table = relinking.0.table(within);
    let removed: BTreeSet<&str> = before.difference(&after).copied().collect();
    let snapshot = written(&graph, (&rows, &beside, &removed), (&table, within))?;
    let said = said_of(listed, base.said, (&removed, &edited), (&read, &rows));
    let linked = Linked {
        found,
        statements: base.linked.statements.clone(),
        ignored: base.linked.ignored.clone(),
        layer: Layer::default(),
    };
    Ok((snapshot, said, linked))
}

#[cfg(test)]
thread_local! {
    /// Whether this thread's overlays are refused, as a test asks.
    static REFUSING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Returns what `run` gives with this thread's overlays refused: a test's
/// way to a written head that the overlay refuses, which no change of a
/// codebase linked as this build links it reaches.
#[cfg(test)]
pub(crate) fn refusing_overlays<T>(run: impl FnOnce() -> T) -> T {
    REFUSING.with(|refused| refused.set(true));
    let ran = run();
    REFUSING.with(|refused| refused.set(false));
    ran
}

/// Returns the head written over `graph`, the base's, with each file of
/// `rows` relinked, those of `beside` given their edges beside their own,
/// each of `removed` removed, and the names of `table` that `within`
/// holds.
///
/// # Errors
///
/// [`Whole::Refused`], where the overlay refuses.
fn written(
    graph: &Graph<'_, Head>,
    (rows, beside, removed): (&BTreeMap<String, Rows>, &BTreeSet<String>, &BTreeSet<&str>),
    (table, within): (&BTreeMap<String, graph::Gives>, Within<'_>),
) -> Result<Snapshot, Whole> {
    #[cfg(test)]
    if REFUSING.with(std::cell::Cell::get) {
        return Err(Whole::Refused);
    }
    let overlay = head_overlay(graph, (rows, beside, removed), (table, within))
        .map_err(|_| Whole::Refused)?;
    graph.overlaid(&overlay).map_err(|_| Whole::Refused)
}

/// Returns the folder of each project that `found` reads, none where the
/// roots were given.
fn projects_of(found: &Found) -> Vec<&str> {
    match found {
        Found::Projects(projects) => projects.iter().map(|(folder, _)| folder.as_str()).collect(),
        Found::Given(_) => Vec::new(),
    }
}

/// Returns what each project's file of the head `tree`, listed as `listed`
/// through `through`, states, read by `projects` with the head's standing
/// paths and what stands beside it, as the build reads it.
///
/// # Errors
///
/// [`Whole::Unread`], where a project's file cannot be read.
fn projects_read(
    (tree, listed, through): (&impl Tree, &Listed<'_>, &ReadThrough<'_>),
    projects: &impl Projects,
) -> Result<Vec<Stated>, Whole> {
    let mut stated = Vec::new();
    for wanted in &listed.wanted {
        if let Wanted::Project { folder, file, path } = wanted {
            let bytes = tree.bytes(path).map_err(|_| Whole::Unread)?;
            let beside = beside(through, folder);
            let reading = projects.reading(folder, &bytes, &listed.standing, &beside);
            stated.push(Stated {
                folder: folder.clone(),
                file: file.clone(),
                reading,
            });
        }
    }
    Ok(stated)
}

/// Returns whether a project's file moved between the base, whose
/// codebase says `said`, and the head, listed as `listed`: added, removed
/// or changed by `changes`, or listed on one side alone.
fn projects_moved(listed: &Listed<'_>, said: &Said, changes: &Changes) -> bool {
    let project = |path: &TreePath| path.as_bytes().ends_with(b"pyproject.toml");
    let moved = changes
        .moved
        .iter()
        .flat_map(|moved| [&moved.from, &moved.to]);
    let touched = changes
        .added
        .iter()
        .chain(&changes.removed)
        .chain(&changes.changed);
    if touched.chain(moved).any(project) {
        return true;
    }
    let head: BTreeSet<&[u8]> = listed
        .projects()
        .into_iter()
        .map(TreePath::as_bytes)
        .collect();
    let base: BTreeSet<&[u8]> = said
        .projects
        .iter()
        .map(|project| project.file.as_bytes())
        .collect();
    head != base
}

/// Returns whether `changes` adds, removes or moves a path that may
/// declare an extension module (2.90 of `docs/spec/graph.md`).
fn declaring_moved(changes: &Changes) -> bool {
    let moved = changes
        .moved
        .iter()
        .flat_map(|moved| [&moved.from, &moved.to]);
    let paths = changes.added.iter().chain(&changes.removed).chain(moved);
    !Declaring::of(paths.filter_map(TreePath::text)).is_empty()
}

/// Reads into `read` the facts of each file at `paths` that it does not
/// hold, from the head `tree`, by `parser`, from `cache` where it keeps
/// them, on `readers`.
///
/// # Errors
///
/// [`Whole::Unread`], where the bytes of a file cannot be read, or where
/// the system gave no thread to read them on: the head is then linked
/// whole, which says why.
fn read_facts(
    (tree, of): (&(impl Tree + Sync), &BTreeMap<&str, &TreePath>),
    (parser, cache, readers): (&(impl Parser + Sync), Option<&impl Cache>, &Readers),
    paths: &[&str],
    read: &mut BTreeMap<String, Facts>,
) -> Result<(), Whole> {
    let wanted: Vec<(&str, &TreePath)> = paths
        .iter()
        .filter(|path| !read.contains_key(**path))
        .filter_map(|path| Some((*path, *of.get(path)?)))
        .collect();
    let files: BTreeSet<&TreePath> = wanted.iter().map(|(_, of)| *of).collect();
    let files: Vec<&TreePath> = files.into_iter().collect();
    let facts =
        ahead(tree, parser, &files, readers, cache, &mut Read::new()).map_err(|_| Whole::Unread)?;
    for (path, of) in wanted {
        let facts = facts.get(of).ok_or(Whole::Unread)?;
        let facts = facts.as_ref().map_err(|_| Whole::Unread)?;
        read.insert(path.to_owned(), facts.clone());
    }
    Ok(())
}

/// Returns whether the change `changes` adds, removes or changes a link,
/// or a file that a path through a link reads: a path of it that is the
/// path of a file of the head, listed as `bytes_of`, or of the base, whose
/// codebase says `said`, that stands through a link, or a folder above
/// one, or the file that one reads, or a folder above that.
fn links_moved(bytes_of: &[(String, TreePath)], said: &Said, changes: &Changes) -> bool {
    let through = bytes_of.iter().chain(&said.bytes_of);
    let through: Vec<(&[u8], &[u8])> = through
        .filter(|(path, of)| path.as_bytes() != of.as_bytes())
        .map(|(path, of)| (path.as_bytes(), of.as_bytes()))
        .collect();
    if through.is_empty() {
        return false;
    }
    let under = |path: &[u8], at: &[u8]| {
        path == at || (path.starts_with(at) && path.get(at.len()) == Some(&b'/'))
    };
    let moved = changes
        .moved
        .iter()
        .flat_map(|moved| [&moved.from, &moved.to]);
    let touched = changes
        .added
        .iter()
        .chain(&changes.removed)
        .chain(&changes.changed);
    touched.chain(moved).any(|entry| {
        let entry = entry.as_bytes();
        through
            .iter()
            .any(|(path, of)| under(path, entry) || under(of, entry))
    })
}

/// Returns the `__init__.py` files of the head that extend their path:
/// those of the base, `extending`, that the head holds unedited, and each
/// that the head adds or edits whose facts, in `read`, say so.
fn extending_on_the_head<'a>(
    extending: &BTreeSet<&'a str>,
    (before, after): (&BTreeSet<&'a str>, &BTreeSet<&'a str>),
    edited: &BTreeSet<&str>,
    read: &BTreeMap<String, Facts>,
) -> BTreeSet<&'a str> {
    let kept = extending
        .iter()
        .copied()
        .filter(|path| after.contains(path) && !edited.contains(path));
    let mut on_the_head: BTreeSet<&str> = kept.collect();
    let fresh = after
        .iter()
        .copied()
        .filter(|path| !before.contains(path) || edited.contains(path));
    let fresh = fresh.filter(|path| path.ends_with("__init__.py"));
    on_the_head.extend(fresh.filter(|path| read.get(*path).is_some_and(extends_its_path)));
    on_the_head
}

/// Returns what `relinking` gives each file of `linking`, round by round,
/// each of `opened` given its edges into the files at `added` alone,
/// reading into `read` the facts of each file that a round wants from the
/// head `tree`, each path that the tree's own rules ignore ignored, and
/// each extension module that `declaring`, its paths that may declare one,
/// declares declared.
///
/// # Errors
///
/// [`Whole::Unread`] where a file's bytes cannot be read, and
/// [`Whole::Refused`] where a round wants only files already read.
fn relinked(
    (relinking, linking): (&Relinking<'_>, Beside<'_>),
    ((tree, declaring), of): (
        (&(impl Tree + Sync), &Declaring<'_>),
        &BTreeMap<&str, &TreePath>,
    ),
    reading: Reading<'_, impl Parser + Sync, impl Cache>,
    read: &mut BTreeMap<String, Facts>,
) -> Result<BTreeMap<String, Rows>, Whole> {
    let ignored = |path: &str| {
        TreePath::new(path.as_bytes().to_vec())
            .is_ok_and(|path| matches!(tree.ignored(&path), Ok(Some(_))))
    };
    loop {
        let beside = (&ignored as &dyn Fn(&str) -> bool, declaring);
        let wanted = match relinking.relink_beside(linking, &|path| read.get(path), beside) {
            Relinked::Linked(rows) => return Ok(rows),
            Relinked::Wants(wanted) => wanted,
        };
        if wanted.iter().all(|path| read.contains_key(path)) {
            return Err(Whole::Refused);
        }
        let paths: Vec<&str> = wanted.iter().map(String::as_str).collect();
        read_facts((tree, of), reading, &paths, read)?;
    }
}

/// Returns what the head's codebase, listed as `listed`, says beside its
/// facts: the base's, whose codebase says `said`, less each file that the
/// head removes or edits, with what each file that it adds or edits says
/// by its facts in `read`; and with the calls of each file relinked, by
/// `rows`, in place of the base's.
fn said_of(
    listed: &Listed<'_>,
    said: &Said,
    (removed, edited): (&BTreeSet<&str>, &BTreeSet<&str>),
    (read, rows): (&BTreeMap<String, Facts>, &BTreeMap<String, Rows>),
) -> Said {
    let gone = |path: &str| removed.contains(path) || edited.contains(path);
    let head: BTreeSet<String> = listed
        .bytes_of()
        .into_iter()
        .map(|(path, _)| path)
        .collect();
    let base: BTreeSet<&str> = said
        .bytes_of
        .iter()
        .map(|(path, _)| path.as_str())
        .collect();
    let fresh = |path: &&String| !base.contains(path.as_str()) || edited.contains(path.as_str());
    let fresh: Vec<(&String, &Facts)> = head
        .iter()
        .filter(fresh)
        .filter_map(|path| Some((path, read.get(path)?)))
        .collect();
    let patched = |held: &[String], holds: &dyn Fn(&Facts) -> bool| {
        let kept = held.iter().filter(|path| !gone(path)).cloned();
        let more = fresh.iter().filter(|(_, facts)| holds(facts));
        let mut all: Vec<String> = kept.chain(more.map(|(path, _)| (*path).clone())).collect();
        all.sort_unstable();
        all
    };
    let not_admitted = patched(&said.not_admitted, &|facts| {
        !matches!(facts.header.parse, facts::ParseStatus::Valid)
    });
    let capped = patched(&said.capped, &|facts| !facts.header.caps.is_empty());
    let installers = patched(&said.installers, &|facts| facts.installs);
    let mut unresolved: Vec<UnresolvedCall> = said
        .unresolved
        .iter()
        .filter(|call| !removed.contains(call.file.as_str()) && !rows.contains_key(&call.file))
        .cloned()
        .collect();
    for (file, rows) in rows {
        let calls = rows.unresolved.iter().map(|(line, called)| UnresolvedCall {
            file: file.clone(),
            line: *line,
            called: called.clone(),
        });
        unresolved.extend(calls);
    }
    unresolved.sort_unstable();
    let mut contents = said.contents.clone();
    contents.retain(|path, _| path.text().is_none_or(|path| !removed.contains(path)));
    for (path, facts) in &fresh {
        if let Ok(path) = TreePath::new(path.as_bytes().to_vec()) {
            contents.insert(path, *facts.header.content.bytes());
        }
    }
    let projects = said.projects.clone();
    listed.said(
        projects,
        (not_admitted, capped),
        (installers, unresolved),
        contents,
    )
}
