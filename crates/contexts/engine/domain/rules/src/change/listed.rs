// SPDX-License-Identifier: MIT OR Apache-2.0
//! The breaches of a forbid, each counted by its identity and its certainty as the judgment finds it, and by its standing against every graph of the base, an owed one made new by a straight hop that no graph of the base holds, its proof built only where it is asked for (7.2, 7.6, 7.13, 7.14 and 7.17 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use graph::{Base, Certainty, Graph, Head, Hop, Unbound};

use super::aside::Aside;
use super::whole::{Handle, Split, Standing, Which};
use crate::breach::{Breach, Identity, Proof};
use crate::compare::{Across, Causes, Certainties, Read, State};
use crate::judge::{Counted, Straight, Tally, tallied};
use crate::rule::Rule;

/// One rule's breaches, counted.
pub(super) struct Listed<'a> {
    /// What the rule counts.
    pub(super) standing: Standing,
    /// The head's breaches, in the order of their fingerprints, each with
    /// its state.
    head: Vec<(Counted<Head>, State)>,
    /// The place among the rule's accepts of the first that takes on each
    /// breach of the head, in their order, where one does.
    accepted_by: Vec<Option<usize>>,
    /// The proof of each new breach of the head, in their order, that a
    /// straight hop makes new: that hop alone (7.17).
    straight: Vec<Option<Proof<Head>>>,
    /// The head's judgment of the rule, which proves a breach of it.
    proved: Box<Tally<'a, Head>>,
    /// The base's breaches that the head pays, each once, in the order of
    /// their fingerprints.
    paid: Vec<Identity>,
    /// How many breaches of the head each accept of the rule takes on, in
    /// the order of its accepts.
    pub(super) taken: Vec<usize>,
}

/// A breach of the head with its state, the place of the first accept
/// that takes it on, and the straight hop that makes it new.
type Stood = (Counted<Head>, State, Option<usize>, Option<Hop<Head>>);

/// Returns each breach of `tally` by its identity, with its certainty.
fn certainties<'t, R: graph::Role>(tally: &'t Tally<'_, R>) -> Certainties<'t> {
    tally
        .breaches
        .iter()
        .map(|breach| (&breach.identity, breach.certainty))
        .collect()
}

/// Returns the base's breaches that the head, whose breaches are
/// `on_head`, pays over each of `bases`, each a tally with how its graph
/// is paired with the head's: each identity once, certain where some graph
/// holds it as a certain breach (7.13).
fn paid<'j>(
    on_head: &Certainties<'_>,
    bases: &[(&'j Tally<'_, Base>, Across<'_>)],
) -> BTreeMap<&'j Identity, Certainty> {
    let mut paid: BTreeMap<&Identity, Certainty> = BTreeMap::new();
    for (tally, across) in bases {
        for breach in &tally.breaches {
            if across.pays(on_head, (&breach.identity, breach.certainty)) {
                let certainty = paid.entry(&breach.identity).or_insert(breach.certainty);
                *certainty = (*certainty).min(breach.certainty);
            }
        }
    }
    paid
}

impl<'a> Listed<'a> {
    /// Returns each of `rules` judged on `head` and on each graph of its
    /// base, paired with it as `across` says, each with its cut on each
    /// graph and its accepts as `asides`, at its own place, says, as a check
    /// counts them: no breach of a base proved, and none of the head but
    /// where it is asked for, the straight hops of an owed one read by
    /// `straight` on the head and by `causes` on each graph of the base.
    pub(super) fn all(
        head: &Graph<'a, Head>,
        across: &[Across<'_>],
        (rules, asides): (&[Rule], &[&Aside]),
        (straight, causes): (&mut Straight<'_>, &mut [Causes<'_>]),
    ) -> Vec<Result<Self, Unbound>> {
        if rules.is_empty() {
            return Vec::new();
        }
        let on_bases: Vec<Vec<Result<Tally<'_, Base>, Unbound>>> = across
            .iter()
            .enumerate()
            .map(|(at, across)| {
                let cuts: Vec<_> = asides.iter().map(|aside| aside.base(at)).collect();
                tallied(&across.aligned.base(), rules, &cuts)
            })
            .collect();
        let cuts: Vec<_> = asides.iter().map(|aside| aside.head.clone()).collect();
        tallied(head, rules, &cuts)
            .into_iter()
            .enumerate()
            .map(|(at, tally)| {
                let of_rule = on_bases.iter().map(|on_base| match on_base.get(at) {
                    Some(Ok(tally)) => Ok(tally),
                    Some(Err(unbound)) => Err(*unbound),
                    None => Err(Unbound),
                });
                let bases = of_rule.collect::<Result<Vec<_>, Unbound>>()?;
                let bases: Vec<_> = bases.into_iter().zip(across.iter().copied()).collect();
                let accepts = asides
                    .get(at)
                    .map_or(&[][..], |aside| aside.accepts.as_slice());
                let rule = rules.get(at).ok_or(Unbound)?;
                let read = (&mut *straight, &mut *causes);
                Ok(Self::of((rule, tally?), &bases, accepts, read))
            })
            .collect()
    }

    /// Returns the breaches of `tally`, `rule`'s on the head, against the
    /// rule's on each graph of `bases`, an owed one new where it has a
    /// straight hop that `straight` reads on the head and that each of
    /// `causes` reads as added on its graph of the base (7.17), and each that
    /// one of `accepts` takes on accepted: owed, and never new (16.6 of
    /// `docs/spec/rules.md`).
    fn of(
        (rule, mut tally): (&Rule, Tally<'a, Head>),
        bases: &[(&Tally<'_, Base>, Across<'_>)],
        accepts: &[crate::change::Accept],
        (straight, causes): (&mut Straight<'_>, &mut [Causes<'_>]),
    ) -> Self {
        let on_bases: Vec<Certainties<'_>> = bases
            .iter()
            .map(|(tallied, _)| certainties(tallied))
            .collect();
        let mut standing = Standing {
            verdict: tally.verdict,
            new: Split::default(),
            owed: Split::default(),
            paid: Split::default(),
            accepted: Split::default(),
        };
        let paid = paid(&certainties(&tally), bases);
        for certainty in paid.values() {
            standing.paid.add(*certainty, 1);
        }
        let mut paid: Vec<Identity> = paid.into_keys().cloned().collect();
        paid.sort_by(|one, other| one.fingerprint().cmp(&other.fingerprint()));
        let mut taken = vec![0; accepts.len()];
        let mut breaches = std::mem::take(&mut tally.breaches);
        let owed: Vec<bool> = breaches
            .iter()
            .map(|breach| {
                bases.iter().zip(&on_bases).any(|((_, across), on_base)| {
                    across.owes(on_base, (&breach.identity, breach.certainty))
                })
            })
            .collect();
        let added = added(rule, (&breaches, &owed), (straight, causes));
        let mut head: Vec<Stood> = breaches
            .drain(..)
            .zip(owed)
            .zip(added)
            .map(|((breach, owed), added)| {
                let mut by = None;
                let stood = if owed && added.is_none() {
                    State::Owed
                } else {
                    State::New
                };
                for (at, (count, accept)) in taken.iter_mut().zip(accepts).enumerate() {
                    if accept.applies(&breach.identity, stood) {
                        *count += 1;
                        by = by.or(Some(at));
                    }
                }
                let state = if by.is_some() { State::Accepted } else { stood };
                let added = added.filter(|_| state == State::New);
                (breach, state, by, added)
            })
            .collect();
        head.sort_by(|(one, ..), (other, ..)| {
            one.identity
                .fingerprint()
                .cmp(&other.identity.fingerprint())
        });
        let accepted_by: Vec<Option<usize>> = head.iter().map(|(_, _, by, _)| *by).collect();
        let straight: Vec<Option<Proof<Head>>> = head
            .iter()
            .map(|(.., added)| added.map(|hop| Straight::proof(rule, hop)))
            .collect();
        let head: Vec<(Counted<Head>, State)> = head
            .into_iter()
            .map(|(breach, state, ..)| (breach, state))
            .collect();
        for (breach, state) in &head {
            standing.of(*state).add(breach.certainty, 1);
            if *state == State::Accepted {
                standing.accepted.add(breach.certainty, 1);
            }
        }
        Self {
            standing,
            head,
            accepted_by,
            straight,
            proved: Box::new(tally),
            paid,
            taken,
        }
    }

    /// Returns the place, among the accepts of its rule, of the first that
    /// takes on `handle`'s breach, where it is accepted (16.6 of
    /// `docs/spec/rules.md`).
    pub(super) fn accept_of(&self, handle: Handle) -> Option<usize> {
        match (handle.state, handle.breach) {
            (State::Accepted, Which::At(place)) => self.accepted_by.get(place).copied().flatten(),
            _ => None,
        }
    }

    /// Returns the breach of the head at `place`, built with its proof:
    /// of one that a straight hop makes new, that hop alone (7.17).
    fn breach(&self, place: usize) -> Option<Breach<Head>> {
        let (breach, _) = self.head.get(place)?;
        let straight = self.straight.get(place).cloned().flatten();
        Some(Breach {
            identity: breach.identity.clone(),
            proof: straight.or_else(|| self.proved.proof(breach))?,
            certainty: breach.certainty,
        })
    }

    /// Returns each breach of `state`, with a handle of it, of the rule at
    /// `at`.
    fn handles(&self, at: usize, state: State) -> impl Iterator<Item = (&Counted<Head>, Handle)> {
        let each = self.head.iter().enumerate();
        each.filter(move |(_, (_, held))| *held == state)
            .map(move |(place, (breach, _))| {
                let handle = Handle {
                    rule: at,
                    breach: Which::At(place),
                    certainty: breach.certainty,
                    state,
                };
                (breach, handle)
            })
    }

    /// Returns the leads of `rule`, at `at` of its rule set, the new
    /// breaches that stand for all of its new ones, as [`led`] finds them
    /// against every one of `causes`: each new breach is built, the chains
    /// of one member from one search, and no other.
    pub(super) fn leads(
        &self,
        (at, rule): (usize, &Rule),
        causes: &mut [Causes<'_>],
    ) -> Vec<Handle> {
        let new: Vec<(&Counted<Head>, Handle)> = self.handles(at, State::New).collect();
        let straight = |handle: &Handle| match handle.breach {
            Which::At(place) => self.straight.get(place).and_then(Option::as_ref),
            Which::Pair(..) | Which::Members(..) => None,
        };
        let chained: Vec<&Counted<Head>> = new
            .iter()
            .filter(|(_, handle)| straight(handle).is_none())
            .map(|(breach, _)| *breach)
            .collect();
        let found = self.proved.chains(&chained);
        let mut found = found.iter();
        let new: Vec<(&Proof<Head>, Handle)> = new
            .iter()
            .filter_map(|(breach, handle)| {
                let proof = match straight(handle) {
                    Some(proof) => Some(proof),
                    None => found.next().and_then(Option::as_ref),
                };
                Some((proof.or(breach.built())?, *handle))
            })
            .collect();
        led(&new, rule, causes)
    }

    /// Returns the first `many` owed breaches, of the rule at `at`, those
    /// that an accept takes on among them, in the order of their
    /// fingerprints.
    pub(super) fn owed(&self, at: usize, many: usize) -> Vec<Handle> {
        let owed = self.handles(at, State::Owed);
        let mut owed: Vec<(usize, Handle)> = owed
            .chain(self.handles(at, State::Accepted))
            .map(|(_, handle)| (place(handle), handle))
            .collect();
        owed.sort_by_key(|(place, _)| *place);
        owed.into_iter()
            .take(many)
            .map(|(_, handle)| handle)
            .collect()
    }

    /// Returns the first `many` breaches of the base that the head pays.
    pub(super) fn paid(&self, many: usize) -> Vec<Identity> {
        self.paid.iter().take(many).cloned().collect()
    }

    /// Returns whether a straight hop alone makes `handle`'s breach new
    /// (7.17).
    pub(super) fn straight(&self, handle: Handle) -> bool {
        match (handle.state, handle.breach) {
            (State::New, Which::At(place)) => self.straight.get(place).is_some_and(Option::is_some),
            (
                State::New | State::Owed | State::Accepted,
                Which::At(_) | Which::Pair(..) | Which::Members(..),
            ) => false,
        }
    }

    /// Returns the breach of `handle`, built with its proof.
    pub(super) fn built(&self, handle: Handle) -> Option<Breach<Head>> {
        match handle.breach {
            Which::At(place) => self.breach(place),
            Which::Pair(_, _) | Which::Members(_, _) => None,
        }
    }
}

/// Returns, for each of `breaches`, `rule`'s on the head, that `owed` says
/// some graph of the base owes, the first of its straight hops that
/// `straight` reads on the head and that each of `causes` reads as added on
/// its graph of the base; none of another (7.17). The breaches are read
/// member by member, so that each member's edges are read once.
fn added(
    rule: &Rule,
    (breaches, owed): (&[Counted<Head>], &[bool]),
    (straight, causes): (&mut Straight<'_>, &mut [Causes<'_>]),
) -> Vec<Option<Hop<Head>>> {
    let mut added = vec![None; breaches.len()];
    let mut asked: Vec<usize> = (0..breaches.len())
        .filter(|at| owed.get(*at).copied().unwrap_or(false))
        .collect();
    if asked.is_empty() {
        return added;
    }
    let member = |at: &usize| {
        breaches.get(*at).map(|breach| match &breach.identity {
            Identity::Forbid { member, .. } => (Some(member), breach.certainty),
            Identity::Acyclic { .. } => (None, breach.certainty),
        })
    };
    asked.sort_by(|one, other| member(one).cmp(&member(other)));
    let (mut certain, mut possible): (Option<Vec<Read<'_>>>, Option<Vec<Read<'_>>>) = (None, None);
    for at in asked {
        let Some(breach) = breaches.get(at) else {
            continue;
        };
        let hops = straight.of(rule, (&breach.identity, breach.certainty));
        if hops.is_empty() {
            continue;
        }
        let slot = match breach.certainty {
            Certainty::Certain => &mut certain,
            Certainty::Possible => &mut possible,
        };
        let read = slot.get_or_insert_with(|| {
            causes
                .iter_mut()
                .map(|cause| cause.read(rule, breach.certainty))
                .collect()
        });
        let first = hops.into_iter().find(|hop| {
            causes
                .iter()
                .zip(read.iter())
                .all(|(cause, read)| cause.adds(read, hop))
        });
        if let Some(slot) = added.get_mut(at) {
            *slot = first;
        }
    }
    added
}

/// Returns the place of `handle`'s breach among those of its rule, in the
/// order of their fingerprints.
const fn place(handle: Handle) -> usize {
    match handle.breach {
        Which::At(place) | Which::Members(place, _) => place,
        Which::Pair(..) => 0,
    }
}

/// Returns the leads of `rule` among `new`, its new breaches each with its
/// handle, in the order of their fingerprints: the new breaches that stand
/// for all of them. Of the new breaches, the certain before the possible,
/// then the shorter proof before the longer, then by fingerprint, each
/// leads whose proof holds a hop that the head adds against every one of
/// `causes` and that no lead before it holds: so a breach whose own two
/// ends a hop that the change adds joins leads for it, and each hop that
/// the change adds on the chain of a new breach is in a lead. Where no new
/// breach holds such a hop, the first leads. They are given in the order of
/// their certainties and then their fingerprints.
pub(super) fn led(
    new: &[(&Proof<Head>, Handle)],
    rule: &Rule,
    causes: &mut [Causes<'_>],
) -> Vec<Handle> {
    if new.is_empty() {
        return Vec::new();
    }
    let mut read = |certainty| -> Vec<_> {
        causes
            .iter_mut()
            .map(|cause| cause.read(rule, certainty))
            .collect()
    };
    let reads = [read(Certainty::Certain), read(Certainty::Possible)];
    let adds = |certainty: Certainty, hop: &Hop<Head>| {
        let [certain, possible] = &reads;
        let read = match certainty {
            Certainty::Certain => certain,
            Certainty::Possible => possible,
        };
        causes
            .iter()
            .zip(read)
            .all(|(cause, read)| cause.adds(read, hop))
    };
    let mut new: Vec<(usize, &Proof<Head>, Handle)> = new
        .iter()
        .enumerate()
        .map(|(place, (proof, handle))| (place, *proof, *handle))
        .collect();
    new.sort_by_key(|(_, proof, handle)| (handle.certainty, proof.hops().count()));
    let mut held: Vec<Hop<Head>> = Vec::new();
    let mut leads: Vec<(usize, Handle)> = Vec::new();
    for (place, proof, handle) in &new {
        let mut hops = proof.hops();
        if hops.any(|hop| !held.contains(hop) && adds(handle.certainty, hop)) {
            let added = proof.hops().filter(|hop| adds(handle.certainty, hop));
            held.extend(added.copied());
            leads.push((*place, *handle));
        }
    }
    if leads.is_empty() {
        let first = new
            .iter()
            .min_by_key(|(place, _, handle)| (handle.certainty, *place));
        leads.extend(first.map(|(place, _, handle)| (*place, *handle)));
    }
    leads.sort_by_key(|(place, handle)| (handle.certainty, *place));
    leads.into_iter().map(|(_, handle)| handle).collect()
}
