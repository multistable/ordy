// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rule changes of a head against the trees of its base, where every tree gives them, in their order (3.12 of `docs/spec/check.md`).

use super::compared;
use super::stood::{Stood, decided};
use super::{RuleChange, RuleFiles};
use crate::resolve::Resolved;

/// Returns each rule change of the head, whose rule files are `head` and
/// whose declarations resolved on its paths make `made`, against the trees
/// of the base `bases`, where every one of them gives it, as the first
/// gives it, in the order of their words, `removed`, `declined`, `changed`,
/// then `added`, so that a bound never hides a rule that is gone behind
/// additions, then of their places, their codes and their keys (3.12 of
/// `docs/spec/check.md`): none where no base is given. A rule that the head
/// adds is none.
///
/// An exception or an accept added is listed where the rule that it names
/// stood in the tree, and a local file's grant where its unit stood, as
/// `stood` gives what stood in the tree at each place of `bases`: asked
/// only of a tree against which the head adds one of them, and where it
/// gives none, every one is listed.
#[must_use]
pub fn rule_changes(
    bases: &[&RuleFiles],
    (head, made): (&RuleFiles, &Resolved),
    mut stood: impl FnMut(usize) -> Option<Stood>,
) -> Vec<RuleChange> {
    let mut each = bases.iter().enumerate().map(|(at, base)| {
        let mut changes = compared::against(base, head);
        if changes.iter().any(|change| decided(change).is_some()) {
            let stood = stood(at);
            changes.retain(|change| {
                let loosened = |stood: &Stood| {
                    decided(change).is_none_or(|decided| stood.loosened(decided, made))
                };
                stood.as_ref().is_none_or(loosened)
            });
        }
        changes
    });
    let Some(first) = each.next() else {
        return Vec::new();
    };
    let others: Vec<Vec<RuleChange>> = each.collect();
    let mut changes: Vec<RuleChange> = first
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
