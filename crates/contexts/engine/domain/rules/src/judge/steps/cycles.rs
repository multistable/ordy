// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which imports are steps of a breach of an acyclic rule: those that a route from one member to another that reaches the first back can take, each route going on from any file of a member that it comes to and passing only other members, each once (1.6, 1.32, 3.1 and 16.7 of `docs/spec/rules.md`).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use graph::{Components, Condensed, FileId, Role};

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

/// Where an import's two files stand in the components of a view joined at
/// each member's files, with no set to avoid.
enum Shared {
    /// In two components, or in one that holds files of one member at most:
    /// no step of a breach.
    Apart,
    /// In one component, a member holding the first file and another the
    /// second: a step of a breach of those two.
    Crossing,
    /// In one component that holds files of two members, but with no two
    /// members holding the two files: asked of the walks.
    Within,
}

/// Returns where the import from `from` to `to` stands in `condensed`, the
/// components of the view of `walks` joined at each member's files.
fn shared<R: Role>(
    walks: &Walks<'_, '_, R>,
    condensed: &Condensed<R>,
    (from, to): (FileId<R>, FileId<R>),
) -> Shared {
    let Some(number) = condensed.of(from) else {
        return Shared::Apart;
    };
    if condensed.of(to) != Some(number) {
        return Shared::Apart;
    }
    let ends = walks.owners(from).iter();
    if ends
        .flat_map(|first| walks.owners(to).iter().map(move |second| (first, second)))
        .any(|(first, second)| first != second)
    {
        return Shared::Crossing;
    }
    let component = condensed.files(number);
    let mut owners = component.iter().flat_map(|file| walks.owners(*file));
    let first = owners.next();
    if first.is_some_and(|first| owners.any(|other| *other != *first)) {
        Shared::Within
    } else {
        Shared::Apart
    }
}

/// Returns the imports of `edges`, each from a file to a file, that are
/// steps of a breach of an acyclic rule whose members are `members`: a
/// member reaches the first file, the second reaches another member, and
/// that member reaches the first back, by routes that take no step in the
/// set to avoid and go on from any file of a member that they come to,
/// the route from the first member to the second passing each other member
/// once and neither of the two (1.6, 1.32, 3.1). With no set to avoid, an
/// import whose two files share a component of the view joined at each
/// member's files, one held by a member and the other by another, is one at
/// once, and one whose two files share no component that holds files of
/// two members is none; every other import is asked of the walks that
/// [`Walked::step`] takes.
pub(super) fn mutual<R: Role>(
    members: &[Held<R>],
    walks: &Walks<'_, '_, R>,
    edges: &[(FileId<R>, FileId<R>)],
) -> Vec<(FileId<R>, FileId<R>)> {
    let condensed = walks.avoided.is_none().then(|| {
        let joins = walks.joins.iter().cloned();
        walks.view.joining(joins).condensed()
    });
    let mut walked = Walked::default();
    let mut stepped = Vec::new();
    for (from, to) in edges {
        let at = condensed.as_ref().map_or(Shared::Within, |condensed| {
            shared(walks, condensed, (*from, *to))
        });
        let found = match at {
            Shared::Apart => false,
            Shared::Crossing => true,
            Shared::Within => walked.step(members, walks, (*from, *to)),
        };
        if found {
            stepped.push((*from, *to));
        }
    }
    stepped
}

/// A walk that [`Walked`] keeps: from a file, forward where it says so and
/// else back, by routes that go on from the files of no member at the
/// places that it gives.
type Walk<R> = (FileId<R>, bool, Vec<usize>);

/// The labels of [`reaching_two`], of each file by its place.
type Labels = Vec<Vec<usize>>;

/// The walks that [`mutual`] has taken, each kept for the imports that ask
/// it again: the members that each walk finds, and the labels of
/// [`reaching_two`] of the members that a walk back from a file finds.
struct Walked<R: Role> {
    /// The members that each walk finds.
    members: BTreeMap<Walk<R>, BTreeSet<usize>>,
    /// The labels of the members that a walk back from a file finds, by the
    /// file and the members that the walk bars.
    labels: BTreeMap<(FileId<R>, Vec<usize>), Labels>,
}

impl<R: Role> Default for Walked<R> {
    fn default() -> Self {
        Self {
            members: BTreeMap::new(),
            labels: BTreeMap::new(),
        }
    }
}

impl<R: Role> Walked<R> {
    /// Takes `walk`, where no import has asked it yet.
    fn walk(&mut self, walks: &Walks<'_, '_, R>, walk: &Walk<R>) {
        let (file, forward, barred) = walk;
        self.members.entry(walk.clone()).or_insert_with(|| {
            let way = if *forward { Way::Forward } else { Way::Back };
            let barred: BTreeSet<usize> = barred.iter().copied().collect();
            walks.members(*file, way, &barred)
        });
    }

    /// Returns whether the import from `from` to `to` is a step of a
    /// breach: a member reaches `from` and `to` reaches another, which
    /// reaches the first back, the routes there going on from the files of
    /// no member that the first walks find on a cycle through the import:
    /// one that reaches `from` and that `to` reaches. A route from one
    /// member to another that takes the import, passing each member once
    /// and neither of the two, passes no such member between the last that
    /// it passes before the import and the first after it, which reach each
    /// other where no member holds a file of the set to avoid; so a route of
    /// a pair that comes back to one of its own members, or passes another
    /// twice, is never taken.
    fn step(
        &mut self,
        members: &[Held<R>],
        walks: &Walks<'_, '_, R>,
        (from, to): (FileId<R>, FileId<R>),
    ) -> bool {
        let (back, ahead) = ((from, false, Vec::new()), (to, true, Vec::new()));
        self.walk(walks, &back);
        self.walk(walks, &ahead);
        let looped: Vec<usize> = match (self.members.get(&back), self.members.get(&ahead)) {
            (Some(firsts), Some(seconds)) => firsts.intersection(seconds).copied().collect(),
            _ => Vec::new(),
        };
        let (back, ahead) = ((from, false, looped.clone()), (to, true, looped.clone()));
        self.walk(walks, &back);
        self.walk(walks, &ahead);
        let empty = BTreeSet::new();
        let firsts = self.members.get(&back).unwrap_or(&empty);
        let labels = self.labels.entry((from, looped)).or_insert_with(|| {
            if firsts.is_empty() {
                Vec::new()
            } else {
                reaching_two(members, walks, firsts)
            }
        });
        let seconds = self.members.get(&ahead).unwrap_or(&empty);
        seconds.iter().any(|second| {
            let files = members
                .get(*second)
                .map_or(&[][..], |held| held.files.as_slice());
            files.iter().any(|file| {
                let held = labels.get(place(*file)).map_or(&[][..], Vec::as_slice);
                held.iter().any(|first| first != second)
            })
        })
    }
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
