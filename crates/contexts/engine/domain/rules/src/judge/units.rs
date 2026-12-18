// SPDX-License-Identifier: MIT OR Apache-2.0
//! The unit graph of a view: each file merged with the files of its unit, which proves a rule kept and nothing else, asked first only where a closure on files would cost more (section 6 of `docs/spec/rules.md`).
//!
//! Its nodes are the units, the files in no unit and the external packages,
//! and a node steps to another where an edge that the view follows goes
//! from a file of the first to a file of the second, or into the package
//! (6.6). Every route of the view is one of the unit graph, so a member
//! whose node reaches no node of its second set reaches no file and no
//! package of it: the rule is kept on the files, whatever the sets that it
//! asks of them.

use std::collections::{BTreeMap, BTreeSet};

use graph::{FileId, Followed, Graph, IMPORT_STATEMENT, Role, Set, Unbound, View};

use super::Reading;
use super::asked::{Asked, Held};
use super::plan::{Ask, Target};
use crate::rule::{Forbids, Form, Rule};
use crate::sign::{Holds, holds};
use crate::verdict::Found;

/// What the unit graph shows of a rule (6.1 to 6.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum OnUnits {
    /// The rule holds on smaller graphs, and the unit graph of its strict
    /// reading shows no member reaching what it must not: it is kept on
    /// the graph (6.1).
    Kept,
    /// The unit graph shows a member reaching what it must not, which
    /// proves nothing of the graph (6.2).
    NotShown,
    /// The rule does not hold on smaller graphs, and is judged on the graph
    /// alone (6.3).
    FilesAlone,
}

/// Returns what the unit graph of `graph` shows of `rule`: the unit graph
/// of the view of its strict reading within its universe (6.5), its sets
/// asked on the graph's files; nothing of a rule that holds missing names,
/// of which the unit graph holds none (6.7).
///
/// # Errors
///
/// Returns [`Unbound`] where the rule's subject names `self` or
/// `siblings(self)`.
pub fn on_units<R: Role>(graph: &Graph<'_, R>, rule: &Rule) -> Result<OnUnits, Unbound> {
    let mut asked = Asked::new(graph);
    let ask = super::plan::ask(&mut asked, rule, 0, Reading::Strict)?;
    if rule.holds_missing() || !matches!(holds(rule), Holds::OnSmaller | Holds::OnBoth) {
        return Ok(OnUnits::FilesAlone);
    }
    let view = view_of(&asked, rule, &ask);
    let quotient = Quotient::of(&view);
    Ok(if quotient.keeps(&asked, rule, &ask) {
        OnUnits::Kept
    } else {
        OnUnits::NotShown
    })
}

/// The rules that the unit graph shows kept, each by its place with no
/// breach found, and the asks left for the closure on files.
pub(super) type Sifted<R> = (Vec<(usize, Found<R>)>, Vec<Ask<R>>);

/// How far a route of the unit graph goes: one hop, for what a member
/// names, or any number, for what it reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hops {
    /// One hop.
    One,
    /// Any number of hops.
    Any,
}

/// Returns `asks`, all following `view`, less those that the unit graph of
/// `view` shows kept, each of which is found to have no breach.
pub(super) fn sifted<R: Role>(
    asked: &Asked<'_, R>,
    view: &View<'_, R>,
    asks: Vec<Ask<R>>,
) -> Sifted<R> {
    let quotient = Quotient::of(view);
    let mut kept = Vec::new();
    let mut left = Vec::new();
    for ask in asks {
        let shown = quotient.reaches_nothing(asked, &ask);
        if shown {
            kept.push((ask.rule, Found::new()));
        } else {
            left.push(ask);
        }
    }
    (kept, left)
}

/// Returns the view that `rule` is judged on, on its strict reading: what
/// it follows, or the edges of an import statement up to its point for a
/// forbid with `direct = true`, within its universe.
fn view_of<'bytes, R: Role>(
    asked: &Asked<'bytes, R>,
    rule: &Rule,
    ask: &Ask<R>,
) -> View<'bytes, R> {
    let followed = match rule.form {
        Form::Forbid {
            forbids: Forbids::Naming,
            ..
        } => Followed::naming(rule.followed.point(), &[IMPORT_STATEMENT]),
        Form::Forbid {
            forbids: Forbids::Reaching,
            ..
        }
        | Form::Acyclic { .. } => rule.followed.clone(),
    };
    asked.view(ask.universe, Reading::Strict.positive(), &followed)
}

/// The unit graph of a view: each file's node, each external package's,
/// and each node's steps.
struct Quotient {
    /// The node of each file, by its place: its unit's, or its own.
    node: Vec<usize>,
    /// The node of the first external package; each other stands after it
    /// by its place.
    packages: usize,
    /// The nodes that each node steps to, each once, in their order.
    steps: Vec<Vec<usize>>,
}

impl Quotient {
    /// Returns the unit graph of `view`.
    fn of<R: Role>(view: &View<'_, R>) -> Self {
        let graph = view.graph();
        let units = graph.units().len();
        let node: Vec<usize> = graph
            .files()
            .enumerate()
            .map(|(at, file)| {
                graph
                    .unit_of(file)
                    .map_or(units + at, |unit| place(unit.index()))
            })
            .collect();
        let packages = units + node.len();
        let mut steps: Vec<BTreeSet<usize>> =
            vec![BTreeSet::new(); packages + graph.externals().len()];
        for file in graph.files() {
            let Some(from) = node.get(place(file.index())) else {
                continue;
            };
            let Some(out) = steps.get_mut(*from) else {
                continue;
            };
            for edge in view.edges_from(file) {
                if let Some(to) = node.get(place(edge.to.index())) {
                    out.insert(*to);
                }
            }
            for edge in view.externals_from(file) {
                out.insert(packages + place(edge.package.index()));
            }
        }
        Self {
            node,
            packages,
            steps: steps
                .into_iter()
                .map(|out| out.into_iter().collect())
                .collect(),
        }
    }

    /// Returns the nodes of `files`.
    fn nodes<R: Role>(&self, files: impl IntoIterator<Item = FileId<R>>) -> BTreeSet<usize> {
        files
            .into_iter()
            .filter_map(|file| self.node.get(place(file.index())).copied())
            .collect()
    }

    /// Returns the nodes of the files and the external packages of `set`.
    fn targets<R: Role>(&self, graph: &Graph<'_, R>, set: &Set<R>) -> BTreeSet<usize> {
        let mut nodes = self.nodes(set.files(graph));
        nodes.extend(
            set.externals()
                .map(|package| self.packages + place(package.index())),
        );
        nodes
    }

    /// Returns the nodes that a route from `from` of `hops` reaches, `from`
    /// among them.
    fn reached(&self, from: &BTreeSet<usize>, hops: Hops) -> BTreeSet<usize> {
        let mut seen = from.clone();
        let mut next: Vec<usize> = from.iter().copied().collect();
        while let Some(node) = next.pop() {
            for to in self.steps.get(node).into_iter().flatten() {
                if seen.insert(*to) && hops == Hops::Any {
                    next.push(*to);
                }
            }
        }
        seen
    }

    /// Returns the nodes that a route from `from` reaches, `from` among
    /// them, where a route that comes to a node of a member, each of whose
    /// nodes `holding` gives with the nodes of each member that holds it,
    /// may go on from any node of that member, as a route of files does
    /// from any file of a member (1.6): every such route of the view's files
    /// is one of the unit graph, whatever the set to avoid.
    fn joined(
        &self,
        from: &BTreeSet<usize>,
        holding: &BTreeMap<usize, Vec<&BTreeSet<usize>>>,
    ) -> BTreeSet<usize> {
        let mut seen = from.clone();
        let mut next: Vec<usize> = from.iter().copied().collect();
        while let Some(node) = next.pop() {
            let joined = holding.get(&node).into_iter().flatten().copied().flatten();
            for to in self.steps.get(node).into_iter().flatten().chain(joined) {
                if seen.insert(*to) {
                    next.push(*to);
                }
            }
        }
        seen
    }

    /// Returns whether the unit graph shows `ask`'s rule kept: no member
    /// reaches a node of its second set, or no two members reach each
    /// other's nodes.
    fn reaches_nothing<R: Role>(&self, asked: &Asked<'_, R>, ask: &Ask<R>) -> bool {
        self.shows_kept(asked, ask, Hops::Any)
    }

    /// Returns whether the unit graph shows `rule`, as `ask` asks it, kept.
    fn keeps<R: Role>(&self, asked: &Asked<'_, R>, rule: &Rule, ask: &Ask<R>) -> bool {
        let hops = match rule.form {
            Form::Forbid {
                forbids: Forbids::Naming,
                ..
            } => Hops::One,
            Form::Forbid {
                forbids: Forbids::Reaching,
                ..
            }
            | Form::Acyclic { .. } => Hops::Any,
        };
        self.shows_kept(asked, ask, hops)
    }

    /// Returns whether no member of `ask` reaches, by a route of `hops`, a
    /// node of what it is judged against; never where that holds missing
    /// names, which the unit graph holds none of (6.7).
    fn shows_kept<R: Role>(&self, asked: &Asked<'_, R>, ask: &Ask<R>, hops: Hops) -> bool {
        let graph = asked.graph();
        let names = |set: &Set<R>| set.missing().next().is_some();
        let writes = match &ask.target {
            Target::Static(set) => asked.get(*set).is_some_and(names),
            Target::PerMember(sets) => sets.iter().any(names),
            Target::Members => false,
        };
        if writes {
            return false;
        }
        let own = |held: &Held<R>| self.nodes(held.files.iter().copied());
        match &ask.target {
            Target::Static(set) => {
                let to = asked
                    .get(*set)
                    .map_or_else(BTreeSet::new, |set| self.targets(graph, set));
                let from = ask.members.iter().flat_map(own).collect();
                self.reached(&from, hops).is_disjoint(&to)
            }
            Target::PerMember(sets) => ask.members.iter().zip(sets).all(|(held, set)| {
                let to = self.targets(graph, set);
                self.reached(&own(held), hops).is_disjoint(&to)
            }),
            Target::Members => {
                let nodes: Vec<BTreeSet<usize>> = ask.members.iter().map(own).collect();
                let mut holding: BTreeMap<usize, Vec<&BTreeSet<usize>>> = BTreeMap::new();
                for member in nodes.iter().filter(|member| member.len() > 1) {
                    for node in member {
                        holding.entry(*node).or_default().push(member);
                    }
                }
                let reached: Vec<BTreeSet<usize>> = nodes
                    .iter()
                    .map(|from| self.joined(from, &holding))
                    .collect();
                reached.iter().enumerate().all(|(at, there)| {
                    nodes
                        .iter()
                        .enumerate()
                        .skip(at + 1)
                        .all(|(other, theirs)| {
                            let back = reached.get(other);
                            let mine = nodes.get(at);
                            there.is_disjoint(theirs)
                                || back
                                    .zip(mine)
                                    .is_none_or(|(back, mine)| back.is_disjoint(mine))
                        })
                })
            }
        }
    }
}

/// Returns `index` as a place in a list.
fn place(index: u32) -> usize {
    usize::try_from(index).unwrap_or(usize::MAX)
}
