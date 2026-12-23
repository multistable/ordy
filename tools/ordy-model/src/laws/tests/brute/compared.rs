// SPDX-License-Identifier: MIT OR Apache-2.0
//! Section 7 of the rules page read a second time by brute force, from its definitions alone: each breach of the head with its state and cause, a forbid's straight hops and its rule by imports among them, what of the base is paid, and the external packages of the two paired.

use std::collections::BTreeSet;

use crate::graph::{Certainty, Followed, Graph};
use crate::laws::Implementation;
use crate::rules::{
    Breach, Compared, Forbids, Form, Identity, Moves, Proof, Rule, Side, State, Stated, Step,
};
use crate::selector::Node;

use super::super::hops::{edges, leaving, named, named_outside, written};
use super::super::sets::{flipped, nodes};
use super::{Found, judged, members, readings, universe};

/// The names of the external packages that the base names, then those that
/// the head names.
type Names = (BTreeSet<String>, BTreeSet<String>);

/// Returns the names of the external packages that `graph` names.
fn packages(graph: &Graph) -> BTreeSet<String> {
    graph
        .externals()
        .iter()
        .map(|edge| edge.package.clone())
        .collect()
}

/// Returns whether `long` is `short` followed by more whole dotted parts.
fn extends(short: &str, long: &str) -> bool {
    long.strip_prefix(short)
        .is_some_and(|rest| rest.starts_with('.'))
}

/// Returns whether the base's package `old` and the head's `new` are paired
/// as 7.10 defines: the same name, or a name that extends the other's where
/// the graph of each names no package of the other's name.
fn paired(names: &Names, old: &str, new: &str) -> bool {
    old == new
        || ((extends(old, new) || extends(new, old))
            && !names.1.contains(old)
            && !names.0.contains(new))
}

/// Returns whether `base`, a breach's identity on the base, and `head`, one
/// on the head, name one breach (7.4): the same identity, or a forbid's of
/// one rule and member whose external packages are paired.
fn same(names: &Names, base: &Identity, head: &Identity) -> bool {
    match (base, head) {
        (
            Identity::Forbid {
                rule: one,
                member: of_one,
                reached: Node::External(old),
            },
            Identity::Forbid {
                rule: other,
                member: of_other,
                reached: Node::External(new),
            },
        ) => one == other && of_one == of_other && paired(names, old, new),
        _ => base == head,
    }
}

/// Returns the hops of `route`, the last one to the node that `last` makes
/// of its last name.
fn hops(route: &[String], last: fn(String) -> Node) -> Vec<Step> {
    let mut steps = Vec::new();
    for at in 1..route.len() {
        let (Some(from), Some(to)) = (route.get(at - 1), route.get(at)) else {
            continue;
        };
        let to = if at + 1 == route.len() {
            last(to.clone())
        } else {
            Node::File(to.clone())
        };
        steps.push(Step {
            from: from.clone(),
            to,
        });
    }
    steps
}

/// Returns whether `base` does not hold `step`, a hop of a breach of `rule`
/// of `certainty`, as 7.8 defines it: an edge that the base does not have as
/// the rule follows edges or as its files name them, on the graph of the
/// rule's universe there and at that certainty, a hop into a package by no
/// package paired with it, a hop into a missing name by no missing import
/// that writes it.
fn unheld<'a>(
    rule: &Rule,
    base: &'a Graph,
    names: &'a Names,
    certainty: Certainty,
) -> impl Fn(&Step) -> bool + 'a {
    let universe = universe(rule, base);
    let naming = matches!(
        rule.form,
        Form::Forbid {
            forbids: Forbids::Naming,
            ..
        }
    );
    let point = rule.followed.up_to;
    let held = if naming {
        named(base, certainty, &universe, point)
    } else {
        edges(base, certainty, &rule.followed, &universe)
    };
    let out = if naming {
        named_outside(base, &universe, point)
    } else {
        leaving(base, certainty, &rule.followed, &universe)
    };
    let written = written(base, &universe, (point, certainty));
    move |step: &Step| match &step.to {
        Node::File(to) => !held.contains(&(step.from.clone(), to.clone())),
        Node::External(new) => !out
            .iter()
            .any(|(file, old)| *file == step.from && paired(names, old, new)),
        Node::Missing(name) => !written.contains(&(step.from.clone(), name.clone())),
    }
}

/// Returns the cause of `breach`, a new breach of `rule` on the head, as
/// 7.8 defines it: each hop of its proof that the base does not hold.
fn cause(rule: &Rule, base: &Graph, names: &Names, breach: &Breach) -> Vec<Step> {
    let unheld = unheld(rule, base, names, breach.certainty);
    let steps = match (&breach.proof, &breach.identity) {
        (Proof::Chain(route), Identity::Forbid { reached, .. }) => match reached {
            Node::External(_) => hops(route, Node::External),
            Node::Missing(_) => hops(route, Node::Missing),
            Node::File(_) => hops(route, Node::File),
        },
        (Proof::Cycle { there, back }, _) => there
            .chains()
            .chain(back.chains())
            .flat_map(|chain| hops(chain, Node::File))
            .collect(),
        _ => Vec::new(),
    };
    steps.into_iter().filter(|step| unheld(step)).collect()
}

/// Returns the straight hops of `breach`, a breach of `rule` on `head`, as
/// 7.17 defines them, by their files' paths: of a forbid's breach whose
/// member does not hold the file that it reaches, each file of the member
/// on the breach's reading with an edge that the rule follows into that
/// file or into that package, or, with `direct = true`, that names it by
/// one edge and that no grant lets name it, or that writes that missing
/// name. A set to avoid takes no step of a route of one hop.
fn straight(rule: &Rule, head: &Graph, breach: &Breach) -> Vec<Step> {
    let (
        Form::Forbid {
            subject,
            forbids,
            granted,
            ..
        },
        Identity::Forbid {
            member, reached, ..
        },
    ) = (&rule.form, &breach.identity)
    else {
        return Vec::new();
    };
    let universe = universe(rule, head);
    let (positive, negative) = match breach.certainty {
        Certainty::Certain => (Certainty::Certain, Certainty::Possible),
        Certainty::Possible => (Certainty::Possible, Certainty::Certain),
    };
    let reading = (positive, negative, &rule.followed, &universe);
    let Some(own) =
        members(subject, head, reading).and_then(|members| members.get(member).cloned())
    else {
        return Vec::new();
    };
    let point = rule.followed.up_to;
    let alone = |file: &String| -> bool {
        match (reached, forbids) {
            (Node::File(to), Forbids::Reaching) => edges(head, positive, &rule.followed, &universe)
                .contains(&(file.clone(), to.clone())),
            (Node::File(to), Forbids::Naming) => {
                let granted = granted.iter().any(|grant| {
                    let read = |set| nodes(set, head, flipped(reading), None).map(|nodes| nodes.0);
                    read(&grant.path).is_some_and(|path| path.contains(to))
                        && read(&grant.to).is_some_and(|by| by.contains(file))
                });
                !granted
                    && named(head, positive, &universe, point).contains(&(file.clone(), to.clone()))
            }
            (Node::External(package), Forbids::Reaching) => {
                leaving(head, positive, &rule.followed, &universe)
                    .contains(&(file.clone(), package.clone()))
            }
            (Node::External(package), Forbids::Naming) => {
                named_outside(head, &universe, point).contains(&(file.clone(), package.clone()))
            }
            (Node::Missing(name), Forbids::Naming) => {
                written(head, &universe, (point, positive)).contains(&(file.clone(), name.clone()))
            }
            (Node::Missing(_), Forbids::Reaching) => false,
        }
    };
    if matches!(reached, Node::File(file) if own.contains(file)) {
        return Vec::new();
    }
    own.iter()
        .filter(|file| alone(file))
        .map(|file| Step {
            from: file.clone(),
            to: reached.clone(),
        })
        .collect()
}

/// Returns `rule` by imports, as 7.17 defines it: the same rule following
/// each mechanism that it follows but `parent package`, or, where it names
/// none, each label of an edge of either graph but that one; none of a
/// forbid with `direct = true` or a rule of another form, nor of one that
/// follows no edge by a parent package or none but those.
fn by_imports(rule: &Rule, (base, head): (&Graph, &Graph)) -> Option<Rule> {
    let Form::Forbid {
        forbids: Forbids::Reaching,
        ..
    } = rule.form
    else {
        return None;
    };
    let mut named = rule.followed.mechanisms.clone().unwrap_or_default();
    if named.is_empty() {
        for graph in [base, head] {
            named.extend(graph.edges().iter().map(|edge| edge.mechanism.clone()));
            let out = graph.externals().iter();
            named.extend(out.map(|edge| edge.means.mechanism().to_owned()));
        }
    }
    if !named.remove("parent package") || named.is_empty() {
        return None;
    }
    Some(Rule {
        followed: Followed {
            up_to: rule.followed.up_to,
            mechanisms: Some(named),
        },
        ..rule.clone()
    })
}

/// Returns `head` compared with `base` under `rule` as section 7 defines
/// it, from the two graphs' readings, each the strict reading's breaches
/// and then the lenient one's: each breach of the head's judgment, new
/// where the base's breaches on its reading have none of its identity or an
/// upper side's count has risen (7.2, 7.3), its cause where it is new; of a
/// forbid's breach that the base owes, new where the head has a straight
/// hop of it that the base does not hold, the first such hop its cause, or
/// else where the same comparison of the rule by imports calls its breach
/// of that identity and certainty new, with that breach's cause (7.17);
/// and each breach of the base's judgment that the head's breaches on its
/// reading have none of (7.6).
fn defined(
    rule: &Rule,
    (base, head): (&Graph, &Graph),
    (on_base, on_head): (&(Found, Found), &(Found, Found)),
    names: &Names,
) -> Result<Compared, String> {
    let reading = |(strict, lenient): &(Found, Found), certainty| match certainty {
        Certainty::Certain => lenient.clone(),
        Certainty::Possible => strict.clone(),
    };
    let mut stated = Vec::new();
    let mut imported: Option<Vec<Stated>> = None;
    for breach in judged(on_head).breaches {
        let before = reading(on_base, breach.certainty)
            .into_iter()
            .find(|(identity, _)| same(names, identity, &breach.identity));
        let state = match (before, &breach.proof, &breach.identity) {
            (None, _, _) => State::New,
            (
                Some((_, Proof::Over { count: then, .. })),
                Proof::Over { count: now, .. },
                Identity::Bound {
                    side: Side::Upper, ..
                },
            ) if *now > then => State::New,
            (Some(_), _, _) => State::Owed,
        };
        let first = match state {
            State::New => None,
            State::Owed => straight(rule, head, &breach)
                .into_iter()
                .find(|step| unheld(rule, base, names, breach.certainty)(step)),
        };
        let (state, cause) = match (state, first) {
            (State::New, _) => (State::New, cause(rule, base, names, &breach)),
            (State::Owed, Some(first)) => (State::New, vec![first]),
            (State::Owed, None) => {
                if imported.is_none() {
                    let refused = || "the definitions refused a well-made rule".to_owned();
                    imported = Some(match by_imports(rule, (base, head)) {
                        Some(by_imports) => {
                            let on_base = readings(&by_imports, base).ok_or_else(refused)?;
                            let on_head = readings(&by_imports, head).ok_or_else(refused)?;
                            let graphs = (base, head);
                            defined(&by_imports, graphs, (&on_base, &on_head), names)?.head
                        }
                        None => Vec::new(),
                    });
                }
                let made = imported.iter().flatten().find(|stated| {
                    stated.state == State::New
                        && stated.breach.identity == breach.identity
                        && stated.breach.certainty == breach.certainty
                });
                made.map_or((State::Owed, Vec::new()), |made| {
                    (State::New, made.cause.clone())
                })
            }
        };
        stated.push(Stated {
            breach,
            state,
            cause,
        });
    }
    let paid = judged(on_base)
        .breaches
        .into_iter()
        .filter(|breach| {
            !reading(on_head, breach.certainty)
                .keys()
                .any(|identity| same(names, &breach.identity, identity))
        })
        .collect();
    Ok(Compared { head: stated, paid })
}

/// Holds an implementation's comparison of `head` with `base` under `rule`
/// to section 7's definitions, as [`defined`] reads them from the two
/// graphs' readings.
pub(super) fn holds(
    rule: &Rule,
    (base, head): (&Graph, &Graph),
    (on_base, on_head): (&(Found, Found), &(Found, Found)),
    implementation: &dyn Implementation,
) -> Result<(), String> {
    let names = (packages(base), packages(head));
    let defined = defined(rule, (base, head), (on_base, on_head), &names)?;
    let listed: Vec<(Breach, State)> = defined
        .head
        .iter()
        .map(|stated| (stated.breach.clone(), stated.state))
        .collect();
    let refused = |_| "the implementation refused a well-made rule".to_owned();
    let answered = implementation.compare(rule, base, head).map_err(refused)?;
    if answered != listed {
        return Err(format!(
            "rules section 7: {rule:?}, {base:?} to {head:?}: {answered:?} where the pages define {listed:?}"
        ));
    }
    let answered = implementation
        .compared(rule, base, head, &Moves::default())
        .map_err(refused)?;
    if answered != defined {
        return Err(format!(
            "rules 7.6 to 7.10: {rule:?}, {base:?} to {head:?}: {answered:?} where the pages define {defined:?}"
        ));
    }
    Ok(())
}
