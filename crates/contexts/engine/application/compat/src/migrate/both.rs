// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each rule that a migration writes judged on the head both ways, on the files that it judges as it is written and on those that compat's walk names: a rule that names its universe judges every file of the root packages, and leaves out a path that compat leaves out only where judging it finds a breach that compat does not; and the layers of a unit, which judge the source files, are kept where they find compat's breaches.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Cut, Graph, Node, Role, Selector, Witness};
use rules::{Breach, Identity, Named, Proof, Rule, Universe, judge_all_without};

use super::Cause;
use super::drafts::{Drafted, Form, Target, Unit};
use super::judged::{back, cuts, forest, paths_of};
use super::places::Standing;
use super::taken::targets;
use super::written::{Settings, writ};

/// The cuts of each rule judged, in one of the two ways that a rule is judged: with its exceptions' cut, or with its accepts' too.
type Ways<'c, R> = Vec<&'c Cut<R>>;

/// A breach found, by the way in which its rule was judged and its identity.
type Found = (usize, Identity);

/// Returns the universe that `text` names.
///
/// # Errors
///
/// Where it reads as none, which a migration's never do.
fn universe(text: &str) -> Result<Universe, String> {
    let selector = Selector::read(text, "").map_err(|fault| format!("{fault:?}"))?;
    let named = Named::of(selector).ok_or_else(|| format!("`{text}` names no universe"))?;
    Ok(Universe::Named(named))
}

/// Returns the breaches of each of `rules` on `graph`, each rule without
/// the imports of its place in each of `cuts`, by their identities, once
/// for each of them; none of a rule that is unbound.
fn breaches<R: Role>(
    graph: &Graph<'_, R>,
    rules: &[Rule],
    cuts: &[Ways<'_, R>],
) -> Vec<BTreeMap<Found, Breach<R>>> {
    let mut found: Vec<BTreeMap<Found, Breach<R>>> =
        rules.iter().map(|_| BTreeMap::new()).collect();
    for (way, cuts) in cuts.iter().enumerate() {
        let judged = judge_all_without(graph, rules, cuts);
        for (held, judgment) in found.iter_mut().zip(judged) {
            let breaches = judgment.into_iter().flat_map(|judgment| judgment.breaches);
            held.extend(breaches.map(|breach| ((way, breach.identity.clone()), breach)));
        }
    }
    found
}

/// Returns the paths of the files of `graph` that the chains of `proof`
/// pass.
fn passed<R: Role>(graph: &Graph<'_, R>, proof: &Proof<R>) -> Vec<String> {
    let along = |witness: &Witness<R>| -> Vec<Node<R>> {
        let ends = witness.hops.iter().filter_map(graph::Hop::to);
        std::iter::once(witness.start).chain(ends).collect()
    };
    let nodes = match proof {
        Proof::Chain(witness) => along(witness),
        Proof::Hop(hop) => std::iter::once(Node::File(hop.from()))
            .chain(hop.to())
            .collect(),
        Proof::Cycle { there, back } => there
            .witnesses()
            .chain(back.witnesses())
            .flat_map(along)
            .collect(),
    };
    let files = nodes.into_iter().filter_map(|node| match node {
        Node::File(file) => graph.path(file).map(str::to_owned),
        Node::External(_) => None,
    });
    files.collect()
}

/// Returns the paths that `rule`, which judges the files of `top` or of the
/// root packages, and those of `joined`, must leave out to find on `graph`
/// the breaches `walked` alone, which it finds on compat's walk: those that
/// hold a file that a breach beside them passes, until none is left.
///
/// # Errors
///
/// Those of [`universe`].
fn left_out<R: Role>(
    graph: &Graph<'_, R>,
    (rule, top, joined): (&Rule, Option<&str>, &[Standing]),
    (cuts, walked): (&[Ways<'_, R>], &BTreeSet<Found>),
    settings: &Settings<'_>,
) -> Result<Vec<String>, String> {
    let mut left: BTreeSet<String> = BTreeSet::new();
    loop {
        let named: Vec<String> = left.iter().cloned().collect();
        let mut rule = rule.clone();
        rule.universe = universe(&settings.places.universe_of(top, (&named, joined)))?;
        let found = breaches(graph, std::slice::from_ref(&rule), cuts);
        let beside = found
            .iter()
            .flatten()
            .filter(|(key, _)| !walked.contains(*key));
        let passed = beside.flat_map(|(_, breach)| passed(graph, &breach.proof));
        let before = left.len();
        let outside = passed.filter_map(|path| settings.places.outside(&path).map(str::to_owned));
        left.extend(outside);
        if left.len() == before {
            return Ok(named);
        }
    }
}

/// Judges what `contracts` and `units` write both ways on `graph`: gives
/// each rule that names its universe the paths that it leaves out, each
/// listed; and returns, by its contract's place and its path or its
/// match's, each container whose layers' rules find on the files that they
/// judge other breaches than on compat's walk.
///
/// # Errors
///
/// Where what the migration writes does not read back, a fault of its own.
pub(super) fn judged<R: Role>(
    graph: &Graph<'_, R>,
    (contracts, units): (&mut [Drafted], &BTreeMap<String, Unit>),
    settings: &Settings<'_>,
) -> Result<BTreeSet<(usize, String)>, String> {
    let writ = writ(contracts, units, settings);
    let paths = paths_of(graph);
    let back = back(&writ.files, &paths)?;
    let forest = forest(graph, &back, &paths)?;
    let united = graph.with_units(&forest);
    let cuts = cuts(&united, &back);
    let targets = targets(contracts, &writ.ruled);
    let found = breaches(&united, &back.rules, &ways(&cuts, &[]));
    let mut asked: Vec<(usize, &(usize, Target), Rule)> = Vec::new();
    for (at, (rule, found)) in back.rules.iter().zip(&found).enumerate() {
        let Some(target) = targets.get(&rule.id) else {
            continue;
        };
        let top = top(contracts, target);
        if found.is_empty() && matches!(target.1, Target::Declared(_)) {
            continue;
        }
        let mut rule = rule.clone();
        let walk = settings.places.walk_text(joined(contracts, target));
        rule.universe = universe(&match top {
            Some(top) => format!("\"//{top}\" intersect ({walk})"),
            None => walk,
        })?;
        asked.push((at, target, rule));
    }
    let places: Vec<usize> = asked.iter().map(|(at, _, _)| *at).collect();
    let rules: Vec<Rule> = asked.iter().map(|(_, _, rule)| rule.clone()).collect();
    let walked = breaches(&united, &rules, &ways(&cuts, &places));
    let mut parted = BTreeSet::new();
    let mut named: Vec<(usize, usize, Vec<String>)> = Vec::new();
    for ((at, (of, target), _), walked) in asked.iter().zip(&walked) {
        let walked: BTreeSet<Found> = walked.keys().cloned().collect();
        let same = found.get(*at).is_some_and(|found| found.keys().eq(&walked));
        if same {
            continue;
        }
        match target {
            Target::Layer((matched, path), _) => {
                let held = matched.and_then(|at| settings.matches.get(at));
                let path = held.map_or_else(|| path.clone(), super::drafts::Match::path);
                parted.insert((*of, path));
            }
            Target::Declared(place) => {
                let Some(rule) = back.rules.get(*at) else {
                    continue;
                };
                let target = (*of, target.clone());
                let alone = ways(&cuts, &[*at]);
                let rule = (rule, top(contracts, &target), joined(contracts, &target));
                let left = left_out(&united, rule, (&alone, &walked), settings)?;
                named.push((*of, *place, left));
            }
        }
    }
    if !parted.is_empty() {
        return Ok(parted);
    }
    for (of, place, left) in named {
        let Some(drafted) = contracts.get_mut(of) else {
            continue;
        };
        for path in &left {
            drafted.list(Cause::LeftOut, (path, None), None);
        }
        if let Some(rule) = drafted.rules.get_mut(place) {
            rule.left_out = left;
        }
    }
    Ok(BTreeSet::new())
}

/// Returns the folder that the rule `target` of `contracts` judges, where
/// it judges less than the root packages.
fn top<'d>(contracts: &'d [Drafted], (of, target): &(usize, Target)) -> Option<&'d str> {
    let Target::Declared(place) = target else {
        return None;
    };
    match &contracts.get(*of)?.rules.get(*place)?.form {
        Form::Acyclic { top, .. } => Some(top),
        Form::Forbid { .. } | Form::Siblings(_) => None,
    }
}

/// Returns what the universe of the rule `target` of `contracts` joins to
/// the root packages.
fn joined<'d>(contracts: &'d [Drafted], (of, target): &(usize, Target)) -> &'d [Standing] {
    let Target::Declared(place) = target else {
        return &[];
    };
    let rule = contracts.get(*of).and_then(|held| held.rules.get(*place));
    rule.map_or(&[], |rule| &rule.joined)
}

/// Returns `cuts`, each way's for each rule, of the rules at `places` alone
/// where some are given.
fn ways<'c, R: Role>(cuts: &'c [Vec<Cut<R>>; 2], places: &[usize]) -> Vec<Ways<'c, R>> {
    let way = |cuts: &'c Vec<Cut<R>>| -> Ways<'c, R> {
        if places.is_empty() {
            return cuts.iter().collect();
        }
        places.iter().filter_map(|at| cuts.get(*at)).collect()
    };
    cuts.iter().map(way).collect()
}
