// SPDX-License-Identifier: MIT OR Apache-2.0
//! The breaches of an acyclic rule held as the members that each member reaches and is reached by, on each reading of the head and of each graph of its base: one at the grain of units, or with a set to avoid at either grain. Two members are a breach exactly where each is in the other's set (1.6 and 1.32 of `docs/spec/rules.md`), so new, owed and paid are counted by the arithmetic of those sets, each member keyed as the head names it (7.12 and 13.1 there), and a pair is built only where it is named or asked for (7.2, 7.6, 7.13 and 7.14 there).
//!
//! Members that reach each other are no components here: a unit's files may
//! stand in several components, and a route may not step through a set to
//! avoid, so one member may pair with two that do not pair with each other.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Alignment, Base, Certainty, Cut, Head, Hop, Unbound, Witness};

use super::aside::Accept;
use super::groups::{Cutting, Walked};
use super::paid::{Paid, first_paid, one_to_one, paid, paid_by_name};
use super::rows::Rows;
use super::sides::{Pairs, Side, paired};
use super::whole::{Handle, Split, Standing, Which};
use crate::breach::{Breach, Identity, Member, Proof};
use crate::compare::{Causes, State};
use crate::judge::{Held, Reading};
use crate::rule::{Form, Grain, Rule};
use crate::verdict::Verdict;

/// Returns whether `rule` is held as the sets of its members: an acyclic
/// rule at the grain of units, or with a set to avoid.
pub(super) fn mutual(rule: &Rule) -> bool {
    matches!(
        &rule.form,
        Form::Acyclic { subject, avoiding } if subject.grain == Grain::Units || avoiding.is_some()
    )
}

/// Returns the key of `held`, a member of a graph of the base paired with
/// the head as `aligned` says: a unit's name, or the path of the head's file
/// paired with a member file, or, where none is, its own path, at which the
/// head holds no file, since a file of each at one path is paired (7.11,
/// 7.12).
fn key(aligned: &Alignment<'_, '_>, held: &Held<Base>) -> String {
    match &held.member {
        Member::Unit(name) => name.clone(),
        Member::File(path) => {
            let paired = held.files.first().and_then(|file| aligned.head_file(*file));
            let graph = aligned.head();
            let named = paired.and_then(|file| graph.path(file));
            named.map_or_else(|| path.clone(), str::to_owned)
        }
    }
}

/// An acyclic rule held as the sets of its members, judged on a head and on
/// each graph of its base, its pairs held by the places of their keys.
pub(super) struct Mutual<'a> {
    /// What the rule counts.
    pub(super) standing: Standing,
    /// The keys of the members of every graph and reading, in their order.
    keys: Vec<String>,
    /// The head's strict reading.
    strict: Side<'a, Head>,
    /// The head's lenient reading.
    lenient: Side<'a, Head>,
    /// The head's pairs.
    head: Pairs,
    /// The pairs that some graph of the base holds.
    base: Pairs,
    /// What each graph of the base pays.
    paid: Vec<Paid>,
    /// The pairs of the head that an accept takes on (16.6 of
    /// `docs/spec/rules.md`).
    accepted: Pairs,
    /// The place among the rule's accepts of the first that takes on each
    /// pair that an accept takes on, the first by its key first.
    accepted_by: BTreeMap<(usize, usize), usize>,
}

impl<'a> Mutual<'a> {
    /// Returns `rule` judged on `head` and on each of `bases`, the graphs
    /// of its base, each paired with the head as `aligned` says at its
    /// place.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] where its subject or its set to avoid names the
    /// member in hand.
    pub(super) fn of(
        rule: &Rule,
        (head, bases): (&mut Walked<'a, Head>, &mut [Walked<'_, Base>]),
        aligned: &[Alignment<'_, '_>],
        cuts: (Cutting<'_, Head>, &[Cutting<'_, Base>]),
    ) -> Result<Self, Unbound> {
        let named = |held: &Held<Head>| held.member.name().to_owned();
        let none = Cut::of([]);
        let cut = (rule, cuts.0.map_or(&none, |(_, cut)| cut));
        let mut strict = Side::asked(&mut head.asked, cut, Reading::Strict, named)?;
        let mut lenient = Side::asked(&mut head.asked, cut, Reading::Lenient, named)?;
        let nothing = Cut::of([]);
        let mut on_bases: Vec<(Side<'_, Base>, Side<'_, Base>)> = bases
            .iter_mut()
            .zip(aligned)
            .enumerate()
            .map(|(at, (base, aligned))| {
                let keyed = |held: &Held<Base>| key(aligned, held);
                let there = cuts.1.get(at).copied().flatten();
                let cut = (rule, there.map_or(&nothing, |(_, cut)| cut));
                let strict = Side::asked(&mut base.asked, cut, Reading::Strict, keyed)?;
                let lenient = Side::asked(&mut base.asked, cut, Reading::Lenient, keyed)?;
                Ok((strict, lenient))
            })
            .collect::<Result<_, Unbound>>()?;
        let mut keys: Vec<String> = strict.keys().chain(lenient.keys()).cloned().collect();
        for (one, other) in &on_bases {
            keys.extend(one.keys().chain(other.keys()).cloned());
        }
        keys.sort_unstable();
        keys.dedup();
        strict.place(&keys);
        lenient.place(&keys);
        for (one, other) in &mut on_bases {
            one.place(&keys);
            other.place(&keys);
        }
        let on_head = paired(&mut head.asked, rule, (&mut strict, &mut lenient))?;
        let pairs: Vec<Pairs> = bases
            .iter_mut()
            .zip(&mut on_bases)
            .map(|(base, (one, other))| paired(&mut base.asked, rule, (one, other)))
            .collect::<Result<_, Unbound>>()?;
        let base = held(&pairs, keys.len());
        let paid = pairs
            .iter()
            .zip(&on_bases)
            .map(|(pairs, sides)| paid(pairs, &on_head, sides, keys.len()))
            .collect();
        let width = keys.len();
        let mut judged = Self {
            standing: Standing {
                verdict: if !on_head.certain.is_empty() {
                    Verdict::Broken
                } else if !on_head.any.is_empty() {
                    Verdict::PossiblyBroken
                } else {
                    Verdict::Kept
                },
                new: Split::default(),
                owed: Split::default(),
                paid: Split::default(),
                accepted: Split::default(),
            },
            keys,
            strict,
            lenient,
            head: on_head,
            base,
            paid,
            accepted: Pairs {
                any: Rows::new(width),
                certain: Rows::new(width),
            },
            accepted_by: BTreeMap::new(),
        };
        judged.count();
        Ok(judged)
    }

    /// Counts the pairs of each standing.
    fn count(&mut self) {
        let mut standing = self.standing;
        for state in [State::New, State::Owed, State::Accepted] {
            let (certain, possible) = self.stood(state);
            let split = Split {
                certain: certain.pairs(),
                possible: possible.pairs(),
            };
            match state {
                State::New => standing.new = split,
                State::Owed => standing.owed = split,
                State::Accepted => {
                    standing.owed.add(Certainty::Certain, split.certain);
                    standing.owed.add(Certainty::Possible, split.possible);
                    standing.accepted = split;
                }
            }
        }
        standing.paid = self.paid_split();
        self.standing = standing;
    }

    /// Returns how many breaches of the base the head pays, each identity
    /// once, as certain where some graph of the base pays it as certain
    /// (7.6, 7.13). Where, across every graph of the base, each key is named
    /// by one name and each name stands at one key, a pair of keys is one
    /// identity, and the rows of every graph are joined a word at a time;
    /// otherwise two graphs may name one pair of keys by two identities, as
    /// a file that one moves and the other holds at its new path is, or one
    /// identity by two pairs of keys, as a file that one moves and the other
    /// keeps where it holds a file at the move's new path too, and each pair
    /// is named by the graph that pays it.
    fn paid_split(&self) -> Split {
        if !one_to_one(&self.paid, self.keys.len()) {
            return paid_by_name(&self.paid, self.keys.len());
        }
        let names = self.keys.len();
        let mut certain = Rows::new(names);
        let mut possible = Rows::new(names);
        for paid in &self.paid {
            certain = certain.with(&paid.certain, |one, other| one | other);
            possible = possible.with(&paid.possible, |one, other| one | other);
        }
        let possible = possible.with(&certain, |one, other| one & !other);
        Split {
            certain: certain.pairs(),
            possible: possible.pairs(),
        }
    }

    /// Returns the head's pairs of `state`, the certain ones and the
    /// possible ones: a certain one is owed where some graph of the base
    /// holds it as certain, and a possible one where some graph holds it at
    /// all (7.2, 7.13).
    fn stood(&self, state: State) -> (Rows, Rows) {
        let (head, base, accepted) = (&self.head, &self.base, &self.accepted);
        let certain = head.certain.with(&accepted.any, |one, other| one & !other);
        let possible = head.any.with(&head.certain, |any, certain| any & !certain);
        let possible = possible.with(&accepted.any, |one, other| one & !other);
        match state {
            State::New => (
                certain.with(&base.certain, |one, other| one & !other),
                possible.with(&base.any, |one, other| one & !other),
            ),
            State::Owed => (
                certain.with(&base.certain, |one, other| one & other),
                possible.with(&base.any, |one, other| one & other),
            ),
            State::Accepted => (
                accepted.certain.with(&accepted.certain, |one, _| one),
                accepted
                    .any
                    .with(&accepted.certain, |any, certain| any & !certain),
            ),
        }
    }

    /// Takes on the pairs of the head that each of `accepts` names, listing
    /// those pairs alone, each moved from the new or the owed breaches to
    /// the owed and accepted ones; returns how many each takes on (16.5,
    /// 16.6 of `docs/spec/rules.md`).
    pub(super) fn accept(&mut self, accepts: &[Accept]) -> Vec<usize> {
        let place = |name: &String| self.keys.binary_search(name).ok();
        let mut taken = vec![0; accepts.len()];
        for (by, (count, accept)) in taken.iter_mut().zip(accepts).enumerate() {
            let members: Vec<usize> = accept.members.iter().filter_map(place).collect();
            let seconds: Vec<usize> = accept.seconds.iter().filter_map(place).collect();
            let pairs = members.iter().flat_map(|one| {
                let others = seconds.iter().filter(move |other| *other != one);
                others.map(move |other| ((*one).min(*other), (*one).max(*other)))
            });
            let pairs: BTreeSet<(usize, usize)> = pairs.collect();
            for (one, other) in pairs {
                if !self.head.any.holds(one, other) {
                    continue;
                }
                let certain = self.head.certain.holds(one, other);
                let owed = if certain {
                    self.base.certain.holds(one, other)
                } else {
                    self.base.any.holds(one, other)
                };
                if accept.standing && !owed {
                    continue;
                }
                *count += 1;
                self.accepted_by.entry((one, other)).or_insert(by);
                for (at, then) in [(one, other), (other, one)] {
                    self.accepted.any.set(at, then);
                    if certain {
                        self.accepted.certain.set(at, then);
                    }
                }
            }
        }
        self.count();
        taken
    }

    /// Returns each pair of the head of `state`, in the order of their
    /// fingerprints, as a handle of the rule at `at`, a row of names at a
    /// time as they are asked for.
    fn handles(&self, at: usize, state: State) -> impl Iterator<Item = Handle> + use<> {
        let (certain, possible) = self.stood(state);
        let either = certain.with(&possible, |one, other| one | other);
        (0..self.keys.len()).flat_map(move |first| {
            let later = either.ones(first).filter(|second| *second > first);
            let row: Vec<(usize, Certainty)> = later
                .map(|second| {
                    let surely = if certain.holds(first, second) {
                        Certainty::Certain
                    } else {
                        Certainty::Possible
                    };
                    (second, surely)
                })
                .collect();
            row.into_iter().map(move |(second, certainty)| Handle {
                rule: at,
                breach: Which::Members(first, second),
                certainty,
                state,
            })
        })
    }

    /// Returns the leads of `rule`, at `at` of its rule set, as an acyclic
    /// rule's are found: each new breach whose two members an import that
    /// the head adds against every one of `causes` joins, from a file of one
    /// to a file of the other, on the reading that finds the breach; or,
    /// where none is, the first new breach, a certain one before a possible
    /// one. None is built.
    pub(super) fn leads(
        &self,
        (at, rule): (usize, &Rule),
        causes: &mut [Causes<'_>],
    ) -> Vec<Handle> {
        if self.standing.new.total() == 0 {
            return Vec::new();
        }
        let (certain, possible) = self.stood(State::New);
        let mut leads: Vec<Handle> = Vec::new();
        for (certainty, new) in [
            (Certainty::Certain, &certain),
            (Certainty::Possible, &possible),
        ] {
            if new.is_empty() {
                continue;
            }
            let read: Vec<_> = causes
                .iter_mut()
                .map(|cause| cause.read(rule, certainty))
                .collect();
            let added = |edge| {
                let mut each = causes.iter().zip(&read);
                each.all(|(cause, read)| cause.adds(read, &Hop::File(edge)))
            };
            let joined = self.side(certainty).joined(new, added);
            leads.extend(joined.into_iter().map(|(first, second)| Handle {
                rule: at,
                breach: Which::Members(first, second),
                certainty,
                state: State::New,
            }));
        }
        if leads.is_empty() {
            let first = if self.standing.new.certain > 0 {
                Certainty::Certain
            } else {
                Certainty::Possible
            };
            let mut new = self.handles(at, State::New);
            leads.extend(new.find(|handle| handle.certainty == first));
        }
        leads
    }

    /// Returns the place, among the accepts of its rule, of the first that
    /// takes on `handle`'s breach, where it is accepted.
    pub(super) fn accept_of(&self, handle: Handle) -> Option<usize> {
        match (handle.state, handle.breach) {
            (State::Accepted, Which::Members(first, second)) => {
                self.accepted_by.get(&(first, second)).copied()
            }
            _ => None,
        }
    }

    /// Returns whether the head holds the breach of `handle`, a handle of
    /// a judgment of the same rule on the same graphs, whose keys are this
    /// one's: its members are read with no cut.
    pub(super) fn finds(&self, handle: Handle) -> bool {
        let Which::Members(first, second) = handle.breach else {
            return false;
        };
        self.head.any.holds(first, second)
    }

    /// Returns a handle of each new breach of the head, of the rule at
    /// `at`.
    pub(super) fn new_handles(&self, at: usize) -> Vec<Handle> {
        self.handles(at, State::New).collect()
    }

    /// Returns the first `many` owed breaches, of the rule at `at`, those
    /// that an accept takes on among them, in the order of their keys.
    pub(super) fn owed(&self, at: usize, many: usize) -> Vec<Handle> {
        let owed = self.handles(at, State::Owed).take(many);
        let mut owed: Vec<Handle> = owed
            .chain(self.handles(at, State::Accepted).take(many))
            .collect();
        owed.sort_by_key(|handle| match handle.breach {
            Which::Members(first, second) => (first, second),
            Which::Pair(..) | Which::At(_) | Which::Hidden(_) => (0, 0),
        });
        owed.truncate(many);
        owed
    }

    /// Returns the first `many` breaches of the base that the head pays, of
    /// the rule `id`, in the order of their fingerprints, each named by its
    /// members on the graph of the base that pays it, and each once.
    pub(super) fn paid(&self, id: &str, many: usize) -> Vec<Identity> {
        let mut paid: Vec<Identity> = Vec::new();
        for on_base in &self.paid {
            paid.extend(first_paid(id, on_base, many));
        }
        paid.sort_by(|one, other| one.fingerprint().cmp(&other.fingerprint()));
        paid.dedup();
        paid.truncate(many);
        paid
    }

    /// Returns the breach of `handle`, of `rule`, proved on the head.
    pub(super) fn built(&self, rule: &Rule, handle: Handle) -> Option<Breach<Head>> {
        self.proved(&rule.id, &[handle]).pop().flatten()
    }

    /// Returns the breach of each of `handles`, of the rule `id`, proved on
    /// the head's reading of its certainty: the chain there and the chain
    /// back, by one search from each member for every member that it is
    /// asked with (3.1 and 3.2 of `docs/spec/rules.md`).
    fn proved(&self, id: &str, handles: &[Handle]) -> Vec<Option<Breach<Head>>> {
        let mut wanted: BTreeMap<(Certainty, usize), BTreeSet<usize>> = BTreeMap::new();
        for handle in handles {
            if let Which::Members(first, second) = handle.breach {
                let certainty = handle.certainty;
                wanted.entry((certainty, first)).or_default().insert(second);
                wanted.entry((certainty, second)).or_default().insert(first);
            }
        }
        let chains: BTreeMap<(Certainty, usize), BTreeMap<usize, Witness<Head>>> = wanted
            .into_iter()
            .map(|((certainty, from), to)| {
                ((certainty, from), self.side(certainty).chains(from, &to))
            })
            .collect();
        let proved = |handle: &Handle| {
            let Which::Members(first, second) = handle.breach else {
                return None;
            };
            let certainty = handle.certainty;
            let there = chains.get(&(certainty, first))?.get(&second)?;
            let back = chains.get(&(certainty, second))?.get(&first)?;
            let side = self.side(certainty);
            Some(Breach {
                identity: Identity::Acyclic {
                    rule: id.to_owned(),
                    first: side.held(first)?.member.clone(),
                    second: side.held(second)?.member.clone(),
                },
                proof: Proof::Cycle {
                    there: there.clone(),
                    back: back.clone(),
                },
                certainty,
            })
        };
        handles.iter().map(proved).collect()
    }

    /// Returns the head's reading on which a breach of `certainty` is
    /// found: the lenient one for a certain breach, the strict one for a
    /// possible one (3.2).
    const fn side(&self, certainty: Certainty) -> &Side<'a, Head> {
        match certainty {
            Certainty::Certain => &self.lenient,
            Certainty::Possible => &self.strict,
        }
    }
}

/// Returns the pairs that some graph of the base holds, of `bases`' pairs,
/// over `names` keys: a certain one where some graph holds it as certain,
/// and any where some graph holds it at all (7.2, 7.13).
fn held(bases: &[Pairs], names: usize) -> Pairs {
    let mut held = Pairs {
        any: Rows::new(names),
        certain: Rows::new(names),
    };
    for base in bases {
        held.any = held.any.with(&base.any, |one, other| one | other);
        held.certain = held.certain.with(&base.certain, |one, other| one | other);
    }
    held
}
