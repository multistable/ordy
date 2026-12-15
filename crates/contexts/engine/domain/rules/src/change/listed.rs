// SPDX-License-Identifier: MIT OR Apache-2.0
//! The breaches of a forbid, and of an acyclic rule at the grain of files with a set to avoid, each listed as the judgment finds it, and counted by their standing against every graph of the base (7.2, 7.6 and 7.13 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use graph::{Base, Certainty, Graph, Head, Hop, Unbound};

use super::whole::{Handle, Split, Standing, Which};
use crate::breach::{Breach, Identity};
use crate::compare::{Across, Causes, Certainties, State, certainties};
use crate::judge::judge_all;
use crate::rule::Rule;
use crate::verdict::Judgment;

/// One rule's breaches, listed.
pub(super) struct Listed {
    /// What the rule counts.
    pub(super) standing: Standing,
    /// The head's breaches, in the order of their fingerprints, each with
    /// its state.
    head: Vec<(Breach<Head>, State)>,
    /// The base's breaches that the head pays, each once, in the order of
    /// their fingerprints.
    paid: Vec<Identity>,
}

/// Returns the base's breaches that the head, whose breaches are
/// `on_head`, pays over each of `bases`, each a judgment with how its
/// graph is paired with the head's: each identity once, certain where some
/// graph holds it as a certain breach (7.13).
fn paid<'j>(
    on_head: &Certainties<'_>,
    bases: &[(&'j Judgment<Base>, Across<'_>)],
) -> BTreeMap<&'j Identity, Certainty> {
    let mut paid: BTreeMap<&Identity, Certainty> = BTreeMap::new();
    for (judgment, across) in bases {
        for breach in &judgment.breaches {
            if across.pays(on_head, breach) {
                let certainty = paid.entry(&breach.identity).or_insert(breach.certainty);
                *certainty = (*certainty).min(breach.certainty);
            }
        }
    }
    paid
}

impl Listed {
    /// Returns each of `rules` judged on `head` and on each graph of its
    /// base, paired with it as `across` says.
    pub(super) fn all(
        head: &Graph<'_, Head>,
        across: &[Across<'_>],
        rules: &[Rule],
    ) -> Vec<Result<Self, Unbound>> {
        if rules.is_empty() {
            return Vec::new();
        }
        let on_bases: Vec<Vec<Result<Judgment<Base>, Unbound>>> = across
            .iter()
            .map(|across| judge_all(&across.aligned.base(), rules))
            .collect();
        judge_all(head, rules)
            .into_iter()
            .enumerate()
            .map(|(at, judgment)| {
                let of_rule = on_bases.iter().map(|on_base| {
                    let judged = on_base.get(at).unwrap_or(&Err(Unbound));
                    judged.as_ref().map_err(|unbound| *unbound)
                });
                let bases = of_rule.collect::<Result<Vec<_>, Unbound>>()?;
                let bases: Vec<_> = bases.into_iter().zip(across.iter().copied()).collect();
                Ok(Self::of(judgment?, &bases))
            })
            .collect()
    }

    /// Returns the breaches of `judgment`, a rule's on the head, against
    /// the rule's on each graph of `bases`.
    fn of(judgment: Judgment<Head>, bases: &[(&Judgment<Base>, Across<'_>)]) -> Self {
        let on_bases: Vec<Certainties<'_>> = bases
            .iter()
            .map(|(judged, _)| certainties(judged))
            .collect();
        let mut standing = Standing {
            verdict: judgment.verdict,
            new: Split::default(),
            owed: Split::default(),
            paid: Split::default(),
        };
        let paid = paid(&certainties(&judgment), bases);
        for certainty in paid.values() {
            standing.paid.add(*certainty, 1);
        }
        let mut paid: Vec<Identity> = paid.into_keys().cloned().collect();
        paid.sort_by(|one, other| one.fingerprint().cmp(&other.fingerprint()));
        let mut head: Vec<(Breach<Head>, State)> = judgment
            .breaches
            .into_iter()
            .map(|breach| {
                let mut pairs = bases.iter().zip(&on_bases);
                let owed = pairs.any(|((_, across), on_base)| across.owes(on_base, &breach));
                (breach, if owed { State::Owed } else { State::New })
            })
            .collect();
        head.sort_by(|(one, _), (other, _)| {
            one.identity
                .fingerprint()
                .cmp(&other.identity.fingerprint())
        });
        for (breach, state) in &head {
            standing.of(*state).add(breach.certainty, 1);
        }
        Self {
            standing,
            head,
            paid,
        }
    }

    /// Returns each breach of `state`, with a handle of it, of the rule at
    /// `at`.
    fn handles(&self, at: usize, state: State) -> impl Iterator<Item = (&Breach<Head>, Handle)> {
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
    /// against every one of `causes`.
    pub(super) fn leads(
        &self,
        (at, rule): (usize, &Rule),
        causes: &mut [Causes<'_>],
    ) -> Vec<Handle> {
        let new: Vec<(&Breach<Head>, Handle)> = self.handles(at, State::New).collect();
        led(&new, rule, causes)
    }

    /// Returns the first `many` owed breaches, of the rule at `at`.
    pub(super) fn owed(&self, at: usize, many: usize) -> Vec<Handle> {
        let owed = self.handles(at, State::Owed).take(many);
        owed.map(|(_, handle)| handle).collect()
    }

    /// Returns the first `many` breaches of the base that the head pays.
    pub(super) fn paid(&self, many: usize) -> Vec<Identity> {
        self.paid.iter().take(many).cloned().collect()
    }

    /// Returns the breach of `handle`.
    pub(super) fn built(&self, handle: Handle) -> Option<Breach<Head>> {
        match handle.breach {
            Which::At(place) => self.head.get(place).map(|(breach, _)| breach.clone()),
            Which::Pair(_, _) | Which::Members(_, _) => None,
        }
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
    new: &[(&Breach<Head>, Handle)],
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
    let adds = |breach: &Breach<Head>, hop: &Hop<Head>| {
        let [certain, possible] = &reads;
        let read = match breach.certainty {
            Certainty::Certain => certain,
            Certainty::Possible => possible,
        };
        causes
            .iter()
            .zip(read)
            .all(|(cause, read)| cause.adds(read, hop))
    };
    let mut new: Vec<(usize, &Breach<Head>, Handle)> = new
        .iter()
        .enumerate()
        .map(|(place, (breach, handle))| (place, *breach, *handle))
        .collect();
    new.sort_by_key(|(_, breach, _)| (breach.certainty, breach.proof.hops().count()));
    let mut held: Vec<Hop<Head>> = Vec::new();
    let mut leads: Vec<(usize, Handle)> = Vec::new();
    for (place, breach, handle) in &new {
        let mut hops = breach.proof.hops();
        if hops.any(|hop| !held.contains(hop) && adds(breach, hop)) {
            let added = breach.proof.hops().filter(|hop| adds(breach, hop));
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
