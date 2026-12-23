// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rule changes of a head against the trees of its base, where every tree gives them, in their order (3.12 of `docs/spec/check.md`).

use super::compared;
use super::{RuleChange, RuleFiles};

/// Returns each rule change of the head `head` against the trees of the
/// base `bases`, where every one of them gives it, as the first gives it,
/// in the order of their words, `removed`, `declined`, `changed`, then
/// `added`, so that a bound never hides a rule that is gone behind
/// additions, then of their places, their codes and their keys (3.12 of
/// `docs/spec/check.md`): none where no base is given. A rule that the
/// head adds is none.
#[must_use]
pub fn rule_changes(bases: &[&RuleFiles], head: &RuleFiles) -> Vec<RuleChange> {
    let Some((first, rest)) = bases.split_first() else {
        return Vec::new();
    };
    let others: Vec<Vec<RuleChange>> = rest
        .iter()
        .map(|base| compared::against(base, head))
        .collect();
    let mut changes: Vec<RuleChange> = compared::against(first, head)
        .into_iter()
        .filter(|change| {
            others
                .iter()
                .all(|other| other.iter().any(|each| each.same(change)))
        })
        .collect();
    changes.sort_by(|one, other| {
        let key = |change: &RuleChange| {
            (
                change.rank(),
                change.place.file.clone(),
                change.place.line,
                change.code.clone(),
                change.key().map(str::to_owned),
            )
        };
        key(one).cmp(&key(other))
    });
    changes
}
