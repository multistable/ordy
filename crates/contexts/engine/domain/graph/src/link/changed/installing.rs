// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files whose missing imports a change may install or leave uninstalled: those that keep a missing import on whose way stands a file that reaches at import a file whose rows the change moves (2.62 of `docs/spec/graph.md`).

use std::collections::BTreeSet;

use super::taken::{NameLayer, PathChange, candidates};
use crate::edge::Loads;
use crate::graph::Graph;
use crate::id::{FileId, Role};

/// The files of a change's head that may move, in two, as each is
/// relinked: given its rows whole, or given its edges into the files that
/// the change adds beside its own.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Moves {
    /// The files relinked and given their rows whole.
    pub whole: BTreeSet<String>,
    /// The files that asked an open start, or the start of a call listing
    /// modules, of a name above a path that the change adds or removes, and
    /// that move for no other reason: only their edges into the files
    /// beneath that start move. Each is given its edges into the files
    /// added beside its own; its edges into the files removed are cut with
    /// them.
    pub beside: BTreeSet<String>,
}

/// Returns the paths of the files of the head that `change` may move,
/// read from what its base keeps, `layer`, and from `base`, the base's
/// graph: its candidates, the files that it adds or edits among them, and
/// each file of the head whose missing imports' installing the files that
/// move, those touched and those removed among them, may move. A file of
/// the head whose module name, edges, edges into external packages or
/// missing imports differ from the base's is one of them; one that does
/// not move costs its relinking alone.
#[must_use]
pub fn may_move<R: Role>(
    change: &PathChange<'_>,
    layer: &NameLayer<'_>,
    base: &Graph<'_, R>,
) -> BTreeSet<String> {
    let Moves { mut whole, beside } = moves(change, layer, base);
    whole.extend(beside);
    whole
}

/// Returns the files of [`may_move`], in two: those whose rows move only
/// by their edges into the files beneath an open start, `beside`; and
/// the rest, `whole`, a file of `beside` whose missing imports' installing
/// may move among them.
#[must_use]
pub fn moves<R: Role>(
    change: &PathChange<'_>,
    layer: &NameLayer<'_>,
    base: &Graph<'_, R>,
) -> Moves {
    let (mut whole, beside) = candidates(change, layer);
    let mut moving: BTreeSet<&str> = whole.iter().chain(&beside).map(String::as_str).collect();
    moving.extend(
        change
            .base
            .symmetric_difference(change.head)
            .chain(change.edited),
    );
    let installed = installing(base, &moving);
    whole.extend(
        installed
            .into_iter()
            .filter(|path| change.head.contains(path.as_str())),
    );
    let beside = beside.difference(&whole).cloned().collect();
    Moves { whole, beside }
}

/// Returns the path of each file of `base`, the first side's graph, that
/// keeps a missing import on whose way a file stands that reaches at
/// import, by edges of any mechanism, a file at a path of `moving`: the
/// files whose rows a change moves, those that it touches and those that
/// it removes among them. Whether such a missing import is installed reads
/// the edges at import of the files on its way and of those that they
/// reach, so it may differ between the two sides where the file's own
/// edges do not; a file taken whose missing imports do not move costs its
/// relinking alone, and a file taken that the change removes is the
/// caller's to leave out.
#[must_use]
pub(crate) fn installing<R: Role>(
    base: &Graph<'_, R>,
    moving: &BTreeSet<&str>,
) -> BTreeSet<String> {
    let mut reaching: BTreeSet<FileId<R>> = BTreeSet::new();
    let mut waiting: Vec<FileId<R>> = moving.iter().filter_map(|path| base.file(path)).collect();
    while let Some(file) = waiting.pop() {
        if !reaching.insert(file) {
            continue;
        }
        let at_import = base
            .edges_to(file)
            .filter(|edge| edge.loads == Loads::AtImport);
        waiting.extend(at_import.map(|edge| edge.from));
    }
    let mut taken = BTreeSet::new();
    for file in base.files() {
        let module = base.module(file);
        let reached = |name: &str| {
            let given = base.files_of(base.gives(name));
            given
                .into_iter()
                .any(|on_the_way| reaching.contains(&on_the_way))
        };
        let moves = base
            .missing_from(file)
            .any(|missing| way(missing.name, module).iter().any(|name| reached(name)));
        if moves {
            taken.extend(base.path(file).map(str::to_owned));
        }
    }
    taken
}

/// Returns the names on the way to the missing part of `name`, a missing
/// import's name written in a file whose module name is `module`: each
/// name of which it is a part from the top, the first part alone and up;
/// and for a name written relative to the file, each of the module name's
/// too, as wide as any package that it may be read from.
fn way(name: &str, module: Option<&str>) -> Vec<String> {
    let rest = name.trim_start_matches('.');
    let mut names = Vec::new();
    let mut prefixes = |dotted: &str| {
        let parts: Vec<&str> = dotted.split('.').filter(|part| !part.is_empty()).collect();
        for count in 1..=parts.len() {
            names.push(parts.get(..count).unwrap_or_default().join("."));
        }
    };
    if rest.len() == name.len() {
        prefixes(rest);
    } else if let Some(module) = module {
        prefixes(module);
        let parts: Vec<&str> = module.split('.').collect();
        for count in 1..=parts.len() {
            let package = parts.get(..count).unwrap_or_default().join(".");
            prefixes(&format!("{package}.{rest}"));
        }
    }
    names
}
