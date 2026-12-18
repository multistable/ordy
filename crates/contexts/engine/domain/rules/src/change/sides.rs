// SPDX-License-Identifier: MIT OR Apache-2.0
//! One reading of one graph for an acyclic rule held by the sets of its members: its members, placed by their keys, the members that each reaches and is reached by, each member taken whole, from the components of its view or of its view split at the set that it avoids, and the routes between two of them, as `judge`'s `Acyclic` reads them.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use graph::{Cut, Edge, FileId, Role, Set, Unbound, View};

use crate::breach::Route;
use crate::judge::{Acyclic, Asked, Held, Reading};
use crate::rows::Rows;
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

    /// Returns the members by the places of their keys, as [`Acyclic`]
    /// takes them, avoiding `avoided`.
    fn acyclic<'h>(&'h self, avoided: &'h Set<R>) -> Acyclic<'h, 'a, R> {
        let members = (0..self.at.len()).map(|name| self.held(name)).collect();
        Acyclic::new(&self.view, members, avoided)
    }

    /// Returns, for each key, the keys of the members of `rule` that its
    /// member reaches and that reach it on the side, each member taken
    /// whole, as [`Acyclic::partners`] reads them; where the rule avoids a
    /// set, and they find a pair, the set is asked of `asked`, and the pairs
    /// are read again avoiding it.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] where the set to avoid names the member in hand.
    pub(super) fn partners(
        &mut self,
        asked: &mut Asked<'a, R>,
        rule: &Rule,
    ) -> Result<Rows, Unbound> {
        let none = Set::of_files([], []);
        let partners = self.acyclic(&none).partners();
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
        let found = self.acyclic(&avoided).partners();
        self.avoided = Some(avoided);
        Ok(found)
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

    /// Returns the route from the member of the key at `from` to the
    /// member of each key at `to` that it reaches, as [`Acyclic::routes`]
    /// finds it, taking no step in the set to avoid (1.32 of
    /// `docs/spec/rules.md`).
    pub(super) fn chains(&self, from: usize, to: &BTreeSet<usize>) -> BTreeMap<usize, Route<R>> {
        let none = Set::of_files([], []);
        let avoided = self.avoided.as_ref().unwrap_or(&none);
        self.acyclic(avoided).routes(from, to)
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
