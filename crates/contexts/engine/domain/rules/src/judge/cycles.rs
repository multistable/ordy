// SPDX-License-Identifier: MIT OR Apache-2.0
//! The acyclic rules of a group at the grain of files, judged by the components of their view: two files reach each other exactly where they share a component, so each pair of members in one component is a breach, proved by the chain there and the chain back, each found on the component's files alone by one search from each member (1.6, 2.1 and 3.1 of `docs/spec/rules.md`; 3.6 and 3.10 of `docs/spec/graph.md`).

use std::collections::BTreeMap;

use graph::{Components, FileId, Node, Role, Set, View, Witness};

use super::asked::Held;
use super::plan::{Ask, Target};
use crate::breach::{Identity, Proof};
use crate::rule::{Form, Grain, Rule};
use crate::verdict::Found;

/// A member of an acyclic rule at the grain of files, with its one file.
type Member<'h, R> = (&'h Held<R>, FileId<R>);

/// Returns whether `ask` is judged by the components of its view: an
/// acyclic rule's at the grain of files, each of whose members holds its
/// one file.
pub(super) fn judged<R: Role>(rules: &[Rule], ask: &Ask<R>) -> bool {
    let files = rules.get(ask.rule).is_some_and(
        |rule| matches!(&rule.form, Form::Acyclic { subject, .. } if subject.grain == Grain::Files),
    );
    files && matches!(ask.target, Target::Members)
}

/// Returns what `view` finds of each acyclic rule of `asks`, by the rule's
/// place in `rules`, from the view's components, which are found once
/// for them all and not at all where `asks` is empty.
pub(super) fn found<R: Role>(
    rules: &[Rule],
    view: &View<'_, R>,
    asks: &[Ask<R>],
) -> Vec<(usize, Found<R>)> {
    if asks.is_empty() {
        return Vec::new();
    }
    let components = view.components();
    asks.iter()
        .map(|ask| {
            let id = rules.get(ask.rule).map_or("", |rule| rule.id.as_str());
            (ask.rule, of(id, &ask.members, view, &components))
        })
        .collect()
}

/// Returns the breaches of the acyclic rule `id`, whose members are
/// `members` in the order of their names, each holding its one file, on
/// `view`, whose components are `components`: each pair of members whose
/// files share a component, the one first in `members` first.
fn of<R: Role>(
    id: &str,
    members: &[Held<R>],
    view: &View<'_, R>,
    components: &Components<R>,
) -> Found<R> {
    let mut groups: BTreeMap<FileId<R>, Vec<Member<'_, R>>> = BTreeMap::new();
    for held in members {
        let Some(file) = held.files.first().copied() else {
            continue;
        };
        let component = components.of(file).filter(|files| files.len() > 1);
        if let Some(first) = component.and_then(<[_]>::first) {
            groups.entry(*first).or_default().push((held, file));
        }
    }
    let mut found = Found::new();
    for (first, group) in groups {
        let Some(component) = components.of(first).filter(|_| group.len() > 1) else {
            continue;
        };
        let within = view
            .clone()
            .within(&Set::of_files(component.iter().copied(), []));
        paired(id, &group, &within, &mut found);
    }
    found
}

/// Returns the proof of the breach that the files `first` and `second` are,
/// of one component of `view` whose files are `component`: the chain there
/// and the chain back, as [`found`] proves it, with one search for each.
pub(crate) fn cycle<R: Role>(
    view: &View<'_, R>,
    component: &[FileId<R>],
    (first, second): (FileId<R>, FileId<R>),
) -> Option<Proof<R>> {
    let within = view
        .clone()
        .within(&Set::of_files(component.iter().copied(), []));
    let none = Set::of_files([], []);
    let chain = |from, to| {
        let (from, to) = (Set::of_files([from], []), Set::of_files([to], []));
        within.chains(&from, &to, &none).into_iter().next()
    };
    Some(Proof::Cycle {
        there: chain(first, second)?,
        back: chain(second, first)?,
    })
}

/// Puts into `found` each pair of `group`, members of the acyclic rule `id`
/// with their files, which share one component, the one first in `group`
/// first, proved by the chain from its file to the other's and the chain
/// back on `within`, the view of that component's files alone: every route
/// between two files of one component passes its files alone, so the
/// chains are those of the whole view. One search from each member's file
/// finds its chain to every other member's.
fn paired<R: Role>(id: &str, group: &[Member<'_, R>], within: &View<'_, R>, found: &mut Found<R>) {
    let none = Set::of_files([], []);
    let mut ahead: Vec<BTreeMap<FileId<R>, Witness<R>>> = Vec::with_capacity(group.len());
    for (held, file) in group {
        let others = group
            .iter()
            .map(|(_, other)| *other)
            .filter(|other| other != file);
        let mut chains: BTreeMap<FileId<R>, Witness<R>> = within
            .chains(
                &Set::of_files([*file], []),
                &Set::of_files(others, []),
                &none,
            )
            .into_iter()
            .filter_map(|chain| match chain.end() {
                Node::File(end) => Some((end, chain)),
                Node::External(_) => None,
            })
            .collect();
        for ((first, before), there) in group.iter().zip(ahead.iter_mut()) {
            if let (Some(there), Some(back)) = (there.remove(file), chains.remove(before)) {
                let identity = Identity::Acyclic {
                    rule: id.to_owned(),
                    first: first.member.clone(),
                    second: held.member.clone(),
                };
                found.insert(identity, Proof::Cycle { there, back });
            }
        }
        ahead.push(chains);
    }
}
