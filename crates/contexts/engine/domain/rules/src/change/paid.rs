// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the graphs of a base pay of an acyclic rule held by the sets of its members: each graph's paid pairs, named by its own members, counted once for each identity and listed in the order of their fingerprints (7.6 and 7.13 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use graph::{Base, Certainty};

use super::rows::Rows;
use super::sides::{Pairs, Side};
use super::whole::Split;
use crate::breach::{Identity, Member};

/// What one graph of the base pays: the pairs that the head pays, the
/// certain ones and the possible ones, and the member of each key there,
/// by which a paid breach is named (7.6).
pub(super) struct Paid {
    /// The pairs paid as certain.
    pub(super) certain: Rows,
    /// The pairs paid as possible.
    pub(super) possible: Rows,
    /// The member of each key on the graph of the base.
    pub(super) named: Vec<Option<Member>>,
}

/// Returns what one graph of the base pays, whose pairs are `pairs` and
/// whose two readings are `sides`, against `head`'s pairs, over `keys`
/// keys: a certain pair where the head holds no certain pair of its keys,
/// and a possible one where it holds none (7.6).
pub(super) fn paid(
    pairs: &Pairs,
    head: &Pairs,
    (strict, lenient): &(Side<'_, Base>, Side<'_, Base>),
    keys: usize,
) -> Paid {
    let member = |key: usize| strict.held(key).or_else(|| lenient.held(key));
    let named = (0..keys).map(|key| member(key).map(|one| one.member.clone()));
    let possible = pairs
        .any
        .with(&pairs.certain, |any, certain| any & !certain);
    Paid {
        certain: pairs.certain.with(&head.certain, |one, other| one & !other),
        possible: possible.with(&head.any, |one, other| one & !other),
        named: named.collect(),
    }
}

/// Returns whether, across the graphs of the base whose pays are `paid`,
/// over `keys` keys, each key is named by one name and each name stands at
/// one key, so that a pair of keys is one identity on every graph.
pub(super) fn one_to_one(paid: &[Paid], keys: usize) -> bool {
    let mut names: Vec<Option<&str>> = vec![None; keys];
    let mut places: BTreeMap<&str, usize> = BTreeMap::new();
    for on_base in paid {
        let members = on_base.named.iter().enumerate();
        for (key, member) in members.filter_map(|(key, member)| Some((key, member.as_ref()?))) {
            let name = member.name();
            let Some(held) = names.get_mut(key) else {
                return false;
            };
            if held.is_some_and(|held| held != name) || *places.entry(name).or_insert(key) != key {
                return false;
            }
            *held = Some(name);
        }
    }
    true
}

/// Returns how many breaches the graphs of the base whose pays are `paid`,
/// over `keys` keys, pay: each pair named by the members of the graph that
/// pays it, each name once, as certain where some graph pays it as certain.
pub(super) fn paid_by_name(paid: &[Paid], keys: usize) -> Split {
    let mut identities: BTreeMap<(&str, &str), Certainty> = BTreeMap::new();
    for on_base in paid {
        let name = |key: usize| on_base.named.get(key)?.as_ref().map(Member::name);
        for (rows, certainty) in [
            (&on_base.certain, Certainty::Certain),
            (&on_base.possible, Certainty::Possible),
        ] {
            for first in 0..keys {
                for second in rows.ones(first).filter(|second| *second > first) {
                    let (Some(one), Some(other)) = (name(first), name(second)) else {
                        continue;
                    };
                    let identity = (one.min(other), one.max(other));
                    let surely = identities.entry(identity).or_insert(certainty);
                    *surely = (*surely).min(certainty);
                }
            }
        }
    }
    let mut split = Split::default();
    for certainty in identities.into_values() {
        split.add(certainty, 1);
    }
    split
}

/// Returns the first `many` breaches that `paid`, of one graph of the base,
/// pays of the rule `id`, in the order of their fingerprints there: its
/// members are taken in the order of their names, and of each the partners
/// whose names come after its own, in that order, so that no more rows are
/// read than the breaches named need.
pub(super) fn first_paid(id: &str, paid: &Paid, many: usize) -> Vec<Identity> {
    let either = paid.certain.with(&paid.possible, |one, other| one | other);
    let mut order: Vec<(&str, usize)> = paid
        .named
        .iter()
        .enumerate()
        .filter_map(|(key, member)| Some((member.as_ref()?.name(), key)))
        .collect();
    order.sort_unstable();
    let mut found: Vec<Identity> = Vec::new();
    for (name, key) in order {
        let (Some(first), true) = (
            paid.named.get(key).and_then(Option::as_ref),
            found.len() < many,
        ) else {
            break;
        };
        let mut later: Vec<&Member> = either
            .ones(key)
            .filter_map(|other| paid.named.get(other)?.as_ref())
            .filter(|other| other.name() > name)
            .collect();
        later.sort_unstable_by(|one, other| one.name().cmp(other.name()));
        let left = many.saturating_sub(found.len());
        found.extend(
            later
                .into_iter()
                .take(left)
                .map(|second| Identity::Acyclic {
                    rule: id.to_owned(),
                    first: first.clone(),
                    second: second.clone(),
                }),
        );
    }
    found
}
