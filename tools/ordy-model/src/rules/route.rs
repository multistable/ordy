// SPDX-License-Identifier: MIT OR Apache-2.0
//! The route of an acyclic rule's breach from one member to another, each member taken whole: a route that comes to a file of a member may go on from any file of it, so that it may pass other members on its way (1.6 and 3.1 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use crate::graph::{Edges, File, Files, chain_avoiding};

use super::breach::Member;

/// A route from one member of an acyclic rule to another (3.1): the chain
/// to the other member, or to the first member that the route passes, and
/// each member that it passes with the chain from it on, the last of which
/// ends at the other member.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    /// The chain from the first member's files.
    pub chain: Vec<File>,
    /// Each member passed, in the route's order, with the chain from its
    /// files to the next member's.
    pub passed: Vec<(Member, Vec<File>)>,
}

impl Route {
    /// Returns the route that passes no member: `chain` alone.
    #[must_use]
    pub const fn direct(chain: Vec<File>) -> Self {
        Self {
            chain,
            passed: Vec::new(),
        }
    }

    /// Returns its chains, in its order.
    pub fn chains(&self) -> impl Iterator<Item = &[File]> {
        let passed = self.passed.iter().map(|(_, chain)| chain.as_slice());
        std::iter::once(self.chain.as_slice()).chain(passed)
    }

    /// Returns its files, each chain's in its order: where it passes a
    /// member, the file at which it comes to the member and the file from
    /// which it goes on, one after the other.
    pub fn files(&self) -> impl Iterator<Item = &File> {
        self.chains().flatten()
    }
}

/// Returns the files of `files` that `avoided` does not hold: those of a
/// member by which a route may come to it and go on from it.
fn passable(files: &Files, avoided: &Files) -> Files {
    files.difference(avoided).cloned().collect()
}

/// Returns the route from the member at `from` of `members`, which stand in
/// the order of their names, to the member at `to`, on `edges`, taking no
/// step in `avoided`; none where there is none. A route passes a member by
/// a file of it outside `avoided`, coming and going (1.32); it may start at
/// any file of its first member and end at any file of the other. Of the
/// routes, the one that passes the fewest members, of those the one whose
/// members passed come first by their names, each chain between two the
/// one that [`chain_avoiding`] finds; so a route that passes no member is
/// the chain that a member's files have to the other's. A member with one
/// such file at most is never passed: the chain to it and the chain on from
/// it are one chain through that file, which passes one member fewer; so
/// at the grain of files a route passes none.
pub(super) fn route(
    members: &[(Member, Files)],
    (from, to): (usize, usize),
    edges: &Edges,
    avoided: &Files,
) -> Option<Route> {
    let (start, end) = (&members.get(from)?.1, &members.get(to)?.1);
    if let Some(chain) = chain_avoiding(start, end, edges, avoided) {
        return Some(Route::direct(chain));
    }
    #[cfg(test)]
    if super::fault::carries(super::fault::Fault::JoinsNoMember) {
        return None;
    }
    let passed: Vec<(usize, Files)> = members
        .iter()
        .enumerate()
        .filter(|(at, _)| *at != from && *at != to)
        .map(|(at, (_, files))| (at, passable(files, avoided)))
        .filter(|(_, files)| files.len() > 1)
        .collect();
    let chain = |one: &Files, other: &Files| chain_avoiding(one, other, edges, avoided);
    let left = left(&passed, end, &chain);
    let next = |from: &Files, more: usize| {
        passed
            .iter()
            .filter(|(at, _)| left.get(at) == Some(&more))
            .find_map(|(at, files)| Some((*at, files, chain(from, files)?)))
    };
    let fewest = passed.iter().filter_map(|(at, files)| {
        let more = *left.get(at)?;
        chain(start, files).map(|_| more)
    });
    let mut more = fewest.min()?;
    let (mut at, mut files, first) = next(start, more)?;
    let mut route = Route::direct(first);
    loop {
        let member = members.get(at)?.0.clone();
        if more == 0 {
            route.passed.push((member, chain(files, end)?));
            return Some(route);
        }
        more -= 1;
        let (after, after_files, on) = next(files, more)?;
        route.passed.push((member, on));
        (at, files) = (after, after_files);
    }
}

/// Returns, for each member of `passed`, by its place, how many members a
/// route from it to `end` passes after it, at fewest, where `chain` gives
/// the chain between two members' files; none of a member with no route to
/// `end`.
fn left(
    passed: &[(usize, Files)],
    end: &Files,
    chain: &impl Fn(&Files, &Files) -> Option<Vec<File>>,
) -> BTreeMap<usize, usize> {
    let mut left: BTreeMap<usize, usize> = BTreeMap::new();
    let mut level: Vec<&(usize, Files)> = passed
        .iter()
        .filter(|(_, files)| chain(files, end).is_some())
        .collect();
    let mut more = 0;
    while !level.is_empty() {
        for (at, _) in &level {
            left.insert(*at, more);
        }
        more += 1;
        level = passed
            .iter()
            .filter(|(at, files)| {
                !left.contains_key(at) && level.iter().any(|(_, next)| chain(files, next).is_some())
            })
            .collect();
    }
    left
}
