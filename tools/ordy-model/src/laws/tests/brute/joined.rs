// SPDX-License-Identifier: MIT OR Apache-2.0
//! The route of an acyclic rule's breach read a second time, each member taken whole, by brute force: whether one member reaches another where a route that comes to a member's file goes on from any of its files, and then every list of members passed, the shortest first and of one length in the order of their names (1.6 and 3.1 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use crate::graph::{Edges, File, Files};
use crate::rules::{Member, Route};

use super::super::hops::chain;

/// The edges followed and the set to avoid.
type Ways<'w> = (&'w Edges, &'w Files);

/// Returns the route from `from` to `to`, two of `members`, on `ways`: none
/// where `from` does not reach `to`, each member taken whole; else, of the
/// lists of other members that a route passes, each by its files outside
/// the set to avoid, the first that has a chain from each member to the
/// next, the shortest lists first and those of one length in the order of
/// their names, with those chains.
pub(super) fn route(
    members: &BTreeMap<Member, Files>,
    (from, to): (&Member, &Member),
    ways: Ways<'_>,
) -> Option<Route> {
    let (start, end) = (members.get(from)?, members.get(to)?);
    let others: Vec<(&Member, Files)> = members
        .iter()
        .filter(|(member, _)| *member != from && *member != to)
        .map(|(member, files)| (member, files.difference(ways.1).cloned().collect()))
        .collect();
    if !reaches((start, end), &others, ways) {
        return None;
    }
    (0..=others.len()).find_map(|count| first(count, &others, (start, end), ways, &mut Vec::new()))
}

/// Returns whether a route from `start` reaches `end`, each of `others`
/// joined at its files: one that comes to a file of one goes on from every
/// file of it.
fn reaches(
    (start, end): (&Files, &Files),
    others: &[(&Member, Files)],
    (edges, avoided): Ways<'_>,
) -> bool {
    let mut seen: Files = start.clone();
    let mut next: Vec<File> = start.iter().cloned().collect();
    while let Some(file) = next.pop() {
        if end.contains(&file) {
            return true;
        }
        let mut more: Vec<File> = edges
            .iter()
            .filter(|(before, after)| {
                *before == file && (end.contains(after) || !avoided.contains(after))
            })
            .map(|(_, after)| after.clone())
            .collect();
        for (_, files) in others.iter().filter(|(_, files)| files.contains(&file)) {
            more.extend(files.iter().cloned());
        }
        for file in more {
            if seen.insert(file.clone()) {
                next.push(file);
            }
        }
    }
    false
}

/// Returns the route through `count` members of `others` in all, after
/// those at the places `taken`, with a chain from each to the next: the
/// first in the order of their names, or none.
fn first(
    count: usize,
    others: &[(&Member, Files)],
    (start, end): (&Files, &Files),
    ways: Ways<'_>,
    taken: &mut Vec<usize>,
) -> Option<Route> {
    let last = taken
        .last()
        .and_then(|at| others.get(*at))
        .map_or(start, |(_, files)| files);
    if taken.len() == count {
        let mut ends: Vec<&Files> = vec![start];
        ends.extend(taken.iter().filter_map(|at| Some(&others.get(*at)?.1)));
        ends.push(end);
        let chains: Vec<Vec<File>> = ends
            .windows(2)
            .map(|pair| chain(ways, pair.first()?, pair.get(1)?))
            .collect::<Option<_>>()?;
        let mut chains = chains.into_iter();
        let first = chains.next()?;
        let passed = taken
            .iter()
            .filter_map(|at| others.get(*at).map(|(member, _)| (*member).clone()))
            .zip(chains)
            .collect();
        return Some(Route {
            chain: first,
            passed,
        });
    }
    for (at, (_, files)) in others.iter().enumerate() {
        if taken.contains(&at) || chain(ways, last, files).is_none() {
            continue;
        }
        taken.push(at);
        let found = first(count, others, (start, end), ways, taken);
        taken.pop();
        if found.is_some() {
            return found;
        }
    }
    None
}
