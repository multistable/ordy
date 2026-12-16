// SPDX-License-Identifier: MIT OR Apache-2.0
//! One reading of one graph for an acyclic rule held by the sets of its members: its members, placed by their keys, the members that each reaches and is reached by, from one closure of its view, or of its view split at the set that it avoids, and the chains between two of them.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use graph::{Cut, Edge, FileId, Node, Role, Set, Unbound, View, Witness};

use super::rows::Rows;
use crate::judge::{Asked, Held, Reading, chains_to, own};
use crate::rule::{Form, Rule};

/// One reading of one graph: the rule's members on it, the place among
/// them of each name's member, the view whose routes the rule follows
/// there, and the set that it avoids.
pub(super) struct Side<'a, R: Role> {
    /// The members, in the order of their names.
    members: Rc<[Held<R>]>,
    /// The key of each member, in their order: its name, or, of a member
    /// file of a graph of the base, the path of the head's file paired with
    /// it, which names its breaches as the head's do (7.12).
    keys: Vec<String>,
    /// The place among `members` of each key's member; none where the
    /// reading has no member of that key.
    at: Vec<Option<usize>>,
    /// The view.
    view: View<'a, R>,
    /// The reading.
    reading: Reading,
    /// The set to avoid, once asked: where the rule has one and the side
    /// has a pair without it.
    avoided: Option<Set<R>>,
}

impl<'a, R: Role> Side<'a, R> {
    /// Returns what `rule` asks of `asked` on `reading`: its members, each
    /// with the key that `key` gives it, and its view without the edges of
    /// `cut`, the rule's own, no key placed yet, and its set to avoid not
    /// asked yet.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] where its subject or its set to avoid names the
    /// member in hand (1.33).
    pub(super) fn asked(
        asked: &mut Asked<'a, R>,
        (rule, cut): (&Rule, &Cut<R>),
        reading: Reading,
        key: impl Fn(&Held<R>) -> String,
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
        let keys = members.iter().map(key).collect();
        Ok(Self {
            members,
            keys,
            at: Vec::new(),
            view: asked
                .view(universe, reading.positive(), followed)
                .without(cut),
            reading,
            avoided: None,
        })
    }

    /// Returns the keys of the members.
    pub(super) fn keys(&self) -> impl Iterator<Item = &String> + '_ {
        self.keys.iter()
    }

    /// Places each of `keys` among the members.
    pub(super) fn place(&mut self, keys: &[String]) {
        let own: BTreeMap<&str, usize> = self
            .keys
            .iter()
            .enumerate()
            .map(|(at, key)| (key.as_str(), at))
            .collect();
        self.at = keys
            .iter()
            .map(|key| own.get(key.as_str()).copied())
            .collect();
    }

    /// Returns the member of the key at `name`.
    pub(super) fn held(&self, name: usize) -> Option<&Held<R>> {
        let at = self.at.get(name).copied().flatten()?;
        self.members.get(at)
    }

    /// Returns, for each key, the keys of the members of `rule` that its
    /// member reaches and that reach it on the side, from one closure of the
    /// view with a column for each key; where the rule avoids a set, and
    /// that closure finds a pair, the set is asked of `asked`, and the pairs
    /// are read again from one closure of the view split at it, as
    /// [`Side::split`] says.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] where the set to avoid names the member in hand.
    pub(super) fn partners(
        &mut self,
        asked: &mut Asked<'a, R>,
        rule: &Rule,
    ) -> Result<Rows, Unbound> {
        let partners = self.reaches(None).mutual();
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
        let found = self.reaches(Some(&avoided)).mutual();
        self.avoided = Some(avoided);
        Ok(found)
    }

    /// Returns, for each key, the keys of the members that its member
    /// reaches: on the view, or, where `avoided` is given, on the view split
    /// at it, as [`Side::split`] says, from one closure with a column for
    /// each key, a member's row read once for each component of its files.
    fn reaches(&self, avoided: Option<&Set<R>>) -> Rows {
        let names = self.at.len();
        let columns: Vec<Set<R>> = (0..names)
            .map(|name| self.held(name).map_or_else(|| Set::of_files([], []), own))
            .collect();
        let graph = self.view.graph();
        let starts = |file: FileId<R>| avoided.is_some_and(|set| set.holds_file(&graph, file));
        let view = avoided.map_or_else(|| self.view.clone(), |set| self.split(set));
        let closure = view.closure(&columns);
        let mut reaches = Rows::new(names);
        for name in 0..names {
            let Some(held) = self.held(name) else {
                continue;
            };
            let mut seen: BTreeSet<usize> = BTreeSet::new();
            let mut read = |file: FileId<R>| {
                let number = closure.condensed().of(file);
                if number.is_some_and(|number| seen.insert(number)) {
                    for column in closure.reached(file) {
                        reaches.set(name, column);
                    }
                }
            };
            for file in &held.files {
                read(*file);
                if starts(*file) {
                    let next = self.view.edges_from(*file).map(|edge| edge.to);
                    next.for_each(&mut read);
                }
            }
        }
        reaches
    }

    /// Returns the view split at `avoided`: each of its files stands as two
    /// nodes, one that starts routes, with its edges out, and one that ends
    /// them, with its edges in, so that a route takes no step in the set
    /// and may start or end there (1.32 to 1.34 of `docs/spec/rules.md`).
    /// The node that ends routes is the file on this view, which follows no
    /// edge out of it; the one that starts them is read by
    /// [`Side::reaches`], from the files that the file's own edges reach.
    fn split(&self, avoided: &Set<R>) -> View<'a, R> {
        let graph = self.view.graph();
        let out = avoided.files(&graph).flat_map(|file| {
            let edges = self.view.edges_from(file);
            edges.map(|edge| (edge.from, Node::File(edge.to)))
        });
        let out: Vec<(FileId<R>, Node<R>)> = out.collect();
        self.view.clone().without(&Cut::of(out))
    }

    /// Returns each pair of keys, the first before the second, that `new`
    /// holds and whose members an edge of the view joins, from a file of one
    /// to a file of the other, for which `added` says that the change adds
    /// it; a file that members that nest both hold is a file of each.
    pub(super) fn joined(
        &self,
        new: &Rows,
        added: impl Fn(Edge<R>) -> bool,
    ) -> BTreeSet<(usize, usize)> {
        let mut owners: BTreeMap<FileId<R>, Vec<usize>> = BTreeMap::new();
        for name in 0..self.at.len() {
            let files = self
                .held(name)
                .map_or(&[][..], |held| held.files.as_slice());
            for file in files {
                owners.entry(*file).or_default().push(name);
            }
        }
        let mut joined: BTreeSet<(usize, usize)> = BTreeSet::new();
        for (file, from) in &owners {
            for edge in self.view.edges_from(*file) {
                let to = owners.get(&edge.to).map_or(&[][..], Vec::as_slice);
                let pairs = from
                    .iter()
                    .flat_map(|one| to.iter().map(move |other| (*one, *other)));
                let ends: Vec<(usize, usize)> = pairs
                    .filter(|(one, other)| one != other && new.holds(*one, *other))
                    .collect();
                if !ends.is_empty() && added(edge) {
                    joined.extend(
                        ends.into_iter()
                            .map(|(one, other)| (one.min(other), one.max(other))),
                    );
                }
            }
        }
        joined
    }

    /// Returns the chain from the files of the member of the key at `from`
    /// to those of the member of each key at `to`, as [`chains_to`] finds
    /// them, taking no step in the set to avoid (1.32 of
    /// `docs/spec/rules.md`).
    pub(super) fn chains(&self, from: usize, to: &BTreeSet<usize>) -> BTreeMap<usize, Witness<R>> {
        let Some(held) = self.held(from) else {
            return BTreeMap::new();
        };
        let to = to.iter().filter_map(|key| Some((*key, self.held(*key)?)));
        let none = Set::of_files([], []);
        let avoided = self.avoided.as_ref().unwrap_or(&none);
        chains_to(&self.view, held, to, avoided)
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
