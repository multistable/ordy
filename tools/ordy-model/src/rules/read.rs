// SPDX-License-Identifier: MIT OR Apache-2.0
//! The breaches that one reading of a graph finds, with their proofs, on the graph of the rule's universe (sections 1 to 3 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use crate::graph::{Certainty, Edges, File, Files, Followed, Graph, Means, Point, chain_avoiding};
use crate::selector::{Binding, Node, Reading, Selector, Unbound, evaluate, names, set};

use super::breach::{Identity, Member, Proof};
use super::cut::Cut;
use super::route::route;
use super::rule::{Forbids, Form, Grain, Grant, Rule, Side, Subject};

/// A subject's members, each with the files that it holds.
type Members = Vec<(Member, Files)>;

/// Returns the breaches that `reading` of `graph` finds of `rule`, each by
/// its identity, with its proof, on the graph of the rule's universe (1.10)
/// and the edges that the rule follows (1.9): a reach follows the rule's
/// edges for what it is not given itself, a forbid with `direct = true`
/// judges what its members name (1.13, 1.14), and a forbid judges the
/// external packages of its second set as its files (1.30, 1.31).
///
/// # Errors
///
/// Returns [`Unbound`] where the rule holds `self` or `siblings(self)` where
/// no member is in hand (4.3 of `docs/spec/selector.md`).
pub fn read(
    rule: &Rule,
    graph: &Graph,
    reading: Reading<'_>,
) -> Result<BTreeMap<Identity, Proof>, Unbound> {
    read_without(rule, graph, reading, &Cut::default())
}

/// Returns what [`read`] returns of `rule` judged with the cut `cut`: its
/// routes and what its members name follow no edge that the cut holds, and
/// its sets are read as they are without it (1.35).
///
/// # Errors
///
/// Returns [`Unbound`] as [`read`] does.
pub fn read_without(
    rule: &Rule,
    graph: &Graph,
    reading: Reading<'_>,
    cut: &Cut,
) -> Result<BTreeMap<Identity, Proof>, Unbound> {
    let graph = &rule.universe.of(graph);
    let reading = reading.following(&rule.followed);
    let routes = cut.left(graph.followed(reading.positive, &rule.followed));
    let id = rule.id.clone();
    let mut found = BTreeMap::new();
    match &rule.form {
        Form::Forbid {
            subject,
            to,
            forbids,
            avoiding,
            granted,
        } => {
            let named = cut.left(names(graph, reading, None));
            let avoided = avoided(avoiding.as_ref(), graph, reading)?;
            let granted = grants(granted, graph, reading)?;
            let ways = (&routes, &named, &rule.followed, &avoided);
            for hand in in_hand(subject, graph, reading)? {
                for reached in set(to, graph, reading, Some(hand.binding()))?.nodes(graph) {
                    let at = (graph, cut, reading.positive);
                    let files = ungranted(&hand.files, &reached, &granted);
                    let proof = proved(at, (&reached, *forbids), &files, ways);
                    if let Some(route) = proof {
                        let identity = Identity::Forbid {
                            rule: id.clone(),
                            member: hand.member.clone(),
                            reached,
                        };
                        found.insert(identity, Proof::Chain(route));
                    }
                }
            }
        }
        Form::Acyclic { subject, avoiding } => {
            let avoided = avoided(avoiding.as_ref(), graph, reading)?;
            let members = members(subject, graph, reading)?;
            for (at, (first, _)) in members.iter().enumerate() {
                for (other, (second, _)) in members.iter().enumerate().skip(at + 1) {
                    let there = route(&members, (at, other), &routes, &avoided);
                    let back = route(&members, (other, at), &routes, &avoided);
                    if let (Some(there), Some(back)) = (there, back) {
                        let identity = Identity::Acyclic {
                            rule: id.clone(),
                            first: first.clone(),
                            second: second.clone(),
                        };
                        found.insert(identity, Proof::Cycle { there, back });
                    }
                }
            }
        }
        Form::Bound {
            subject,
            count,
            side,
            limit,
        } => {
            for (member, counted) in counts(subject.as_ref(), count, graph, reading, *side)? {
                if let Some(proof) = beyond(*side, *limit, counted) {
                    found.insert(
                        Identity::Bound {
                            rule: id.clone(),
                            side: *side,
                            member,
                        },
                        proof,
                    );
                }
            }
        }
    }
    Ok(found)
}

/// Returns the files of each of `granted`, a forbid's grants, its path's
/// and its `to`'s, read at the place of the other sign, as a second set's
/// part after `except` is (4.4).
///
/// # Errors
///
/// Returns [`Unbound`] where a set names the member in hand.
pub(super) fn grants(
    granted: &[Grant],
    graph: &Graph,
    reading: Reading<'_>,
) -> Result<Vec<(Files, Files)>, Unbound> {
    let read = |set: &Selector| evaluate(set, graph, reading.flipped(), None);
    granted
        .iter()
        .map(|grant| Ok((read(&grant.path)?, read(&grant.to)?)))
        .collect()
}

/// Returns the files of `files`, a member's, that may name `reached`
/// where a grant does not let them: those that no grant of `granted`, each
/// the files of its path and of its `to`, holds in its `to` where its path
/// holds `reached` (13.5).
pub(super) fn ungranted(files: &Files, reached: &Node, granted: &[(Files, Files)]) -> Files {
    let Node::File(reached) = reached else {
        return files.clone();
    };
    let to: Vec<&Files> = granted
        .iter()
        .filter(|(path, _)| path.contains(reached))
        .map(|(_, to)| to)
        .collect();
    files
        .iter()
        .filter(|file| !to.iter().any(|to| to.contains(*file)))
        .cloned()
        .collect()
}

/// Returns the files of a forbid's set to avoid, `avoiding`, read at the
/// place of the other sign (4.4), or none where the forbid has none.
///
/// # Errors
///
/// Returns [`Unbound`] where the set names the member in hand (1.33).
pub(super) fn avoided(
    avoiding: Option<&Selector>,
    graph: &Graph,
    reading: Reading<'_>,
) -> Result<Files, Unbound> {
    avoiding.map_or_else(
        || Ok(Files::new()),
        |set| evaluate(set, graph, reading.flipped(), None),
    )
}

/// Returns the proof that `files`, a member's, reach `reached` on
/// `routes` by a route that takes no step in `avoided`, or, as `forbids`
/// says, name it on `named`, the edges into packages those that `followed`
/// follows: a chain, or one hop, to a file or into an external package
/// (section 3's table, 1.32, 1.34); `None` where they do not.
pub(super) fn proved(
    (graph, cut, positive): (&Graph, &Cut, Certainty),
    (reached, forbids): (&Node, Forbids),
    files: &Files,
    (routes, named, followed, avoided): (&Edges, &Edges, &Followed, &Files),
) -> Option<Vec<File>> {
    match (reached, forbids) {
        (Node::File(file), Forbids::Reaching) => {
            chain_avoiding(files, &Files::from([file.clone()]), routes, avoided)
        }
        (Node::File(file), Forbids::Naming) => hop(files, file, named),
        (Node::External(_), _) if skips_packages() => None,
        (Node::External(package), Forbids::Reaching) => into(
            (graph, cut, positive),
            files,
            package,
            (routes, avoided),
            followed,
        ),
        (Node::External(package), Forbids::Naming) => {
            naming_package((graph, cut), files, package, followed.up_to)
        }
        (Node::Missing(name), Forbids::Naming) => {
            writing((graph, cut), files, name, (followed.up_to, positive))
        }
        (Node::Missing(_), Forbids::Reaching) => None,
    }
}

/// Returns the missing import by which a file of `files` writes the
/// missing name `name` at a hop word that `point` includes, of those files
/// the first by its path, as a chain of one hop into it (1.37); `None`
/// where none writes it. A missing import whose missing part's file would
/// stand at an ignored path gives a possible hop (2.68 of
/// `docs/spec/graph.md`), which the graph of `positive` holds only where
/// it is the possible graph.
fn writing(
    (graph, cut): (&Graph, &Cut),
    files: &Files,
    name: &str,
    (point, positive): (Point, Certainty),
) -> Option<Vec<File>> {
    files
        .iter()
        .find(|file| {
            graph.writing_names().any(|import| {
                import.file == **file
                    && import.name == name
                    && !cut.cuts_missing(file, name)
                    && point.includes(import.loads)
                    && import.certainty <= positive
            })
        })
        .map(|file| vec![file.clone(), name.to_owned()])
}

/// Returns whether the model carries the fault that judges no external
/// package of a forbid's second set; never outside the tests.
fn skips_packages() -> bool {
    #[cfg(test)]
    {
        use super::fault::{Fault, carries};
        carries(Fault::ForbidsNoPackage)
    }
    #[cfg(not(test))]
    {
        false
    }
}

/// Returns the chain from `files` into the external package `package`, on
/// `routes` and the edges into it that `followed` follows: the chain to
/// the files that have such an edge, and then the package, its last hop
/// that edge (1.31; 3.17 of `docs/spec/graph.md`); `None` where no file of
/// `files` reaches it. The file that enters the package is a step of the
/// route, and so is in `avoided` only where the route starts there (1.32).
fn into(
    (graph, cut, positive): (&Graph, &Cut, Certainty),
    files: &Files,
    package: &str,
    (routes, avoided): (&Edges, &Files),
    followed: &Followed,
) -> Option<Vec<File>> {
    let entering: Files = graph
        .externals()
        .iter()
        .filter(|edge| edge.package == package && followed.follows_out(edge, positive))
        .filter(|edge| !cut.cuts_out(&edge.file, &edge.package))
        .map(|edge| edge.file.clone())
        .filter(|file| !avoided.contains(file) || files.contains(file))
        .collect();
    let mut route = chain_avoiding(files, &entering, routes, avoided)?;
    route.push(package.to_owned());
    Some(route)
}

/// Returns the edge by which a statement of a file of `files` names the
/// external package `package` up to `point`, of those files the first by
/// its path, as a chain of one hop into it (1.13, 1.30); `None` where none
/// names it.
fn naming_package(
    (graph, cut): (&Graph, &Cut),
    files: &Files,
    package: &str,
    point: Point,
) -> Option<Vec<File>> {
    files
        .iter()
        .find(|file| {
            graph.externals().iter().any(|edge| {
                edge.file == **file
                    && edge.package == package
                    && edge.means == Means::Statement
                    && point.includes(edge.loads)
                    && !cut.cuts_out(&edge.file, &edge.package)
            })
        })
        .map(|file| vec![file.clone(), package.to_owned()])
}

/// Returns the edge by which a file of `files` names `reached`, of those
/// files the first by its path, as a chain of one hop (section 3's table);
/// `None` where none names it.
fn hop(files: &Files, reached: &str, named: &Edges) -> Option<Vec<File>> {
    files
        .iter()
        .find(|file| named.contains(&((*file).clone(), reached.to_owned())))
        .map(|file| vec![file.clone(), reached.to_owned()])
}

/// Returns the members of `subject`, each with its files, in the order of
/// their names (1.3). The subject's set is read with no member in hand.
pub(super) fn members(
    subject: &Subject,
    graph: &Graph,
    reading: Reading<'_>,
) -> Result<Members, Unbound> {
    let set = evaluate(&subject.set, graph, reading, None)?;
    Ok(match subject.grain {
        Grain::Files => set
            .iter()
            .map(|file| (Member::File(file.clone()), Files::from([file.clone()])))
            .collect(),
        Grain::Units => {
            let mut units: BTreeMap<String, Files> = BTreeMap::new();
            for unit in graph.units() {
                let held: Files = unit
                    .files
                    .iter()
                    .filter(|file| set.contains(*file))
                    .cloned()
                    .collect();
                if !held.is_empty() {
                    units.entry(unit.name.clone()).or_default().extend(held);
                }
            }
            units
                .into_iter()
                .map(|(name, files)| (Member::Unit(name), files))
                .collect()
        }
    })
}

/// The member in hand, with the files that `self` and `siblings(self)` name
/// on a reading and on the flipped reading.
pub(super) struct InHand {
    /// The member.
    pub(super) member: Member,
    /// Its files, as the reading gives the subject.
    pub(super) files: Files,
    /// Its siblings' files, as the reading gives the subject.
    siblings: Files,
    /// Its files, as the flipped reading gives the subject.
    files_flipped: Files,
    /// Its siblings' files, as the flipped reading gives the subject.
    siblings_flipped: Files,
}

impl InHand {
    /// Returns the binding that names this member in hand.
    pub(super) const fn binding(&self) -> Binding<'_> {
        Binding {
            member: &self.files,
            siblings: &self.siblings,
            member_flipped: &self.files_flipped,
            siblings_flipped: &self.siblings_flipped,
        }
    }
}

/// Returns each member of `subject` as `reading` gives it, in the order of
/// the members' names, with what `self` and `siblings(self)` name for it on
/// `reading` and on the flipped reading.
pub(super) fn in_hand(
    subject: &Subject,
    graph: &Graph,
    reading: Reading<'_>,
) -> Result<Vec<InHand>, Unbound> {
    let given = members(subject, graph, reading)?;
    let flipped = members(subject, graph, reading.flipped())?;
    Ok(given
        .iter()
        .map(|(member, files)| InHand {
            member: member.clone(),
            files: files.clone(),
            siblings: siblings(&given, member),
            files_flipped: flipped
                .iter()
                .find(|(other, _)| other == member)
                .map_or_default(|(_, files)| files.clone()),
            siblings_flipped: siblings(&flipped, member),
        })
        .collect())
}

/// Returns the files of every member of `members` but `member`.
fn siblings(members: &Members, member: &Member) -> Files {
    members
        .iter()
        .filter(|(other, _)| other != member)
        .flat_map(|(_, files)| files.iter().cloned())
        .collect()
}

/// Returns the proof that a member whose count holds `counted` passes the
/// bound of `side` at `limit`; none where it keeps within it.
fn beyond(side: Side, limit: usize, counted: Files) -> Option<Proof> {
    let number = counted.len();
    match side {
        Side::Upper => (number > limit).then(|| Proof::Over {
            count: number,
            counted: counted.into_iter().collect(),
        }),
        Side::Lower => (number < limit).then(|| Proof::Under {
            count: number,
            lacks: limit - number,
        }),
    }
}

/// Returns the set that a bound counts for each member of `subject`, or once
/// with no member where it has none. The members are read with `reading`,
/// and the count with `reading` on an upper side and flipped on a lower one,
/// the binding flipped with it.
fn counts(
    subject: Option<&Subject>,
    count: &Selector,
    graph: &Graph,
    reading: Reading<'_>,
    side: Side,
) -> Result<Vec<(Option<Member>, Files)>, Unbound> {
    let at = |binding: Option<Binding<'_>>| match side {
        Side::Upper => evaluate(count, graph, reading, binding),
        Side::Lower => evaluate(
            count,
            graph,
            reading.flipped(),
            binding.map(Binding::flipped),
        ),
    };
    let Some(subject) = subject else {
        return Ok(vec![(None, at(None)?)]);
    };
    let mut counted = Vec::new();
    for hand in in_hand(subject, graph, reading)? {
        counted.push((Some(hand.member.clone()), at(Some(hand.binding()))?));
    }
    Ok(counted)
}
