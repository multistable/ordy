// SPDX-License-Identifier: MIT OR Apache-2.0
//! What one lookups assumed beyond what was kept below them, folded into it: each thing that it assumed and what was kept did not hold, numbered on from what was kept, and each that it held already taken as kept, so that lookups over what was kept assume neither again.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::{Assumed, Assumptions, Choice, Group, Orders};

/// What one lookups assumed beyond what was kept below them, with where
/// their own numbers start: what [`Orders::fold`] keeps.
pub(in crate::link) struct Learnt {
    /// How many things assumed were kept when the lookups began.
    assumed: usize,
    /// How many lists of holders were kept then.
    holders: usize,
    /// How many groups were kept then.
    groups: usize,
    /// What the lookups assumed beyond.
    own: Assumptions,
}

/// How the groups of what one lookups assumed are numbered once folded
/// into what was kept.
pub(in crate::link) struct Renumbered {
    /// How many groups were kept when the lookups began.
    from: usize,
    /// The number of each of their own groups, in their order.
    groups: Vec<Group>,
}

impl Renumbered {
    /// Returns the number that the group `group` of the lookups has once
    /// folded: a group kept keeps its number.
    pub(in crate::link) fn group(&self, group: Group) -> Group {
        let own = group.checked_sub(self.from);
        own.and_then(|own| self.groups.get(own).copied())
            .unwrap_or(group)
    }
}

/// Returns `at`, a number of the lookups that began where `from` were
/// kept, as `own` numbers those above `from` once folded.
fn renumbered(at: usize, from: usize, own: &[usize]) -> usize {
    let mine = at.checked_sub(from);
    mine.and_then(|mine| own.get(mine).copied()).unwrap_or(at)
}

impl Learnt {
    /// Returns whether the orders assumed nothing beyond what was kept.
    #[cfg(test)]
    pub(in crate::link) fn nothing(&self) -> bool {
        let Assumptions {
            assumed,
            holders,
            listed,
            chosen,
            numbered,
            groups,
            grouped,
        } = &self.own;
        assumed.is_empty()
            && holders.is_empty()
            && listed.is_empty()
            && chosen.is_empty()
            && numbered.is_empty()
            && groups.is_empty()
            && grouped.is_empty()
    }
}

impl Orders {
    /// Returns what these orders assumed beyond what was kept below them,
    /// and forgets it.
    pub(in crate::link) fn learnt(&mut self) -> Learnt {
        let kept = self.below();
        Learnt {
            assumed: kept.map_or(0, |kept| kept.assumed.len()),
            holders: kept.map_or(0, |kept| kept.holders.len()),
            groups: kept.map_or(0, |kept| kept.groups.len()),
            own: std::mem::take(&mut self.own),
        }
    }

    /// Keeps below what `learnt`, assumed by orders over these, assumed
    /// beyond them, in its order, and returns how its groups are numbered
    /// here.
    pub(in crate::link) fn fold(&mut self, learnt: Learnt) -> Renumbered {
        self.keep();
        let kept = Arc::make_mut(self.below.get_or_insert_with(Arc::default));
        let Learnt {
            assumed,
            holders,
            groups,
            own,
        } = learnt;
        let mut lists = Vec::with_capacity(own.holders.len());
        for held in own.holders {
            let fresh = kept.holders.len();
            let at = *kept.listed.entry(Arc::clone(&held)).or_insert(fresh);
            if at == fresh {
                kept.holders.push(held);
            }
            lists.push(at);
        }
        let mut choices = Vec::with_capacity(own.assumed.len());
        for choice in own.assumed {
            let at = choice.map_or(0, |choice| {
                let before = renumbered(choice.before, assumed, &choices);
                let list = renumbered(choice.holders, holders, &lists);
                fold_choice(kept, (before, choice.root, list))
            });
            choices.push(at);
        }
        let mut numbered = Vec::with_capacity(own.groups.len());
        for members in own.groups {
            let members = members
                .iter()
                .map(|member| renumbered(*member, assumed, &choices));
            let mut members: Vec<Assumed> = members.collect();
            members.sort_unstable();
            members.dedup();
            let members: Arc<[Assumed]> = members.into();
            let fresh = kept.groups.len();
            let at = *kept.grouped.entry(Arc::clone(&members)).or_insert(fresh);
            if at == fresh {
                kept.groups.push(members);
            }
            numbered.push(at);
        }
        for ((first, before, root, list), with) in own.chosen {
            let before = renumbered(before, assumed, &choices);
            let list = renumbered(list, holders, &lists);
            let with = with.map(|with| renumbered(with, assumed, &choices));
            kept.chosen
                .entry((first, before, root, list))
                .or_insert(with);
        }
        Renumbered {
            from: groups,
            groups: numbered,
        }
    }
}

/// Returns the number that `kept` gives the thing assumed after the
/// choice `(before, root, list)`, kept anew where it held none.
fn fold_choice(kept: &mut Assumptions, (before, root, list): (Assumed, u32, usize)) -> Assumed {
    let fresh = kept.assumed.len();
    let numbered: &mut BTreeMap<(Assumed, u32, usize), Assumed> = &mut kept.numbered;
    let at = *numbered.entry((before, root, list)).or_insert(fresh);
    if at == fresh {
        kept.assumed.push(Some(Choice {
            before,
            root,
            holders: list,
        }));
    }
    at
}
