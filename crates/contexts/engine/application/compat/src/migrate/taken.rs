// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a migration keeps of its exceptions and accepts once what it writes is judged on the head: each exception that masks a breach of its rule or a step of one, and, of the ignored imports labelled debt or not labelled, the accepts of the breaches that they hide, each named by its two ends, so that what compat leaves out stays counted and owed (16.5 to 16.7 of `docs/spec/rules.md`). On a rule that judges what its members name, a hidden breach is the ignored import itself; on one that follows routes, one ignored import may hide several.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Graph, Role};
use rules::{Forbidden, Identity, Member};

use super::drafts::{Aside, Drafted, Target, Unit};
use super::judged::{back, forest, judged, paths_of};
use super::places::text;
use super::read::Aside as Kind;
use super::written::{Settings, writ};

/// Returns the text and the path, where it is a file's, of `member`.
fn member(member: &Member) -> (String, Option<String>) {
    match member {
        Member::File(path) => (text(path), Some(path.clone())),
        Member::Unit(name) => (format!("unit:{name}"), None),
    }
}

/// Returns the accept of the breach `identity` of the rule `target`, with
/// the words of `debts`, the accepts drafted from the ignored imports that
/// hide it.
fn accept(identity: &Identity, target: &Target, debts: &[&Aside]) -> Option<Aside> {
    let (from, to) = match identity {
        Identity::Forbid {
            member: of,
            reached,
            ..
        } => {
            let to = match reached {
                Forbidden::File(path) => (text(path), Some(path.clone())),
                Forbidden::Package(name) => (format!("ext:{name}"), None),
                Forbidden::Missing(name) => (format!("missing:{name}"), None),
            };
            (member(of), to)
        }
        Identity::Acyclic { first, second, .. } => (member(first), member(second)),
    };
    let first = debts.first()?;
    let mut reasons: Vec<&str> = Vec::new();
    for debt in debts {
        if !reasons.contains(&debt.why.as_str()) {
            reasons.push(&debt.why);
        }
    }
    Some(Aside {
        target: target.clone(),
        kind: Kind::Accept,
        from: vec![from.0],
        to: vec![to.0],
        paths: (from.1.into_iter().collect(), to.1.into_iter().collect()),
        why: reasons.join(" "),
        owner: debts.iter().find_map(|debt| debt.owner.clone()),
        ignore: first.ignore,
    })
}

/// Returns each rule's id with the contract and the target that it is,
/// as `ruled` gives each contract's ids: its declared rules first, then
/// the rules of its units' layers.
fn targets(
    contracts: &[Drafted],
    ruled: &[(Vec<String>, Option<String>, Vec<String>)],
) -> BTreeMap<String, (usize, Target)> {
    let mut targets = BTreeMap::new();
    for (of, (drafted, (ids, _, _))) in contracts.iter().zip(ruled).enumerate() {
        let declared = (0..drafted.rules.len()).map(Target::Declared);
        let layered = drafted.layered.iter().flat_map(|(folder, layers)| {
            layers
                .iter()
                .map(|layer| Target::Layer(folder.clone(), layer.clone()))
        });
        for (id, target) in ids.iter().zip(declared.chain(layered)) {
            targets.insert(id.clone(), (of, target));
        }
    }
    targets
}

/// Keeps, of the exceptions of `contracts`, those that mask a breach of
/// their rule or a step of one when what they and `units` write is judged
/// on `graph`, and writes their accepts as the accepts of the breaches
/// that they hide; and records which ignored imports each contract keeps.
///
/// # Errors
///
/// Where what the migration writes does not read back, a fault of its own.
pub(super) fn kept<R: Role>(
    graph: &Graph<'_, R>,
    (contracts, units): (&mut [Drafted], &BTreeMap<String, Unit>),
    settings: &Settings,
) -> Result<(), String> {
    let writ = writ(contracts, units, settings);
    let paths = paths_of(graph);
    let back = back(&writ.files, &paths)?;
    let forest = forest(graph, &back, &paths)?;
    let united = graph.with_units(&forest);
    let judged = judged(&united, &back, &paths);
    let places: BTreeMap<(String, u32), (usize, usize)> = writ
        .placed
        .iter()
        .map(|(key, place)| ((place.file.clone(), place.line), *key))
        .collect();
    let mut kept: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut debts: BTreeMap<String, Vec<(usize, usize)>> = BTreeMap::new();
    for (placed, used) in back.resolved.asides.iter().zip(&judged.used) {
        let place = (placed.aside.place.file.clone(), placed.aside.place.line);
        let (Some(key), Some(rule), true) = (places.get(&place), &placed.rule, *used) else {
            continue;
        };
        match placed.aside.taken {
            declarations::Taken::Exception => {
                kept.insert(*key);
            }
            declarations::Taken::Accept { .. } => debts.entry(rule.clone()).or_default().push(*key),
        }
    }
    let targets = targets(contracts, &writ.ruled);
    let mut accepts: Vec<(usize, Aside)> = Vec::new();
    for (rule, hidden) in back.rules.iter().zip(&judged.hidden) {
        let (Some((of, target)), Some(keys)) = (targets.get(&rule.id), debts.get(&rule.id)) else {
            continue;
        };
        let drafted: Vec<&Aside> = keys
            .iter()
            .filter_map(|(of, at)| contracts.get(*of)?.asides.get(*at))
            .collect();
        for identity in hidden {
            accepts.extend(accept(identity, target, &drafted).map(|aside| (*of, aside)));
        }
        for (of, at) in keys {
            kept.insert((*of, *at));
        }
    }
    for (of, drafted) in contracts.iter_mut().enumerate() {
        let mut at = 0;
        let held = &mut drafted.held;
        drafted.asides.retain(|aside| {
            let keep = kept.contains(&(of, at));
            if keep {
                held.insert(aside.ignore);
            }
            at += 1;
            keep && aside.kind == Kind::Exception
        });
    }
    for (of, aside) in accepts {
        if let Some(drafted) = contracts.get_mut(of) {
            drafted.asides.push(aside);
        }
    }
    Ok(())
}
