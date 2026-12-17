// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a migration keeps of its exceptions and accepts once what it writes is judged on the head: each exception that masks a breach of its rule or a step of one, and, of the ignored imports labelled debt or not labelled, the accepts of the breaches that they hide, each named by its two ends, so that what compat leaves out stays counted and owed (16.5 to 16.7 of `docs/spec/rules.md`). On a rule that judges what its members name, a hidden breach is the ignored import itself; on one that follows routes, one ignored import may hide several, and one that hides none, where another route still breaks the rule, is dropped and listed.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Graph, Role, Selector};
use rules::{Forbidden, Identity, Imports, Member, Rule, judge_all_without};

use super::drafts::{Aside, Drafted, Target, Unit};
use super::judged::{Judged, back, forest, judged, paths_of};
use super::read::Aside as Kind;
use super::written::{Settings, writ};

/// Returns the text and the path, where it is a file's, of `member`.
fn member(member: &Member) -> (String, Option<String>) {
    match member {
        Member::File(path) => (Selector::written_path(path), Some(path.clone())),
        Member::Unit(name) => (Selector::written_unit(name), None),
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
                Forbidden::File(path) => (Selector::written_path(path), Some(path.clone())),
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

/// An accept as read back: its place among the judged ones, and its
/// contract's place and its own among the contract's.
type Debt = (usize, (usize, usize));

/// Returns the breaches of `rule` on `graph` with the cut of `design`'s
/// imports and the imports of `masks`.
fn breaches<'m, R: Role + 'm>(
    graph: &Graph<'_, R>,
    rule: &Rule,
    (design, masks): (&Imports<R>, impl Iterator<Item = &'m Imports<R>>),
) -> BTreeSet<Identity> {
    let mut imports = design.clone();
    for mask in masks {
        imports.extend(mask.clone());
    }
    let cut = graph::Cut::of(imports.edges.iter().copied());
    let judged = judge_all_without(graph, std::slice::from_ref(rule), &[&cut]);
    let judged = judged.into_iter().flatten();
    judged
        .flat_map(|judgment| judgment.breaches.into_iter().map(|breach| breach.identity))
        .collect()
}

/// Returns the keys of the accepts `debts` of the rule at `at`, each with
/// its place among `judged`'s, which hide a breach, where together they
/// hide `hidden`: each that hides one alone, and each without which the
/// debts still kept hide fewer, taken one at a time in their order, so
/// that two debts that hide a breach together are never both dropped, and
/// those dropped can all be deleted at once.
fn holding<R: Role>(
    graph: &Graph<'_, R>,
    (rule, at, hidden): (&Rule, usize, &[Identity]),
    debts: &[Debt],
    judged: &Judged<R>,
) -> Vec<(usize, usize)> {
    let keys = || debts.iter().map(|(_, key)| *key);
    if debts.len() < 2 {
        return keys().collect();
    }
    let (Some(design), Some(Some(judgment))) = (judged.designs.get(at), judged.judgments.get(at))
    else {
        return keys().collect();
    };
    let open: BTreeSet<Identity> = judgment
        .breaches
        .iter()
        .map(|breach| breach.identity.clone())
        .collect();
    let left: BTreeSet<Identity> = open
        .iter()
        .filter(|identity| !hidden.contains(identity))
        .cloned()
        .collect();
    let mask = |place: usize| judged.masks.get(place);
    let mut kept: Vec<&Debt> = debts.iter().collect();
    for debt in debts {
        let (place, _) = debt;
        let alone = breaches(graph, rule, (design, mask(*place).into_iter()));
        let others = kept.iter().filter(|(other, _)| other != place);
        let without = breaches(
            graph,
            rule,
            (design, others.filter_map(|(other, _)| mask(*other))),
        );
        if alone == open && without == left {
            kept.retain(|(other, _)| other != place);
        }
    }
    kept.into_iter().map(|(_, key)| *key).collect()
}

/// Keeps, of the exceptions of `contracts`, those that mask a breach of
/// their rule or a step of one when what they and `units` write is judged
/// on `graph`, and writes their accepts as the accepts of the breaches
/// that they hide; and records which ignored imports each contract keeps:
/// each exception kept, and each accept among those that hide a breach.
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
    let mut debts: BTreeMap<String, Vec<Debt>> = BTreeMap::new();
    let asides = back.resolved.asides.iter().zip(&judged.used).enumerate();
    for (place, (placed, used)) in asides {
        let at = (placed.aside.place.file.clone(), placed.aside.place.line);
        let (Some(key), Some(rule), true) = (places.get(&at), &placed.rule, *used) else {
            continue;
        };
        match placed.aside.taken {
            declarations::Taken::Exception => {
                kept.insert(*key);
            }
            declarations::Taken::Accept { .. } => {
                debts.entry(rule.clone()).or_default().push((place, *key));
            }
        }
    }
    let targets = targets(contracts, &writ.ruled);
    let mut accepts: Vec<(usize, Aside)> = Vec::new();
    for (at, (rule, hidden)) in back.rules.iter().zip(&judged.hidden).enumerate() {
        let (Some((of, target)), Some(debts), false) = (
            targets.get(&rule.id),
            debts.get(&rule.id),
            hidden.is_empty(),
        ) else {
            continue;
        };
        let holding = holding(&united, (rule, at, hidden), debts, &judged);
        let drafted: Vec<&Aside> = holding
            .iter()
            .filter_map(|(of, at)| contracts.get(*of)?.asides.get(*at))
            .collect();
        for identity in hidden {
            accepts.extend(accept(identity, target, &drafted).map(|aside| (*of, aside)));
        }
        kept.extend(holding);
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
