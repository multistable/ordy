// SPDX-License-Identifier: MIT OR Apache-2.0
//! The breaches of a forbid, each counted by its identity and its certainty as the judgment finds it, and by its standing against every graph of the base, its proof built only where it is asked for (7.2, 7.6, 7.13 and 7.14 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use graph::{Base, Certainty, Graph, Head, Hop, Unbound};

use super::aside::Aside;
use super::whole::{Handle, Split, Standing, Which};
use crate::breach::{Breach, Identity, Proof};
use crate::compare::{Across, Causes, Certainties, State};
use crate::judge::{Counted, Tally, tallied};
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
    /// The head's judgment of the rule, which proves a breach of it.
    proved: Box<Tally<'a, Head>>,
    /// The base's breaches that the head pays, each once, in the order of
    /// their fingerprints.
    paid: Vec<Identity>,
    /// How many breaches of the head each accept of the rule takes on, in
    /// the order of its accepts.
    pub(super) taken: Vec<usize>,
}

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
    /// where it is asked for.
    pub(super) fn all(
        head: &Graph<'a, Head>,
        across: &[Across<'_>],
        rules: &[Rule],
        asides: &[&Aside],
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
                Ok(Self::of(tally?, &bases, accepts))
            })
            .collect()
    }

    /// Returns the breaches of `tally`, a rule's on the head, against the
    /// rule's on each graph of `bases`, each that one of `accepts` takes on
    /// accepted: owed, and never new (16.6 of `docs/spec/rules.md`).
    fn of(
        mut tally: Tally<'a, Head>,
        bases: &[(&Tally<'_, Base>, Across<'_>)],
        accepts: &[crate::change::Accept],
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
        let mut head: Vec<(Counted<Head>, State, Option<usize>)> =
            std::mem::take(&mut tally.breaches)
                .into_iter()
                .map(|breach| {
                    let owed = bases.iter().zip(&on_bases).any(|((_, across), on_base)| {
                        across.owes(on_base, (&breach.identity, breach.certainty))
                    });
                    let mut by = None;
                    let stood = if owed { State::Owed } else { State::New };
                    for (at, (count, accept)) in taken.iter_mut().zip(accepts).enumerate() {
                        if accept.applies(&breach.identity, stood) {
                            *count += 1;
                            by = by.or(Some(at));
                        }
                    }
                    let state = if by.is_some() { State::Accepted } else { stood };
                    (breach, state, by)
                })
                .collect();
        head.sort_by(|(one, ..), (other, ..)| {
            one.identity
                .fingerprint()
                .cmp(&other.identity.fingerprint())
        });
        let accepted_by: Vec<Option<usize>> = head.iter().map(|(.., by)| *by).collect();
        let head: Vec<(Counted<Head>, State)> = head
            .into_iter()
            .map(|(breach, state, _)| (breach, state))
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

    /// Returns whether the head's breaches hold that of `handle`, a handle
    /// of `other`, a judgment of the same rule.
    pub(super) fn finds(&self, other: &Self, handle: Handle) -> bool {
        let Which::At(place) = handle.breach else {
            return false;
        };
        let Some((breach, _)) = other.head.get(place) else {
            return false;
        };
        self.head
            .iter()
            .any(|(held, _)| held.identity == breach.identity)
    }

    /// Returns a handle of each new breach of the head, of the rule at
    /// `at`.
    pub(super) fn new_handles(&self, at: usize) -> Vec<Handle> {
        self.handles(at, State::New)
            .map(|(_, handle)| handle)
            .collect()
    }

    /// Returns `breach`, a breach of the head, built with its proof.
    fn breach(&self, breach: &Counted<Head>) -> Option<Breach<Head>> {
        Some(Breach {
            identity: breach.identity.clone(),
            proof: self.proved.proof(breach)?,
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
        let counted: Vec<&Counted<Head>> = new.iter().map(|(breach, _)| *breach).collect();
        let found = self.proved.chains(&counted);
        let new: Vec<(&Proof<Head>, Handle)> = new
            .iter()
            .zip(&found)
            .filter_map(|((breach, handle), found)| {
                Some((found.as_ref().or(breach.built())?, *handle))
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

    /// Returns the breach of `handle`, built with its proof.
    pub(super) fn built(&self, handle: Handle) -> Option<Breach<Head>> {
        match handle.breach {
            Which::At(place) => self.breach(&self.head.get(place)?.0),
            Which::Pair(_, _) | Which::Members(_, _) | Which::Hidden(_) => None,
        }
    }
}

/// Returns the place of `handle`'s breach among those of its rule, in the
/// order of their fingerprints.
const fn place(handle: Handle) -> usize {
    match handle.breach {
        Which::At(place) | Which::Members(place, _) => place,
        Which::Pair(..) | Which::Hidden(_) => 0,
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
