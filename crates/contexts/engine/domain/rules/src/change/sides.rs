// SPDX-License-Identifier: MIT OR Apache-2.0
//! One reading of one graph for an acyclic rule at the grain of units: its members, placed by their names, the members that each reaches and is reached by, from one closure of its view, and the chains between two of them.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use graph::{FileId, Node, Role, Set, Unbound, View, Witness};

use super::rows::Rows;
use crate::judge::{Asked, Held, Reading};
use crate::rule::{Form, Rule};

/// One reading of one graph: the rule's members on it, the place among
/// them of each name's member, the view whose routes the rule follows
/// there, and the set that it avoids.
pub(super) struct Side<'a, R: Role> {
    /// The members, in the order of their names.
    members: Rc<[Held<R>]>,
    /// The place among `members` of each name's member; none where the
    /// reading has no member of that name.
    at: Vec<Option<usize>>,
    /// The view.
    view: View<'a, R>,
    /// The reading.
    reading: Reading,
    /// The set to avoid, once asked: where the rule has one and the side
    /// has a pair without it.
    avoided: Option<Set<R>>,
}

/// Returns the set of the files of `held`.
fn own<R: Role>(held: &Held<R>) -> Set<R> {
    Set::of_files(held.files.iter().copied(), [])
}

/// Returns the nodes of `chain`, its first and each that a hop reaches.
fn route<R: Role>(chain: &Witness<R>) -> Vec<Node<R>> {
    std::iter::once(chain.start)
        .chain(chain.hops.iter().filter_map(graph::Hop::to))
        .collect()
}

impl<'a, R: Role> Side<'a, R> {
    /// Returns what `rule` asks of `asked` on `reading`: its members and
    /// its view, no name placed yet, and its set to avoid not asked yet.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] where its subject or its set to avoid names the
    /// member in hand (1.33).
    pub(super) fn asked(
        asked: &mut Asked<'a, R>,
        rule: &Rule,
        reading: Reading,
    ) -> Result<Self, Unbound> {
        let universe = asked.universe(&rule.universe);
        let followed = &rule.followed;
        let (_, members) = asked.members(rule.form.subject(), universe, reading, followed)?;
        if let Form::Acyclic {
            avoiding: Some(avoiding),
            ..
        } = &rule.form
            && avoiding.names_a_member()
        {
            return Err(Unbound);
        }
        Ok(Self {
            members,
            at: Vec::new(),
            view: asked.view(universe, reading.positive(), followed),
            reading,
            avoided: None,
        })
    }

    /// Returns the names of the members.
    pub(super) fn names(&self) -> impl Iterator<Item = String> + '_ {
        self.members
            .iter()
            .map(|held| held.member.name().to_owned())
    }

    /// Places each of `names` among the members.
    pub(super) fn place(&mut self, names: &[String]) {
        let members = &self.members;
        let found = |name: &String| {
            let by = |held: &Held<R>| held.member.name().cmp(name.as_str());
            members.binary_search_by(by).ok()
        };
        self.at = names.iter().map(found).collect();
    }

    /// Returns the member of the name at `name`.
    pub(super) fn held(&self, name: usize) -> Option<&Held<R>> {
        let at = self.at.get(name).copied().flatten()?;
        self.members.get(at)
    }

    /// Returns, for each name, the names of the members of `rule` that its
    /// member reaches and that reach it on the side: from one closure of the
    /// view with a column for each name, and, where the rule avoids a set,
    /// of those, the members that each reaches by a walk back from it that
    /// takes no step in the set, which is asked of `asked` only where the
    /// closure finds a pair, since a set to avoid adds no breach (1.32).
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] where the set to avoid names the member in hand.
    pub(super) fn partners(
        &mut self,
        asked: &mut Asked<'a, R>,
        rule: &Rule,
    ) -> Result<Rows, Unbound> {
        let names = self.at.len();
        let columns: Vec<Set<R>> = (0..names)
            .map(|name| self.held(name).map_or_else(|| Set::of_files([], []), own))
            .collect();
        let closure = self.view.closure(&columns);
        let mut reaches = Rows::new(names);
        for name in 0..names {
            let Some(held) = self.held(name) else {
                continue;
            };
            let mut seen: BTreeSet<usize> = BTreeSet::new();
            for file in &held.files {
                let number = closure.condensed().of(*file);
                if number.is_some_and(|number| seen.insert(number)) {
                    for column in closure.reached(*file) {
                        reaches.set(name, column);
                    }
                }
            }
        }
        let partners = reaches.mutual();
        let Form::Acyclic {
            avoiding: Some(avoiding),
            ..
        } = &rule.form
        else {
            return Ok(partners);
        };
        if partners.is_empty() {
            return Ok(partners);
        }
        let universe = asked.universe(&rule.universe);
        let at = asked.set(avoiding, universe, self.reading.flipped(), &rule.followed)?;
        let avoided = asked.get(at).cloned();
        let avoided = avoided.unwrap_or_else(|| Set::of_files([], []));
        let found = self.avoiding(&partners, &avoided);
        self.avoided = Some(avoided);
        Ok(found)
    }

    /// Returns, of `partners`, the pairs of members that reach each other
    /// by routes that take no step in `avoided`: one walk back from each
    /// member that has a partner, avoiding the set, finds those of its
    /// partners that reach it so.
    fn avoiding(&self, partners: &Rows, avoided: &Set<R>) -> Rows {
        let graph = self.view.graph();
        let mut reaching = Rows::new(partners.names);
        for name in 0..partners.names {
            let Some(held) = self.held(name) else {
                continue;
            };
            if partners.ones(name).next().is_none() {
                continue;
            }
            let leading = self.view.dependents(&own(held), avoided);
            for other in partners.ones(name) {
                let files = self
                    .held(other)
                    .map_or(&[][..], |other| other.files.as_slice());
                if files.iter().any(|file| leading.holds_file(&graph, *file)) {
                    reaching.set(name, other);
                }
            }
        }
        reaching.mutual()
    }

    /// Returns the chain from the files of the member named at `from` to
    /// those of each member named at `to`, by one search: of the chains to
    /// a member's files, the shortest, and of the shortest the first by
    /// its route, each taking no step in the set to avoid (3.6 of
    /// `docs/spec/graph.md`, 1.32 of `docs/spec/rules.md`). A chain to a
    /// node is the one that a search for it alone finds, so it is the same
    /// whatever else is searched for.
    pub(super) fn chains(&self, from: usize, to: &BTreeSet<usize>) -> BTreeMap<usize, Witness<R>> {
        let mut chains: BTreeMap<usize, Witness<R>> = BTreeMap::new();
        let Some(held) = self.held(from) else {
            return chains;
        };
        let mut owner: BTreeMap<FileId<R>, usize> = BTreeMap::new();
        for name in to {
            let files = self
                .held(*name)
                .map_or(&[][..], |other| other.files.as_slice());
            owner.extend(files.iter().map(|file| (*file, *name)));
        }
        let none = Set::of_files([], []);
        let avoided = self.avoided.as_ref().unwrap_or(&none);
        let targets = Set::of_files(owner.keys().copied(), []);
        for chain in self.view.chains(&own(held), &targets, avoided) {
            let Node::File(end) = chain.end() else {
                continue;
            };
            let Some(name) = owner.get(&end).copied() else {
                continue;
            };
            let shorter = chains.get(&name).is_none_or(|held| {
                (chain.hops.len(), route(&chain)) < (held.hops.len(), route(held))
            });
            if shorter {
                chains.insert(name, chain);
            }
        }
        chains
    }
}

/// The pairs of the two readings of one graph, by the places of their
/// names: every breach, and the certain ones (5.3).
pub(super) struct Pairs {
    /// Every breach: a pair of the strict reading or of the lenient one.
    pub(super) any: Rows,
    /// The certain breaches: the pairs of the lenient reading.
    pub(super) certain: Rows,
}

/// Returns the pairs of `rule` on `strict` and `lenient`, the two readings
/// of the graph of `asked`: the lenient reading's only where the strict one
/// finds a pair, as a rule set is judged.
///
/// # Errors
///
/// Returns [`Unbound`] where the rule's set to avoid names the member in
/// hand.
pub(super) fn paired<'a, R: Role>(
    asked: &mut Asked<'a, R>,
    rule: &Rule,
    (strict, lenient): (&mut Side<'a, R>, &mut Side<'a, R>),
) -> Result<Pairs, Unbound> {
    let found = strict.partners(asked, rule)?;
    if found.is_empty() {
        let certain = Rows::new(found.names);
        return Ok(Pairs {
            any: found,
            certain,
        });
    }
    let certain = lenient.partners(asked, rule)?;
    Ok(Pairs {
        any: found.with(&certain, |one, other| one | other),
        certain,
    })
}
