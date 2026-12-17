// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which imports are steps of a breach of an acyclic rule: those that a route from one member to another that reaches the first back can take, each route going on from any file of a member that it comes to (1.6, 1.32 and 16.7 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use graph::{Components, FileId, Role};

use super::walks::{Walks, Way, place};
use crate::judge::asked::Held;

/// Returns whether the import from `from` to `to` is a step of a breach of
/// an acyclic rule at the grain of files with no set to avoid: its two
/// files are in one of `components` that holds two members (1.6).
pub(super) fn tangled<R: Role>(
    walks: &Walks<'_, '_, R>,
    components: &Components<R>,
    (from, to): (FileId<R>, FileId<R>),
) -> bool {
    let Some(component) = components.of(from) else {
        return false;
    };
    let held = component
        .iter()
        .filter(|file| !walks.owners(**file).is_empty());
    component.contains(&to) && held.take(2).count() == 2
}

/// Returns the imports of `edges`, each from a file to a file, that are
/// steps of a breach of an acyclic rule whose members are `members`: a
/// member reaches the first file, the second reaches another member, and
/// that member reaches the first back, by routes that take no step in the
/// set to avoid and go on from any file of a member that they come to (1.6,
/// 1.32). With no set to avoid, an import whose two files share a component
/// of the view joined at each member's files that holds files of two
/// members is one at once, a route there and back running through every
/// file of it; every
/// other first file is walked back from once, and each second walked on
/// from once.
pub(super) fn mutual<R: Role>(
    members: &[Held<R>],
    walks: &Walks<'_, '_, R>,
    edges: &[(FileId<R>, FileId<R>)],
) -> Vec<(FileId<R>, FileId<R>)> {
    let condensed = walks.avoided.is_none().then(|| {
        let joins = walks.joins.iter().cloned();
        walks.view.joining(joins).condensed()
    });
    let shared = |(from, to): (FileId<R>, FileId<R>)| {
        let Some((condensed, number)) = condensed
            .as_ref()
            .and_then(|held| Some((held, held.of(from)?)))
        else {
            return false;
        };
        let component = condensed.files(number);
        let mut owners = component.iter().flat_map(|file| walks.owners(*file));
        let first = owners.next();
        component.contains(&to) && first.is_some_and(|first| owners.any(|other| *other != *first))
    };
    let mut back: BTreeMap<FileId<R>, Vec<Vec<usize>>> = BTreeMap::new();
    let mut ahead: BTreeMap<FileId<R>, BTreeSet<usize>> = BTreeMap::new();
    let mut stepped = Vec::new();
    for (from, to) in edges {
        if shared((*from, *to)) {
            stepped.push((*from, *to));
            continue;
        }
        let labels = back.entry(*from).or_insert_with(|| {
            let firsts = walks.members(*from, Way::Back);
            if firsts.is_empty() {
                Vec::new()
            } else {
                reaching_two(members, walks, &firsts)
            }
        });
        if labels.is_empty() {
            continue;
        }
        let seconds = ahead
            .entry(*to)
            .or_insert_with(|| walks.members(*to, Way::Forward));
        let found = seconds.iter().any(|second| {
            let files = members
                .get(*second)
                .map_or(&[][..], |held| held.files.as_slice());
            files.iter().any(|file| {
                let held = labels.get(place(*file)).map_or(&[][..], Vec::as_slice);
                held.iter().any(|first| first != second)
            })
        });
        if found {
            stepped.push((*from, *to));
        }
    }
    stepped
}

/// Returns, for each file by its place, of those that reach a member of
/// `firsts` by a route that takes no step in the set to avoid, two of those
/// members that it reaches, or the one where it reaches one alone: a walk
/// back from their files that visits each file at most twice, and goes on
/// from the files that [`Walks::joins`] holds of a member that it comes
/// to, once for each member that it carries.
fn reaching_two<R: Role>(
    members: &[Held<R>],
    walks: &Walks<'_, '_, R>,
    firsts: &BTreeSet<usize>,
) -> Vec<Vec<usize>> {
    let mut labels: Vec<Vec<usize>> = vec![Vec::new(); walks.files];
    let mut next: VecDeque<(FileId<R>, usize)> = VecDeque::new();
    let mut label = |file: FileId<R>, first: usize, next: &mut VecDeque<(FileId<R>, usize)>| {
        let Some(held) = labels.get_mut(place(file)) else {
            return;
        };
        if held.len() < 2 && !held.contains(&first) {
            held.push(first);
            next.push_back((file, first));
        }
    };
    for first in firsts {
        let files = members
            .get(*first)
            .map_or(&[][..], |held| held.files.as_slice());
        for file in files {
            label(*file, *first, &mut next);
        }
    }
    let mut entered: BTreeSet<(usize, usize)> = BTreeSet::new();
    while let Some((file, first)) = next.pop_front() {
        let passes = walks.passes(file);
        if !passes && !walks.owners(file).contains(&first) {
            continue;
        }
        for edge in walks.view.edges_to(file) {
            label(edge.from, first, &mut next);
        }
        let members = if passes { walks.owners(file) } else { &[] };
        for member in members {
            if entered.insert((*member, first)) {
                for other in walks.joins(*member) {
                    label(*other, first, &mut next);
                }
            }
        }
    }
    labels
}
