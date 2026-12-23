// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules page read a second time, by brute force over small graphs and from its definitions alone, so that the model's own lists are held to something other than themselves.
//!
//! Nothing here calls `rules`, `selector` or the routes of `graph`: a set
//! is that of `sets.rs`, a test of each file of the rule's universe; the
//! edges followed, the edges that files name, a route and a chain are those
//! of `hops.rs`, read by brute force from the graph page.

mod compared;
mod declared;
mod joined;
mod ring;
pub(super) mod spelled;

use std::collections::BTreeMap;

use crate::graph::{Certainty, File, Files, Graph, Kind, Point};
use crate::laws::{Case, Implementation, Mix, Random, graph, rule};
use crate::rules::{
    Breach, Forbids, Form, Grain, Grant, Identity, Judgment, Member, Proof, Rule, Side, Subject,
    Universe, Verdict,
};
use crate::selector::{Node, Selector};

use self::declared::unmatched;
use super::hops::{chain, edges, hop, into, leaving, named, named_outside, written};
use super::sets::{Hand, Reading, flip, flipped, kind_of, missing_names, names, nodes, set};

/// What a reading finds of a rule: each breach by its identity, with its proof.
type Found = BTreeMap<Identity, Proof>;

/// Returns the members of `subject` on `reading`, each with its files; `None`
/// where its set names a member, since none is in hand.
fn members(
    subject: &Subject,
    graph: &Graph,
    reading: Reading<'_>,
) -> Option<BTreeMap<Member, Files>> {
    let set = set(&subject.set, graph, reading, None)?;
    Some(match subject.grain {
        Grain::Files => set
            .iter()
            .map(|file| (Member::File(file.clone()), Files::from([file.clone()])))
            .collect(),
        Grain::Units => graph
            .units()
            .iter()
            .map(|unit| {
                (
                    Member::Unit(unit.name.clone()),
                    unit.files
                        .iter()
                        .filter(|file| set.contains(*file))
                        .cloned()
                        .collect::<Files>(),
                )
            })
            .filter(|(_, files)| !files.is_empty())
            .collect(),
    })
}

/// Returns the files of every member of `members` but `member`.
fn others(members: &BTreeMap<Member, Files>, member: &Member) -> Files {
    members
        .iter()
        .filter(|(other, _)| *other != member)
        .flat_map(|(_, files)| files.iter().cloned())
        .collect()
}

/// The member in hand: its own files and its siblings', on a reading and on
/// the reading flipped.
struct InHand {
    /// The member.
    member: Member,
    /// Its files and its siblings', on the reading.
    on_reading: (Files, Files),
    /// Its files and its siblings', on the flipped reading.
    on_flipped: (Files, Files),
}

impl InHand {
    /// Returns the member in hand as [`set`] takes it.
    const fn hand(&self) -> Hand<'_> {
        Hand {
            member: &self.on_reading.0,
            siblings: &self.on_reading.1,
            member_flipped: &self.on_flipped.0,
            siblings_flipped: &self.on_flipped.1,
        }
    }
}

/// Returns each member of `subject` on `reading`, with its files and its
/// siblings' on the reading and on the flipped reading.
fn in_hand(subject: &Subject, graph: &Graph, reading: Reading<'_>) -> Option<Vec<InHand>> {
    let given = members(subject, graph, reading)?;
    let flipped = members(subject, graph, flipped(reading))?;
    let of = |members: &BTreeMap<Member, Files>, member: &Member| {
        (
            members.get(member).cloned().unwrap_or_default(),
            others(members, member),
        )
    };
    Some(
        given
            .keys()
            .map(|member| InHand {
                member: member.clone(),
                on_reading: of(&given, member),
                on_flipped: of(&flipped, member),
            })
            .collect(),
    )
}

/// Adds to `found` each breach of a forbid of `subject` to `to`: a member,
/// and a file of the second set that a route reaches from one of its files,
/// or, with `direct = true`, that one of its files names by one edge, the
/// first such file by its path; and a member and an external package of
/// the second set that a route from one of its files enters by its last
/// hop, or that one of its files names, the chain to it ending at the
/// package; and, with `direct = true`, a member and a missing name of the
/// second set that one of its files writes, the first such file by its
/// path (1.37).
fn forbidden(
    id: &str,
    (subject, to, forbids, avoiding, granted): (
        &Subject,
        &Selector,
        Forbids,
        Option<&Selector>,
        &[Grant],
    ),
    graph: &Graph,
    reading: Reading<'_>,
    found: &mut Found,
) -> Option<()> {
    let avoided = match avoiding {
        Some(set) => nodes(set, graph, flipped(reading), None)?.0,
        None => Files::new(),
    };
    let mut grants = Vec::new();
    for grant in granted {
        let path = nodes(&grant.path, graph, flipped(reading), None)?.0;
        let to = nodes(&grant.to, graph, flipped(reading), None)?.0;
        grants.push((path, to));
    }
    let every = edges(graph, reading.0, reading.2, reading.3);
    let routes = (&every, &avoided);
    let names = named(graph, reading.0, reading.3, reading.2.up_to);
    let leaves = leaving(graph, reading.0, reading.2, reading.3);
    let outside = named_outside(graph, reading.3, reading.2.up_to);
    for hand in in_hand(subject, graph, reading)? {
        let own = &hand.on_reading.0;
        let (files, packages) = nodes(to, graph, reading, Some(hand.hand()))?;
        for reached in files {
            let proof = match forbids {
                Forbids::Reaching => chain(routes, own, &Files::from([reached.clone()])),
                Forbids::Naming => {
                    let own: Files = own
                        .iter()
                        .filter(|file| {
                            !grants
                                .iter()
                                .any(|(path, to)| path.contains(&reached) && to.contains(*file))
                        })
                        .cloned()
                        .collect();
                    hop(&names, &own, &reached)
                }
            };
            add(found, (id, &hand.member, Node::File(reached)), proof);
        }
        for package in packages {
            let proof = match forbids {
                Forbids::Reaching => into(routes, own, &leaves, &package),
                Forbids::Naming => hop(&outside, own, &package),
            };
            add(found, (id, &hand.member, Node::External(package)), proof);
        }
        if forbids == Forbids::Naming {
            let anywhere = written(graph, reading.3, (Point::Mentioned, Certainty::Possible));
            let up_to = written(graph, reading.3, (reading.2.up_to, reading.0));
            for name in missing_names(to, &anywhere) {
                let proof = hop(&up_to, own, &name);
                add(found, (id, &hand.member, Node::Missing(name)), proof);
            }
        }
    }
    Some(())
}

/// Adds to `found` the breach of the forbid `id` by `member` of `reached`,
/// proved by `route`, where there is one.
fn add(found: &mut Found, (id, member, reached): (&str, &Member, Node), route: Option<Vec<File>>) {
    if let Some(route) = route {
        found.insert(
            Identity::Forbid {
                rule: id.to_owned(),
                member: member.clone(),
                reached,
            },
            Proof::Chain(route),
        );
    }
}

/// Adds to `found` each breach of an acyclic rule of `subject`: two members,
/// each with a route to the other, each member taken whole, taking no step
/// in the set to avoid `avoiding` where it has one (1.6, 1.32).
fn cyclic(
    id: &str,
    (subject, avoiding): (&Subject, Option<&Selector>),
    graph: &Graph,
    reading: Reading<'_>,
    found: &mut Found,
) -> Option<()> {
    let avoided = match avoiding {
        Some(set) => nodes(set, graph, flipped(reading), None)?.0,
        None => Files::new(),
    };
    let given = members(subject, graph, reading)?;
    let routes = edges(graph, reading.0, reading.2, reading.3);
    for first in given.keys() {
        for second in given.keys().filter(|second| *second > first) {
            let ways = (&routes, &avoided);
            if let (Some(there), Some(back)) = (
                joined::route(&given, (first, second), ways),
                joined::route(&given, (second, first), ways),
            ) {
                found.insert(
                    Identity::Acyclic {
                        rule: id.to_owned(),
                        first: first.clone(),
                        second: second.clone(),
                    },
                    Proof::Cycle { there, back },
                );
            }
        }
    }
    Some(())
}

/// Adds to `found` each breach of a bound: a member, or the bound itself,
/// whose count holds more files than the limit, or fewer.
fn bounded(
    id: &str,
    (subject, count, side, limit): (Option<&Subject>, &Selector, Side, usize),
    graph: &Graph,
    reading: Reading<'_>,
    found: &mut Found,
) -> Option<()> {
    let counted = |hand: Option<Hand<'_>>| match side {
        Side::Upper => set(count, graph, reading, hand),
        Side::Lower => set(count, graph, flipped(reading), hand.map(flip)),
    };
    let mut each: Vec<(Option<Member>, Files)> = Vec::new();
    match subject {
        None => each.push((None, counted(None)?)),
        Some(subject) => {
            for hand in in_hand(subject, graph, reading)? {
                each.push((Some(hand.member.clone()), counted(Some(hand.hand()))?));
            }
        }
    }
    for (member, files) in each {
        let number = files.len();
        let proof = match side {
            Side::Upper => (number > limit).then(|| Proof::Over {
                count: number,
                counted: files.into_iter().collect(),
            }),
            Side::Lower => (number < limit).then(|| Proof::Under {
                count: number,
                lacks: limit - number,
            }),
        };
        if let Some(proof) = proof {
            found.insert(
                Identity::Bound {
                    rule: id.to_owned(),
                    side,
                    member,
                },
                proof,
            );
        }
    }
    Some(())
}

/// Returns the files of the universe of `rule` on `graph`: its source
/// files alone where it says nothing of tests, every file where it judges
/// the tests too, and the files that its set names where it names its
/// universe (1.11 and 1.18).
fn universe(rule: &Rule, graph: &Graph) -> Files {
    let judged = |file: &&File| match &rule.universe {
        Universe::Sources => kind_of(graph, file) == Kind::Source,
        Universe::WithTests => true,
        Universe::Named(set) => names(set, graph, file),
    };
    graph.files().iter().filter(judged).cloned().collect()
}

/// Returns what `reading` of `graph` finds of `rule`, from the page's table
/// of breaches and proofs, on the files of the rule's universe, its source
/// files alone where it says nothing of tests, every file where it judges
/// the tests too, and the files that its set names where it names its
/// universe, and the edges that the rule follows; `None` where a member is
/// named with none in hand.
fn read(rule: &Rule, graph: &Graph, (positive, negative): (Certainty, Certainty)) -> Option<Found> {
    let universe = universe(rule, graph);
    let reading = (positive, negative, &rule.followed, &universe);
    let mut found = Found::new();
    let found_all = match &rule.form {
        Form::Forbid {
            subject,
            to,
            forbids,
            avoiding,
            granted,
        } => forbidden(
            &rule.id,
            (subject, to, *forbids, avoiding.as_ref(), granted),
            graph,
            reading,
            &mut found,
        ),
        Form::Acyclic { subject, avoiding } => cyclic(
            &rule.id,
            (subject, avoiding.as_ref()),
            graph,
            reading,
            &mut found,
        ),
        Form::Bound {
            subject,
            count,
            side,
            limit,
        } => bounded(
            &rule.id,
            (subject.as_ref(), count, *side, *limit),
            graph,
            reading,
            &mut found,
        ),
    };
    found_all?;
    Some(found)
}

/// Returns the two readings of `graph`: what the strict reading finds, then
/// what the lenient reading finds.
fn readings(rule: &Rule, graph: &Graph) -> Option<(Found, Found)> {
    Some((
        read(rule, graph, (Certainty::Possible, Certainty::Certain))?,
        read(rule, graph, (Certainty::Certain, Certainty::Possible))?,
    ))
}

/// Returns the judgment that the page defines from a graph's two readings:
/// every breach of the strict reading, certain where the lenient reading
/// finds it, with that reading's proof, and the verdict of 5.2.
fn judged((strict, lenient): &(Found, Found)) -> Judgment {
    let verdict = if !lenient.is_empty() {
        Verdict::Broken
    } else if strict.is_empty() {
        Verdict::Kept
    } else {
        Verdict::PossiblyBroken
    };
    let breaches = strict
        .iter()
        .map(|(identity, proof)| match lenient.get(identity) {
            Some(certain) => Breach {
                identity: identity.clone(),
                proof: certain.clone(),
                certainty: Certainty::Certain,
            },
            None => Breach {
                identity: identity.clone(),
                proof: proof.clone(),
                certainty: Certainty::Possible,
            },
        })
        .collect();
    Judgment { verdict, breaches }
}

/// Holds an implementation's lists to the page's definitions read by brute
/// force: a rule of `strategy::rule` on a graph of two to six files, every
/// size that `strategy::graph` draws, or, once in four, on the ring of three
/// units that `ring.rs` draws, its rule once in two the acyclic rule of
/// units drawn there, with
/// certain and possible edges, a head changed from it, the judgment of each
/// and the comparison, with what is paid and each cause, equal to what the
/// definitions give, and so the head compared with itself as it reads with
/// namespace packages added, each graph read
/// once on each reading, and what of the rule's declaration matches nothing
/// on each graph, and on the head with files left out, where a unit may
/// hold no file, equal to what the definitions give. A case meets the
/// premise where the definitions list a breach, and could fail where the
/// graph holds a possible edge.
pub(super) fn lists_the_breaches_that_the_pages_define(
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    lists_what_the_pages_define_of(rule, implementation, random)
}

/// Holds what [`lists_the_breaches_that_the_pages_define`] holds, of a rule
/// that `draw` draws, or, on the ring, once in two of its acyclic rule.
pub(super) fn lists_what_the_pages_define_of(
    draw: fn(&mut Random, &Graph) -> Rule,
    implementation: &dyn Implementation,
    random: &mut Random,
) -> Result<Case, String> {
    let ring = random.one_in(4);
    let base = if ring {
        ring::ringed(random)
    } else {
        graph(random, Mix::Mixed)
    };
    let head = crate::laws::changed(random, &base);
    let rule = if ring && random.one_in(2) {
        ring::acyclic(random)
    } else {
        draw(random, &base)
    };
    let read = |graph| readings(&rule, graph).ok_or("the definitions refused a well-made rule");
    let (on_base, on_head) = (read(&base)?, read(&head)?);
    let mut listed = false;
    for (graph, found) in [(&base, &on_base), (&head, &on_head)] {
        let defined = judged(found);
        let answered = implementation
            .judge(graph, &rule)
            .map_err(|_| "the implementation refused a well-made rule")?;
        if answered != defined {
            return Err(format!(
                "rules 3.2, 5.2, 5.3 and 5.6: {rule:?} on {graph:?}: {answered:?} where the pages define {defined:?}"
            ));
        }
        listed |= !defined.breaches.is_empty();
        let (told, matched) = (
            implementation.declared(&rule, None, graph),
            unmatched(&rule, graph),
        );
        if told.as_ref() != Ok(&matched) {
            return Err(format!(
                "rules 1.23 and 1.24: {rule:?} on {graph:?}: {told:?} where the pages define {matched:?}"
            ));
        }
    }
    compared::holds(&rule, (&base, &head), (&on_base, &on_head), implementation)?;
    let lacking = crate::laws::lacking(random, &head);
    let (told, matched) = (
        implementation.declared(&rule, None, &lacking),
        unmatched(&rule, &lacking),
    );
    if told.as_ref() != Ok(&matched) {
        return Err(format!(
            "rules 1.23 and 1.24, on a graph that lacks files: {rule:?} on {lacking:?}: {told:?} where the pages define {matched:?}"
        ));
    }
    let renamed = crate::laws::renamed(random, &head);
    let on_renamed = read(&renamed)?;
    compared::holds(
        &rule,
        (&head, &renamed),
        (&on_head, &on_renamed),
        implementation,
    )?;
    let possible = base
        .edges()
        .iter()
        .any(|edge| edge.certainty == Certainty::Possible);
    Ok(if !listed {
        Case::VACUOUS
    } else if possible {
        Case::TELLING
    } else {
        Case::MET
    })
}
