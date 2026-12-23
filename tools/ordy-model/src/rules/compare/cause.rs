// SPDX-License-Identifier: MIT OR Apache-2.0
//! The cause of a new breach: the hops of its proof whose edges the base does not hold as the rule follows them, and whether a breach is new because its member or what it reaches joined the rule's sets (7.8 and 7.9 of `docs/spec/rules.md`), each file of the head read as the base's file paired with it (7.11).

use crate::graph::{File, Files, Graph, Means};
use crate::selector::{Node, Reading, Selector, Unbound, names, set};

use super::super::breach::{Breach, Identity, Member, Proof};
use super::super::read::{avoided, in_hand, members};
use super::super::rule::{Forbids, Form, Rule, Subject};
use super::super::verdict::{lenient, strict};
use super::moved::Moved;
use super::paired::Paired;

/// One hop of a proof: from a file to a file, or into an external package.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Step {
    /// The file that the hop leaves.
    pub from: File,
    /// The file or the external package that it reaches.
    pub to: Node,
}

/// Returns the hops of `route`, a chain by its nodes, the last one to the
/// node that `last` makes of its last name: a file, or the external package
/// that the chain ends at.
fn hops(route: &[File], last: fn(File) -> Node) -> Vec<Step> {
    let end = route.len().saturating_sub(2);
    route
        .windows(2)
        .enumerate()
        .filter_map(|(at, pair)| {
            let (from, to) = (pair.first()?, pair.get(1)?);
            let to = if at == end {
                last(to.clone())
            } else {
                Node::File(to.clone())
            };
            Some(Step {
                from: from.clone(),
                to,
            })
        })
        .collect()
}

/// Returns the hops of the proof of `breach`, in its order: a forbid's
/// chain, the last hop into the package where it reaches one, and each
/// chain of an acyclic rule's route there and then of its route back; none
/// of a bound's.
#[must_use]
pub fn steps(breach: &Breach) -> Vec<Step> {
    match (&breach.proof, &breach.identity) {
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
        (Proof::Chain(_) | Proof::Over { .. } | Proof::Under { .. }, _) => Vec::new(),
    }
}

/// Returns whether a step of `route` after its first and before the place
/// `last`, paired with the base's file, is one that `avoided` holds.
fn stepped(route: &[File], last: usize, avoided: &Files, files: &Moved) -> bool {
    route.get(1..last).is_some_and(|steps| {
        steps
            .iter()
            .any(|step| files.base(step).is_some_and(|step| avoided.contains(step)))
    })
}

/// Returns whether `base` holds `step`, a hop of the head, as `rule`
/// follows it, between the base's files that `files` pairs with the hop's,
/// on the graph of the rule's universe there and on the reading of a breach
/// of `certainty`, an edge into an external package by the packages that
/// `packages` pairs with the one that it reaches (7.8, 7.10, 7.11), and a
/// hop into a missing name by a missing import that that reading holds: a
/// possible one, at an ignored path, only on the strict reading (2.68 of
/// `docs/spec/graph.md`). A forbid with `direct = true` follows what files
/// name (1.13).
pub(super) fn holding<'a>(
    rule: &'a Rule,
    base: &Graph,
    certainty: crate::graph::Certainty,
    (packages, files): (&'a Paired, &'a Moved),
) -> impl Fn(&Step) -> bool + 'a {
    let graph = rule.universe.of(base);
    let reading = match certainty {
        crate::graph::Certainty::Certain => lenient(),
        crate::graph::Certainty::Possible => strict(),
    }
    .following(&rule.followed);
    let naming = matches!(
        rule.form,
        Form::Forbid {
            forbids: Forbids::Naming,
            ..
        }
    );
    let edges = if naming {
        names(&graph, reading, None)
    } else {
        graph.followed(reading.positive, &rule.followed)
    };
    let positive = reading.positive;
    move |step: &Step| {
        let Some(from) = files.base(&step.from) else {
            return false;
        };
        match &step.to {
            Node::File(to) => files
                .base(to)
                .is_some_and(|to| edges.contains(&(from.to_owned(), to.to_owned()))),
            Node::External(package) => graph.externals().iter().any(|edge| {
                let followed = if naming {
                    edge.means == Means::Statement && rule.followed.up_to.includes(edge.loads)
                } else {
                    rule.followed.follows_out(edge, positive)
                };
                edge.file == from && packages.pairs(&edge.package, package) && followed
            }),
            Node::Missing(name) => graph.writing_names().any(|import| {
                import.file == from
                    && import.name == *name
                    && rule.followed.up_to.includes(import.loads)
                    && import.certainty <= positive
            }),
        }
    }
}

/// Returns the cause of `breach`, a new breach of `rule` on the head: each
/// hop of its proof whose edge `base` does not hold as the rule follows it,
/// as `holding` reads the base (7.8, 7.10, 7.11).
#[must_use]
pub fn cause(
    rule: &Rule,
    base: &Graph,
    breach: &Breach,
    (packages, files): (&Paired, &Moved),
) -> Vec<Step> {
    let held = holding(rule, base, breach.certainty, (packages, files));
    let every = steps(breach);
    #[cfg(test)]
    if super::super::fault::carries(super::super::fault::Fault::CausesWithEveryHop) {
        return every;
    }
    every.into_iter().filter(|step| !held(step)).collect()
}

/// Returns whether `breach`, a breach of `rule` on `head`, is one whose
/// member, or what it reaches, is new to the rule's sets against `base`
/// (7.9), each file of the head read as the base's file that `files`
/// pairs with it (7.11): on the reading that found it, the base has no
/// such member, or one whose files are not those paired with the head's;
/// or, for a forbid, the base's second set for that member holds neither
/// the file paired with the one that it reaches nor a package that
/// `packages` pairs with the one that it reaches, or the base's set to
/// avoid holds a step of its proof (1.32); for an acyclic rule, either
/// member or a member that a route of its proof passes is so new, or the
/// base's set to avoid holds a step of its route there or back, a file at
/// which a route comes to a member that it passes or goes on from it among
/// them.
/// Never of a bound. Where no package of either graph is paired with two of
/// the other's, a new breach whose cause is empty is one of which this
/// holds (7.9); where one is, a hop into it may be held by the base's edge
/// into one of the two while the base's second set holds the other alone.
///
/// # Errors
///
/// Returns [`Unbound`] where the rule holds `self` or `siblings(self)` where
/// no member is in hand.
pub fn joined(
    rule: &Rule,
    (base, head): (&Graph, &Graph),
    breach: &Breach,
    (packages, files): (&Paired, &Moved),
) -> Result<bool, Unbound> {
    let as_base = |member: &Member| member_of_base(member, files);
    let paired = |head_files: &Files| files_of_base(head_files, files);
    let reading = match breach.certainty {
        crate::graph::Certainty::Certain => lenient(),
        crate::graph::Certainty::Possible => strict(),
    }
    .following(&rule.followed);
    let (old, new) = (rule.universe.of(base), rule.universe.of(head));
    match (&rule.form, &breach.identity) {
        (
            Form::Forbid {
                subject,
                to,
                avoiding,
                ..
            },
            Identity::Forbid {
                member, reached, ..
            },
        ) => {
            let was = in_hand(subject, &old, reading)?;
            let is = in_hand(subject, &new, reading)?;
            let Some(member_was) = as_base(member) else {
                return Ok(true);
            };
            let (Some(was), Some(is)) = (
                was.iter().find(|hand| hand.member == member_was),
                is.iter().find(|hand| hand.member == *member),
            ) else {
                return Ok(true);
            };
            if Some(&was.files) != paired(&is.files).as_ref() {
                return Ok(true);
            }
            let nodes = set(to, &old, reading, Some(was.binding()))?.nodes(&old);
            let in_set = match reached {
                Node::File(file) => files
                    .base(file)
                    .is_some_and(|file| nodes.contains(&Node::File(file.to_owned()))),
                Node::Missing(_) => nodes.contains(reached),
                Node::External(name) => nodes.iter().any(
                    |node| matches!(node, Node::External(package) if packages.pairs(package, name)),
                ),
            };
            let avoided = avoided(avoiding.as_ref(), &old, reading)?;
            let stepped = match &breach.proof {
                Proof::Chain(route) => {
                    let last = match reached {
                        Node::File(_) => route.len().saturating_sub(1),
                        Node::External(_) | Node::Missing(_) => route.len(),
                    };
                    stepped(route, last, &avoided, files)
                }
                Proof::Cycle { .. } | Proof::Over { .. } | Proof::Under { .. } => false,
            };
            Ok(!in_set || stepped)
        }
        (Form::Acyclic { subject, avoiding }, Identity::Acyclic { first, second, .. }) => {
            let given = (subject, avoiding.as_ref());
            acyclic_joined(
                given,
                (&old, &new),
                reading,
                breach,
                (files, (first, second)),
            )
        }
        _ => Ok(false),
    }
}

/// Returns `member`, of the head, as the member of the base that `files`
/// pairs with it: a file by the base's file paired with it, none where
/// there is none, and a unit by its name.
fn member_of_base(member: &Member, files: &Moved) -> Option<Member> {
    match member {
        Member::File(file) => files.base(file).map(|file| Member::File(file.to_owned())),
        Member::Unit(name) => Some(Member::Unit(name.clone())),
    }
}

/// Returns `head_files`, files of the head, as the base's files that
/// `files` pairs with them; none where one has none paired with it.
fn files_of_base(head_files: &Files, files: &Moved) -> Option<Files> {
    head_files
        .iter()
        .map(|file| files.base(file).map(str::to_owned))
        .collect()
}

/// Returns what [`joined`] returns of a breach of an acyclic rule, whose
/// members are `subject` and whose set to avoid is `avoiding`, between the
/// members `first` and `second`: whether either is new, or a member that a
/// route of its proof passes, or the base's set to avoid holds a step of
/// its route there or back.
fn acyclic_joined(
    (subject, avoiding): (&Subject, Option<&Selector>),
    (old, new): (&Graph, &Graph),
    reading: Reading<'_>,
    breach: &Breach,
    (files, (first, second)): (&Moved, (&Member, &Member)),
) -> Result<bool, Unbound> {
    let as_base = |member: &Member| member_of_base(member, files);
    let paired = |head_files: &Files| files_of_base(head_files, files);
    let (was, is) = (
        members(subject, old, reading)?,
        members(subject, new, reading)?,
    );
    let files_of = |members: &[(Member, Files)], member: &Member| {
        members
            .iter()
            .find(|(other, _)| other == member)
            .map(|(_, files)| files.clone())
    };
    let same = |member: &Member| {
        let was = as_base(member).and_then(|member| files_of(&was, &member));
        was.is_some() && was == files_of(&is, member).as_ref().and_then(paired)
    };
    let avoided = avoided(avoiding, old, reading)?;
    let stepped = match &breach.proof {
        Proof::Cycle { there, back } => [there, back].into_iter().any(|route| {
            let passed = route.passed.iter().any(|(member, _)| !same(member));
            let route: Vec<File> = route.files().cloned().collect();
            passed || stepped(&route, route.len().saturating_sub(1), &avoided, files)
        }),
        Proof::Chain(_) | Proof::Over { .. } | Proof::Under { .. } => false,
    };
    Ok(!(same(first) && same(second)) || stepped)
}
