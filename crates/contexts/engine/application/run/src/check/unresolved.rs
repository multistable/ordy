// SPDX-License-Identifier: MIT OR Apache-2.0
//! The unresolved calls that a check leaves unchecked: those that stand where a rule that passed on what is certain follows, each once (4.1 of `docs/spec/check.md`).

use std::collections::BTreeSet;

use graph::{
    Atoms, Certainty, DISCOVERY, FileId, Head, PROGRAM, STRING, Set, Signs, UnresolvedCall,
};
use rules::{Changes, Rule, Verdict, universe_set};

use crate::calls::UnresolvedCalls;

/// The mechanisms that a call that loads a module by its name may take
/// (2.70, 2.84 and 2.87 of `docs/spec/graph.md`).
const WAYS: [&str; 3] = [STRING, DISCOVERY, PROGRAM];

/// Returns whether a load that an unresolved call makes could change what
/// `rule` says: it follows one of the mechanisms that such a call may
/// take, and judges more than import statements, as a forbid with
/// `direct = true` does not.
fn counts(rule: &Rule) -> bool {
    let mut labels = rule.followed.labels();
    !rule.names() && (labels.len() == 0 || labels.any(|label| WAYS.contains(&label)))
}

/// Returns the files, its own among them, that the subject of `rule` loads
/// on the possible graph of `head` that it follows within its universe,
/// avoiding its set to avoid, from which no route goes on but where it
/// starts; none where its sets name the member in hand (no graph judges it).
fn loaded(head: &Atoms<'_, Head>, rule: &Rule) -> Set<Head> {
    let graph = head.graph();
    let signs = Signs {
        positive: Certainty::Possible,
        negative: Certainty::Certain,
        followed: &rule.followed,
    };
    let none = || Set::of_files([], []);
    let universe = universe_set(head, &rule.universe);
    let members = head.set_within(&rule.form.subject().set, signs, None, &universe);
    let avoided = rule.form.avoiding().map_or_else(
        || Ok(none()),
        |avoiding| head.set_within(avoiding, signs.flipped(), None, &universe),
    );
    let (Ok(members), Ok(avoided)) = (members, avoided) else {
        return none();
    };
    let view = graph
        .view(Certainty::Possible, &rule.followed)
        .within(&universe);
    let reached = view.reach(&members, &avoided);
    let onward =
        |file: &FileId<Head>| members.holds_file(graph, *file) || !avoided.holds_file(graph, *file);
    Set::of_files(reached.files(graph).filter(onward), [])
}

/// Returns how many of `calls`, the head's unresolved calls, stand where
/// a rule of `rules` that `changes` does not judge broken follows: of each
/// rule that such a call could change, the files of its subject and those
/// that the subject loads; each call once, however many rules it stands
/// under. A check with no such call walks nothing.
pub(crate) fn unchecked(
    head: &Atoms<'_, Head>,
    (rules, changes): (&[Rule], &Changes<'_>),
    calls: &[UnresolvedCall],
) -> UnresolvedCalls {
    let graph = head.graph();
    let mut left: BTreeSet<FileId<Head>> = calls
        .iter()
        .filter_map(|call| graph.file(&call.file))
        .collect();
    let mut under: BTreeSet<&str> = BTreeSet::new();
    let broken = |place| {
        changes
            .standing(place)
            .is_none_or(|it| it.verdict == Verdict::Broken)
    };
    let passed = rules
        .iter()
        .enumerate()
        .filter(|&(place, rule)| counts(rule) && !broken(place));
    for (_, rule) in passed {
        if left.is_empty() {
            break;
        }
        let loaded = loaded(head, rule);
        left.retain(|file| {
            let within = loaded.holds_file(graph, *file);
            if within {
                under.extend(graph.path(*file));
            }
            !within
        });
    }
    UnresolvedCalls::of(calls, |path| under.contains(path))
}
