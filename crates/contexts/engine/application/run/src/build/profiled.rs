// SPDX-License-Identifier: MIT OR Apache-2.0
//! The profile of a frozen graph: its digest, its files of each kind and how many stand at paths through links, the roots it was read under with the stated roots dropped, what was passed over and each project with its own roots, what its statements name outside it and the names that several files bear, its cycles at import of both certainties, and what the codebase as read did not read whole, with each call whose name it did not work out.

use std::collections::BTreeMap;

use encoded::Writer;
use facts::ContentId;
use graph::{
    Certainty, Followed, Found, Graph, Head, IMPORT_STATEMENT, Kind, Point, Rooted, Set, Snapshot,
    StatedRoot,
};
use impact::{Changes, Typical, imports_taken};
use ports::{Reading, Revision, Revisions, TreeError, Walked};

use super::link::Linked;
use super::listed::Said;
use super::read::Stated;
use crate::profile::{
    Cycle, Dropped, Files, Imports, Passed, Profile, Project, Root, Roots, Source, Unread,
    UnresolvedCall, Why, counted,
};

/// Returns the cycles of `graph` read at `certainty`: the components of the source files, followed up to `at-import` and of the edges by an import statement alone, of two files or more (4.1 of `docs/spec/profile.md`).
fn cycles(graph: &Graph<'_, Head>, certainty: Certainty) -> Vec<Cycle> {
    let followed = Followed::naming(Point::AtImport, &[IMPORT_STATEMENT]);
    graph
        .view(certainty, &followed)
        .sources()
        .components()
        .iter()
        .filter_map(|component| {
            let paths = component.iter().filter_map(|file| graph.path(*file));
            Cycle::of(paths.map(str::to_owned))
        })
        .collect()
}

/// Returns each `pyproject.toml` at a path through a link that `read` keeps, by its path, with the path at which the tree lists the file whose bytes it holds, where both are text: one whose path, or whose file's path, is no text is not listed (9.10 of `docs/spec/profile.md`).
fn unfounded(read: &Said) -> impl Iterator<Item = (String, String)> + '_ {
    read.unfounded
        .iter()
        .filter_map(|(path, of)| Some((path.text()?.to_owned(), of.text()?.to_owned())))
}

/// Returns how many module names more than one file of `graph` bears, each name once (10.10 of `docs/spec/profile.md`).
fn several(graph: &Graph<'_, Head>) -> usize {
    let mut bearers: BTreeMap<&str, usize> = BTreeMap::new();
    for name in graph.files().filter_map(|file| graph.module(file)) {
        *bearers.entry(name).or_insert(0) += 1;
    }
    bearers.values().filter(|files| **files > 1).count()
}

/// Returns why the project whose file reads as `reading` is passed over, in the engine's words: the words of what read the file, which say why it is invalid or which thing makes its form one that is not read, and no word where the reading holds none for that why.
fn why(passed: &graph::Why, reading: &Reading) -> Why {
    match (passed, reading) {
        (graph::Why::Invalid, Reading::Invalid(detail)) => Why::Invalid(detail.clone()),
        (graph::Why::Invalid, _) => Why::Invalid(String::new()),
        (graph::Why::NotRead, Reading::NotRead(detail)) => Why::Form(detail.clone()),
        (graph::Why::NotRead, _) => Why::Form(String::new()),
    }
}

/// Returns the roots dropped that `stated` hold, each named with `file`, the file that states them, and with the path judged for it where that is not the root itself.
fn dropped_by(stated: &[StatedRoot], file: &str) -> Vec<Dropped> {
    stated
        .iter()
        .map(|one| Dropped {
            folder: one.root().to_owned(),
            file: file.to_owned(),
            judged: (one.judged() != one.root()).then(|| one.judged().to_owned()),
        })
        .collect()
}

/// Returns the project at `folder`, rooted as `rooted` says, with its own roots: the roots that its file states and that are not dropped, each stated by that file, or those inferred; the roots that it drops; and why it is passed over. `stated` is the project as read, none for the top that holds no file. None where a project that states roots or is passed over was read with no file, which no reading gives.
fn project(rooted: &Rooted, stated: Option<&Stated>) -> Option<Project> {
    let file = stated.map(|stated| stated.file.clone());
    let inferred = |roots: &[String]| -> Vec<Root> {
        roots
            .iter()
            .map(|folder| Root {
                folder: folder.clone(),
                source: Source::Inferred,
            })
            .collect()
    };
    let drops = |stated_roots: &[StatedRoot]| match (&file, stated_roots) {
        (_, []) => Some(Vec::new()),
        (Some(file), stated_roots) => Some(dropped_by(stated_roots, file)),
        (None, _) => None,
    };
    Some(match rooted {
        Rooted::Stated {
            root,
            more,
            dropped,
        } => {
            let by = file.clone()?;
            let used = std::iter::once(root).chain(more).map(|folder| Root {
                folder: folder.clone(),
                source: Source::Stated(by.clone()),
            });
            Project {
                used: used.collect(),
                dropped: drops(dropped)?,
                why: None,
                file,
            }
        }
        Rooted::Inferred { roots, dropped } => Project {
            used: inferred(roots),
            dropped: drops(dropped)?,
            why: None,
            file,
        },
        Rooted::PassedOver { roots, why: passed } => Project {
            used: inferred(roots),
            dropped: Vec::new(),
            why: Some(why(passed, &stated?.reading)),
            file,
        },
    })
}

/// Returns each project of `found` with its own roots, in the engine's words, and each `pyproject.toml` at a path through a link, with no root; and none where the roots were given, since no project is read then (9.7 and 9.10 of `docs/spec/profile.md`).
fn by_project(read: &Said, found: &Found) -> Vec<Project> {
    match found {
        Found::Given(_) => Vec::new(),
        Found::Projects(projects) => {
            let founded = projects.iter().filter_map(|(folder, rooted)| {
                let stated = read.projects.iter().find(|stated| stated.folder == *folder);
                project(rooted, stated)
            });
            let linked = unfounded(read).map(|(file, listed_at)| Project {
                file: Some(file),
                used: Vec::new(),
                dropped: Vec::new(),
                why: Some(Why::Link(listed_at)),
            });
            founded.chain(linked).collect()
        }
    }
}

/// Returns the roots that `linked` found, in the engine's words: each with how it was found, each stated root dropped with the path of the file that states it, each project passed over by the path of its file, with why, the words that say why as `read` keeps them, and each project with its own roots.
fn roots(read: &Said, linked: &Linked) -> Roots {
    let used = linked
        .found
        .roots()
        .iter()
        .map(|root| Root {
            folder: root.folder.clone(),
            source: match &root.source {
                graph::Source::Given => Source::Given,
                graph::Source::Stated(file) => Source::Stated(file.clone()),
                graph::Source::Inferred => Source::Inferred,
            },
        })
        .collect();
    let passed = linked.found.passed().into_iter().filter_map(|passed| {
        let stated = read
            .projects
            .iter()
            .find(|project| project.folder == passed.project)?;
        Some(Passed {
            file: stated.file.clone(),
            why: why(&passed.why, &stated.reading),
        })
    });
    let file = |project: &str| {
        read.projects
            .iter()
            .find(|stated| stated.folder == project)
            .map(|stated| stated.file.clone())
    };
    let dropped = linked.found.dropped().into_iter().filter_map(|dropped| {
        Some(Dropped {
            file: file(&dropped.project)?,
            judged: (dropped.judged != dropped.root).then_some(dropped.judged),
            folder: dropped.root,
        })
    });
    let through = match &linked.found {
        Found::Given(_) => None,
        Found::Projects(_) => Some(unfounded(read)),
    };
    let through = through
        .into_iter()
        .flatten()
        .map(|(file, listed_at)| Passed {
            file,
            why: Why::Link(listed_at),
        });
    Roots::new(used, passed.chain(through))
        .with_dropped(dropped)
        .with_by_project(by_project(read, &linked.found))
}

/// Returns the profile of the graph that `snapshot` holds, read at `revision` from the codebase `read`, with what `linked` found while it was linked.
///
/// Its cycles are those of the certain graph, and the cycles that only
/// possible edges close are the components of the possible graph that are
/// no cycle of the certain graph (4.10 of `docs/spec/profile.md`); what the
/// statements name outside the codebase is counted by statement, and the
/// missing imports by name too, with how many module names several files
/// bear; and what was not read whole is the files that are not admitted,
/// those that are capped, what the tree holds and the codebase leaves
/// out, and whether the reading of the tree's links is cut at the bound.
/// The files at paths through links are counted from the codebase as
/// read, each of which is a file of the graph. Its digest is that of the
/// graph with what the codebase as read keeps beside it, and each call
/// whose name its file does not work out is given with how many tests
/// reach its file.
pub(crate) fn profiled(
    snapshot: &Snapshot,
    read: &Said,
    linked: &Linked,
    revision: Revision,
) -> Profile {
    let graph: Graph<'_, Head> = Graph::of(snapshot);
    let kinds: Vec<Kind> = graph.files().filter_map(|file| graph.kind(file)).collect();
    let of_kind = |kind: Kind| counted(kinds.iter().filter(|each| **each == kind).count());
    let files = Files {
        source: of_kind(Kind::Source),
        test: of_kind(Kind::Test),
        through_links: counted(read.through_links()),
    };
    let certain = cycles(&graph, Certainty::Certain);
    let possible: Vec<Cycle> = cycles(&graph, Certainty::Possible)
        .into_iter()
        .filter(|cycle| !certain.contains(cycle))
        .collect();
    let statements = &linked.statements;
    let imports = Imports::new(
        statements.external,
        statements.packages.clone(),
        statements.missing,
        counted(graph.missing_count()),
    )
    .with_standard_library(statements.standard_library)
    .with_several(counted(several(&graph)));
    let unread = Unread::new(read.not_admitted.clone(), read.capped.clone())
        .with_left_out(read.left_out.clone());
    let unread = if read.cut {
        unread.cut_at_the_bound()
    } else {
        unread
    };
    Profile::of(revision, digest(snapshot, read), files, certain, unread)
        .with_roots(roots(read, linked))
        .with_imports(imports)
        .with_possible(possible)
        .with_unresolved(unresolved(&graph, read))
}

/// Returns what the profile of `snapshot` says of a typical change, read back along the first parents from the commit that `name` names in `history`, which cannot be read further where it cannot be opened (section 13 of `docs/spec/profile.md`); and, where `cut` gives two sets of its files, how many imports from a file of the first to a file of the second the cut takes, with what it says of the same changes without what the cut takes (13.8 to 13.10).
pub(crate) fn typical<H: Revisions>(
    history: Result<H, TreeError>,
    name: &str,
    snapshot: &Snapshot,
    cut: Option<&(Set<Head>, Set<Head>)>,
) -> (Typical, Option<(u64, Typical)>) {
    let head: Graph<'_, Head> = Graph::of(snapshot);
    let mut changes = Changes::new(&head);
    let walked = history.map_or(Walked::Cut, |history| {
        history.first_parents(name, &mut |paths| changes.read(&paths))
    });
    if walked == Walked::Cut {
        changes.cut();
    }
    let assumed = cut.map(|(from, to)| (imports_taken(&head, from, to), changes.assumed(from, to)));
    (changes.typical(), assumed)
}

/// Returns the digest of the graph that `snapshot` freezes, with what the
/// codebase as `read` keeps beside it: the SHA-256 of the snapshot's own
/// SHA-256, then of each call whose name its file does not work out, its
/// file, its line and what is called, in the order that the codebase as
/// read keeps them in, and of the files not admitted and the capped ones,
/// each list after how many it holds. A snapshot is the same bytes for one
/// graph, so two trees that have one graph, with the same calls not worked
/// out and the same files not read whole, have one digest, and any other
/// two have two (11.1 of `docs/spec/profile.md`).
fn digest(snapshot: &Snapshot, read: &Said) -> [u8; 32] {
    let mut material = Writer::default();
    material.extend(ContentId::of(snapshot.as_bytes()).bytes());
    material.count(read.unresolved.len());
    for call in &read.unresolved {
        material.run(call.file.as_bytes());
        material.u32(call.line.get());
        material.run(call.called.as_bytes());
    }
    for files in [&read.not_admitted, &read.capped] {
        material.count(files.len());
        for path in files {
            material.run(path.as_bytes());
        }
    }
    *ContentId::of(material.bytes()).bytes()
}

/// Returns each call of the codebase as `read` whose name its file does not
/// work out, in the order that it keeps them in, with how many tests of
/// `graph` reach its file, each file's tests counted once for all its calls
/// (12.2 of `docs/spec/profile.md`).
fn unresolved(graph: &Graph<'_, Head>, read: &Said) -> Vec<UnresolvedCall> {
    let mut by_path: BTreeMap<&str, Vec<&graph::UnresolvedCall>> = BTreeMap::new();
    for call in &read.unresolved {
        by_path.entry(call.file.as_str()).or_default().push(call);
    }
    let paths: Vec<&str> = by_path.keys().copied().collect();
    let pulled = impact::pulled(graph, &paths);
    by_path
        .into_values()
        .zip(pulled)
        .flat_map(|(calls, tests)| {
            calls.into_iter().map(move |call| UnresolvedCall {
                path: call.file.clone(),
                line: call.line,
                called: call.called.clone(),
                tests,
            })
        })
        .collect()
}
