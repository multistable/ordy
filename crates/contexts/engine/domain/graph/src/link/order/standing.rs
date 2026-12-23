// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether some allowed order of a codebase's projects puts each root of a set of pairs before another, decided with no order and no choice of givers gone over (2.36 of `docs/spec/graph.md`).

use std::collections::{BTreeMap, BTreeSet};

#[cfg(test)]
use super::counted;
use super::{Before, Givers};

/// Returns each project that gives the root at the place `root` among
/// `givers`, with the root's place among the roots that the project
/// gives.
fn of(givers: &Givers, root: u32) -> &[(u32, u32)] {
    let at = usize::try_from(root).ok();
    let given = at.and_then(|at| givers.get(at));
    given.map_or(&[], Vec::as_slice)
}

/// Returns, for each project that waits, the roots that it waits for:
/// what `pairs` ask of the projects of `givers`; none where one of them
/// asks what no order gives. A root stands where the order first has a
/// project that gives it, at that project's place for it. So a pair, one
/// root before another, says of each project that gives the second: it
/// gives the first at an earlier place, or at the same place, its
/// inferred roots standing in either order, or another project that gives
/// the first stands before it, which is a wait for the first root.
fn waits(givers: &Givers, pairs: &[Before]) -> Option<BTreeMap<u32, BTreeSet<u32>>> {
    let mut waits: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    for (earlier, later) in pairs {
        let (first, second) = (of(givers, *earlier), of(givers, *later));
        if first.is_empty() || second.is_empty() {
            return None;
        }
        for (project, place) in second {
            #[cfg(test)]
            counted::step();
            let own = first.iter().find(|(giver, _)| giver == project);
            if own.is_some_and(|(_, at)| at <= place) {
                continue;
            }
            if first.iter().all(|(giver, _)| giver == project) {
                return None;
            }
            waits.entry(*project).or_default().insert(*earlier);
        }
    }
    Some(waits)
}

/// Returns whether an allowed order puts the first root of each pair of
/// `pairs` before its second, where the projects of `givers` give the
/// roots and the project `first` stands first (2.36), or the projects
/// stand in any order where there is none (2.59). Each project waits for
/// the roots that [`waits`] gives it: each must be brought by another
/// project that stands before it. A project that waits for nothing may
/// stand at once, the project `first` among these or no order stands
/// so; and then any project all of whose roots are brought by those
/// that stand, until none waits, or none of those that wait can stand.
/// A project that stands only helps the others, so no choice is ever
/// taken back, and the cost is the waits times the givers.
pub(in crate::link) fn admits(givers: &Givers, first: Option<u32>, pairs: &[Before]) -> bool {
    let Some(mut waits) = waits(givers, pairs) else {
        return false;
    };
    if first.is_some_and(|first| waits.contains_key(&first)) {
        return false;
    }
    let wanted: BTreeSet<u32> = waits.values().flatten().copied().collect();
    let stands = |waits: &BTreeMap<u32, BTreeSet<u32>>, root: u32| {
        let mut bringers = of(givers, root).iter();
        bringers.any(|(giver, _)| !waits.contains_key(giver))
    };
    loop {
        let brought: BTreeSet<u32> = wanted
            .iter()
            .copied()
            .filter(|root| stands(&waits, *root))
            .collect();
        let before = waits.len();
        waits.retain(|_, roots| {
            #[cfg(test)]
            counted::step();
            !roots.iter().all(|root| brought.contains(root))
        });
        if waits.is_empty() || waits.len() == before {
            return waits.is_empty();
        }
    }
}
