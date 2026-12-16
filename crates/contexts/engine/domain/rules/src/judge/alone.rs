// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbid with a set to avoid, and a rule judged with a cut, each judged on its own view: a forbid that avoids by one walk back from its second set and a search from each member that it hits, a forbid on reaching with a cut by a search from each member on the view without its cut, and any other rule as a group of one on that view (1.32 to 1.36 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use graph::{Cut, Followed, Node, Role, Set, Unbound, View};

use super::Reading;
use super::asked::{Asked, Held};
use super::chained::own;
use super::plan::{Ask, Target};
use super::{chained, naming, reaching};
use crate::breach::{Forbidden, Identity, Proof};
use crate::rule::{Forbids, Form, Rule};
use crate::verdict::Found;

/// Returns what `reading` finds of `rule`, at its place in `rules`, as
/// `ask` says that it asks, on its view without `cut`.
///
/// # Errors
///
/// Returns [`Unbound`] where the rule's set to avoid names the member in
/// hand (1.33).
pub(super) fn found<R: Role>(
    asked: &mut Asked<'_, R>,
    rules: &[Rule],
    reading: Reading,
    ask: Ask<R>,
    (cut, pays): (&Cut<R>, usize),
) -> Result<Found<R>, Unbound> {
    let Some(rule) = rules.get(ask.rule) else {
        return Ok(Found::new());
    };
    let labels: Vec<&str> = rule.followed.labels().collect();
    let followed = Followed::naming(rule.followed.point(), &labels);
    let view = asked
        .view(ask.universe, reading.positive(), &followed)
        .without(cut);
    match &rule.form {
        Form::Forbid {
            forbids: Forbids::Naming,
            ..
        } => Ok(naming::found(asked, rule, reading, &ask, cut)),
        Form::Forbid {
            avoiding: Some(avoiding),
            ..
        } => {
            let at = asked.set(avoiding, ask.universe, reading.flipped(), &rule.followed)?;
            let avoided = asked
                .get(at)
                .cloned()
                .unwrap_or_else(|| Set::of_files([], []));
            Ok(avoiding_found(asked, rule, &view, &ask, &avoided))
        }
        Form::Acyclic {
            avoiding: Some(avoiding),
            ..
        } => {
            let at = asked.set(avoiding, ask.universe, reading.flipped(), &rule.followed)?;
            let avoided = asked
                .get(at)
                .cloned()
                .unwrap_or_else(|| Set::of_files([], []));
            Ok(cycles_avoiding(rule, &view, &ask, &avoided))
        }
        Form::Forbid { .. } => Ok(searched(asked, rule, &view, &ask)),
        Form::Acyclic { .. } => {
            let one = reaching::found(asked, rules, &view, vec![ask], pays);
            Ok(one
                .into_iter()
                .next()
                .map_or_else(Found::new, |(_, found)| found))
        }
    }
}

/// Returns the breaches of `rule`, a forbid on reaching with a set to
/// avoid, on `view`: each member of `ask` that reaches a node of its second
/// set by a route that takes no step in `avoided`, proved by the chain
/// there avoiding it (1.32). Of a second set that serves every member, one
/// walk back from it, avoiding the set, gives the files that lead there:
/// only the members that hold one are searched, each among those files
/// alone, since every file of a chain there is one.
fn avoiding_found<R: Role>(
    asked: &Asked<'_, R>,
    rule: &Rule,
    view: &View<'_, R>,
    ask: &Ask<R>,
    avoided: &Set<R>,
) -> Found<R> {
    let graph = view.graph();
    let (statics, each) = match &ask.target {
        Target::Static(set) => (asked.get(*set), None),
        Target::PerMember(sets) => (None, Some(sets.as_slice())),
        Target::Members => (None, None),
    };
    let hit = statics.map(|to| view.dependents(to, avoided));
    let leading = hit.as_ref().map(|hit| view.clone().within(hit));
    let searched = leading.as_ref().unwrap_or(view);
    let mut found = Found::new();
    for (at, held) in ask.members.iter().enumerate() {
        let to = statics.or_else(|| each.and_then(|sets| sets.get(at)));
        let Some(to) = to else {
            continue;
        };
        if hit
            .as_ref()
            .is_some_and(|hit| !held.files.iter().any(|file| hit.holds_file(&graph, *file)))
        {
            continue;
        }
        let from = Set::of_files(held.files.iter().copied(), []);
        for chain in searched.chains(&from, to, avoided) {
            if let Some(reached) = reached(view, to, chain.end()) {
                found.insert(identity(rule, held, reached), Proof::Chain(chain));
            }
        }
    }
    found
}

/// Returns the breaches of `rule`, a forbid on reaching with no set to
/// avoid, on `view`, its view without its cut: each member of `ask` that
/// reaches a node of its second set, proved by the chain there, from one
/// search from the member's files that ends once it reaches every node of
/// the set. A rule with a cut shares no closure of its view, so a search
/// from each member, which costs what the member reaches before the set,
/// stands in for a closure of the whole view (16.8 of `docs/spec/rules.md`).
fn searched<R: Role>(
    asked: &Asked<'_, R>,
    rule: &Rule,
    view: &View<'_, R>,
    ask: &Ask<R>,
) -> Found<R> {
    let none = Set::of_files([], []);
    let mut found = Found::new();
    for (at, held) in ask.members.iter().enumerate() {
        let to = match &ask.target {
            Target::Static(set) => asked.get(*set),
            Target::PerMember(sets) => sets.get(at),
            Target::Members => None,
        };
        let Some(to) = to else {
            continue;
        };
        let from = Set::of_files(held.files.iter().copied(), []);
        for chain in view.chains(&from, to, &none) {
            if let Some(reached) = reached(view, to, chain.end()) {
                found.insert(identity(rule, held, reached), Proof::Chain(chain));
            }
        }
    }
    found
}

/// Returns the breaches of `rule`, an acyclic rule with a set to avoid, on
/// `view`: each pair of members of `ask` that reach each other by routes
/// there and back that take no step in `avoided`, the one first in the
/// order of the members first, proved by the chain there and the chain
/// back, each the shortest and of the shortest the first (1.6, 1.32). One
/// search from each member finds the members that it reaches; a pair that
/// reach each other is then searched for its two chains.
fn cycles_avoiding<R: Role>(
    rule: &Rule,
    view: &View<'_, R>,
    ask: &Ask<R>,
    avoided: &Set<R>,
) -> Found<R> {
    let every = Set::of_files(
        ask.members
            .iter()
            .flat_map(|held| held.files.iter().copied()),
        [],
    );
    let reached: Vec<BTreeSet<usize>> = ask
        .members
        .iter()
        .map(|held| {
            let ends = view.chains(&own(held), &every, avoided);
            ends.iter()
                .filter_map(|chain| match chain.end() {
                    Node::File(file) => Some(file),
                    Node::External(_) => None,
                })
                .flat_map(|file| {
                    let holders = ask.members.iter().enumerate();
                    holders
                        .filter(move |(_, other)| other.files.contains(&file))
                        .map(|(at, _)| at)
                })
                .collect()
        })
        .collect();
    let chain = |from: &Held<R>, to: &Held<R>| {
        chained::chains_to(view, from, [(0, to)], avoided).remove(&0)
    };
    let mut found = Found::new();
    for (at, held) in ask.members.iter().enumerate() {
        for (other, back_held) in ask.members.iter().enumerate().skip(at + 1) {
            let both = reached.get(at).is_some_and(|set| set.contains(&other))
                && reached.get(other).is_some_and(|set| set.contains(&at));
            if !both {
                continue;
            }
            if let (Some(there), Some(back)) = (chain(held, back_held), chain(back_held, held)) {
                let identity = Identity::Acyclic {
                    rule: rule.id.clone(),
                    first: held.member.clone(),
                    second: back_held.member.clone(),
                };
                found.insert(identity, Proof::Cycle { there, back });
            }
        }
    }
    found
}

/// Returns the breach's identity of `held`, a member of `rule`, at
/// `reached`.
fn identity<R: Role>(rule: &Rule, held: &Held<R>, reached: Forbidden) -> Identity {
    Identity::Forbid {
        rule: rule.id.clone(),
        member: held.member.clone(),
        reached,
    }
}

/// Returns what of the second set `to` the node `end` is, where it is one
/// of its files or its external packages.
fn reached<R: Role>(view: &View<'_, R>, to: &Set<R>, end: Node<R>) -> Option<Forbidden> {
    let graph = view.graph();
    match end {
        Node::File(file) if to.holds_file(&graph, file) => {
            Some(Forbidden::File(graph.path(file)?.to_owned()))
        }
        Node::External(package) if to.externals().any(|held| held == package) => {
            Some(Forbidden::Package(graph.external_name(package)?.to_owned()))
        }
        Node::File(_) | Node::External(_) => None,
    }
}
