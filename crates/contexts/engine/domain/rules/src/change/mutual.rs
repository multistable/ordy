// SPDX-License-Identifier: MIT OR Apache-2.0
//! The breaches of an acyclic rule held as the members that each member reaches and is reached by, on each reading of the head and of each graph of its base: one at the grain of units, or with a set to avoid at either grain. Two members are a breach exactly where each is in the other's set (1.6 and 1.32 of `docs/spec/rules.md`), so new, owed and paid are counted by the arithmetic of those sets, each member keyed as the head names it (7.12 and 13.1 there), and a pair is built only where it is named or asked for (7.2, 7.6, 7.13 and 7.14 there).
//!
//! Members that reach each other are no components here: a unit's files may
//! stand in several components, and a route may not step through a set to
//! avoid, so one member may pair with two that do not pair with each other.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Alignment, Base, Certainty, Head, Hop, Unbound, Witness};

use super::groups::Walked;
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

/// What one graph of the base pays: the pairs that the head pays, the
/// certain ones and the possible ones, and the member of each key there,
/// by which a paid breach is named (7.6).
struct Paid {
    /// The pairs paid as certain.
    certain: Rows,
    /// The pairs paid as possible.
    possible: Rows,
    /// The member of each key on the graph of the base.
    named: Vec<Option<Member>>,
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
        head: &mut Walked<'a, Head>,
        bases: &mut [Walked<'_, Base>],
        aligned: &[Alignment<'_, '_>],
    ) -> Result<Self, Unbound> {
        let named = |held: &Held<Head>| held.member.name().to_owned();
        let mut strict = Side::asked(&mut head.asked, rule, Reading::Strict, named)?;
        let mut lenient = Side::asked(&mut head.asked, rule, Reading::Lenient, named)?;
        let mut on_bases: Vec<(Side<'_, Base>, Side<'_, Base>)> = bases
            .iter_mut()
            .zip(aligned)
            .map(|(base, aligned)| {
                let keyed = |held: &Held<Base>| key(aligned, held);
                let strict = Side::asked(&mut base.asked, rule, Reading::Strict, keyed)?;
                let lenient = Side::asked(&mut base.asked, rule, Reading::Lenient, keyed)?;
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
            },
            keys,
            strict,
            lenient,
            head: on_head,
            base,
            paid,
        };
        judged.count();
        Ok(judged)
    }

    /// Counts the pairs of each standing.
    fn count(&mut self) {
        let mut standing = self.standing;
        for state in [State::New, State::Owed] {
            let (certain, possible) = self.stood(state);
            *standing.of(state) = Split {
                certain: certain.pairs(),
                possible: possible.pairs(),
            };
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
        let (head, base) = (&self.head, &self.base);
        let possible = head.any.with(&head.certain, |any, certain| any & !certain);
        match state {
            State::New => (
                head.certain.with(&base.certain, |one, other| one & !other),
                possible.with(&base.any, |one, other| one & !other),
            ),
            State::Owed => (
                head.certain.with(&base.certain, |one, other| one & other),
                possible.with(&base.any, |one, other| one & other),
            ),
        }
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

    /// Returns the first `many` owed breaches, of the rule at `at`.
    pub(super) fn owed(&self, at: usize, many: usize) -> Vec<Handle> {
        self.handles(at, State::Owed).take(many).collect()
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

/// Returns what one graph of the base pays, whose pairs are `pairs` and
/// whose two readings are `sides`, against `head`'s pairs, over `keys`
/// keys: a certain pair where the head holds no certain pair of its keys,
/// and a possible one where it holds none (7.6).
fn paid(
    pairs: &Pairs,
    head: &Pairs,
    (strict, lenient): &(Side<'_, Base>, Side<'_, Base>),
    keys: usize,
) -> Paid {
    let member = |key: usize| strict.held(key).or_else(|| lenient.held(key));
    let named = (0..keys).map(|key| member(key).map(|one| one.member.clone()));
    let possible = pairs
        .any
        .with(&pairs.certain, |any, certain| any & !certain);
    Paid {
        certain: pairs.certain.with(&head.certain, |one, other| one & !other),
        possible: possible.with(&head.any, |one, other| one & !other),
        named: named.collect(),
    }
}

/// Returns whether, across the graphs of the base whose pays are `paid`,
/// over `keys` keys, each key is named by one name and each name stands at
/// one key, so that a pair of keys is one identity on every graph.
fn one_to_one(paid: &[Paid], keys: usize) -> bool {
    let mut names: Vec<Option<&str>> = vec![None; keys];
    let mut places: BTreeMap<&str, usize> = BTreeMap::new();
    for on_base in paid {
        let members = on_base.named.iter().enumerate();
        for (key, member) in members.filter_map(|(key, member)| Some((key, member.as_ref()?))) {
            let name = member.name();
            let Some(held) = names.get_mut(key) else {
                return false;
            };
            if held.is_some_and(|held| held != name) || *places.entry(name).or_insert(key) != key {
                return false;
            }
            *held = Some(name);
        }
    }
    true
}

/// Returns how many breaches the graphs of the base whose pays are `paid`,
/// over `keys` keys, pay: each pair named by the members of the graph that
/// pays it, each name once, as certain where some graph pays it as certain.
fn paid_by_name(paid: &[Paid], keys: usize) -> Split {
    let mut identities: BTreeMap<(&str, &str), Certainty> = BTreeMap::new();
    for on_base in paid {
        let name = |key: usize| on_base.named.get(key)?.as_ref().map(Member::name);
        for (rows, certainty) in [
            (&on_base.certain, Certainty::Certain),
            (&on_base.possible, Certainty::Possible),
        ] {
            for first in 0..keys {
                for second in rows.ones(first).filter(|second| *second > first) {
                    let (Some(one), Some(other)) = (name(first), name(second)) else {
                        continue;
                    };
                    let identity = (one.min(other), one.max(other));
                    let surely = identities.entry(identity).or_insert(certainty);
                    *surely = (*surely).min(certainty);
                }
            }
        }
    }
    let mut split = Split::default();
    for certainty in identities.into_values() {
        split.add(certainty, 1);
    }
    split
}

/// Returns the first `many` breaches that `paid`, of one graph of the base,
/// pays of the rule `id`, in the order of their fingerprints there: its
/// members are taken in the order of their names, and of each the partners
/// whose names come after its own, in that order, so that no more rows are
/// read than the breaches named need.
fn first_paid(id: &str, paid: &Paid, many: usize) -> Vec<Identity> {
    let either = paid.certain.with(&paid.possible, |one, other| one | other);
    let mut order: Vec<(&str, usize)> = paid
        .named
        .iter()
        .enumerate()
        .filter_map(|(key, member)| Some((member.as_ref()?.name(), key)))
        .collect();
    order.sort_unstable();
    let mut found: Vec<Identity> = Vec::new();
    for (name, key) in order {
        let (Some(first), true) = (
            paid.named.get(key).and_then(Option::as_ref),
            found.len() < many,
        ) else {
            break;
        };
        let mut later: Vec<&Member> = either
            .ones(key)
            .filter_map(|other| paid.named.get(other)?.as_ref())
            .filter(|other| other.name() > name)
            .collect();
        later.sort_unstable_by(|one, other| one.name().cmp(other.name()));
        let left = many.saturating_sub(found.len());
        found.extend(
            later
                .into_iter()
                .take(left)
                .map(|second| Identity::Acyclic {
                    rule: id.to_owned(),
                    first: first.clone(),
                    second: second.clone(),
                }),
        );
    }
    found
}
