// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leads of a forbid's new breaches, those that stand for all of them, each read as the rule that makes it new reads it, the forbid or its rule by imports (7.17 of `docs/spec/rules.md`).

use graph::{Certainty, Head, Hop};

use super::Listed;
use crate::breach::Proof;
use crate::change::whole::{Handle, Which};
use crate::compare::{Causes, State};
use crate::judge::Counted;
use crate::rule::Rule;

impl Listed<'_> {
    /// Returns the leads of `rule`, at `at` of its rule set, the new
    /// breaches that stand for all of its new ones, as [`led`] finds them
    /// against every one of `causes`, each read as the rule that makes it
    /// new reads it, the rule or its rule by imports: each new breach is
    /// built, the chains of one member from one search, and no other.
    pub(in crate::change) fn leads(
        &self,
        (at, rule): (usize, &Rule),
        causes: &mut [Causes<'_>],
    ) -> Vec<Handle> {
        let new: Vec<(&Counted<Head>, Handle)> = self.handles(at, State::New).collect();
        let proved = self.proved(&new);
        let new: Vec<(&Proof<Head>, Handle, bool)> = new
            .iter()
            .zip(&proved)
            .filter_map(|((_, handle), proof)| {
                let imported = self.by_imports(*handle).is_some();
                Some((proof.as_ref()?, *handle, imported))
            })
            .collect();
        let by_imports = self.imports.as_deref().map(|(rule, _)| rule);
        led(&new, (rule, by_imports), causes)
    }

    /// Returns the proof of each of `new`, new breaches of the head with
    /// their handles, in their order: of one that a straight hop makes new,
    /// that hop alone; of one that the rule by imports makes new, the proof
    /// that that rule's listing gives its breach; the chains of one member
    /// from one search.
    fn proved(&self, new: &[(&Counted<Head>, Handle)]) -> Vec<Option<Proof<Head>>> {
        let at = |handle: &Handle| match handle.breach {
            Which::At(place) => Some(place),
            Which::Pair(..) | Which::Members(..) => None,
        };
        let straight = |handle: &Handle| {
            let place = at(handle)?;
            self.straight.get(place).and_then(Option::as_ref)
        };
        let imported = |handle: &Handle| self.imported(at(handle)?);
        let chained: Vec<&Counted<Head>> = new
            .iter()
            .filter(|(_, handle)| straight(handle).is_none() && imported(handle).is_none())
            .map(|(breach, _)| *breach)
            .collect();
        let mut found = self.proved.chains(&chained).into_iter();
        let asked: Vec<(&Counted<Head>, Handle)> = new
            .iter()
            .filter_map(|(_, handle)| {
                let (imports, place) = imported(handle)?;
                let (breach, _) = imports.head.get(place)?;
                let breach_at = Which::At(place);
                Some((
                    breach,
                    Handle {
                        breach: breach_at,
                        ..*handle
                    },
                ))
            })
            .collect();
        let through = match self.imports.as_deref() {
            Some((_, imports)) => imports.proved(&asked),
            None => Vec::new(),
        };
        let mut through = through.into_iter();
        new.iter()
            .map(|(breach, handle)| {
                if let Some(proof) = straight(handle) {
                    Some(proof.clone())
                } else if imported(handle).is_some() {
                    through.next().flatten()
                } else {
                    found.next().flatten().or_else(|| breach.built().cloned())
                }
            })
            .collect()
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
/// their certainties and then their fingerprints. A breach that `new` marks
/// is read as `by_imports`, the rule by imports, reads it, which makes it
/// new (7.17).
pub(super) fn led(
    new: &[(&Proof<Head>, Handle, bool)],
    (rule, by_imports): (&Rule, Option<&Rule>),
    causes: &mut [Causes<'_>],
) -> Vec<Handle> {
    if new.is_empty() {
        return Vec::new();
    }
    let mut read = |rule: &Rule, certainty| -> Vec<_> {
        causes
            .iter_mut()
            .map(|cause| cause.read(rule, certainty))
            .collect()
    };
    let reads = [
        read(rule, Certainty::Certain),
        read(rule, Certainty::Possible),
    ];
    let imported = new.iter().any(|(.., imported)| *imported);
    let through = by_imports.filter(|_| imported).map(|by_imports| {
        [
            read(by_imports, Certainty::Certain),
            read(by_imports, Certainty::Possible),
        ]
    });
    let adds = |(certainty, imported): (Certainty, bool), hop: &Hop<Head>| {
        let [certain, possible] = match (imported, &through) {
            (true, Some(through)) => through,
            (true, None) | (false, _) => &reads,
        };
        let read = match certainty {
            Certainty::Certain => certain,
            Certainty::Possible => possible,
        };
        causes
            .iter()
            .zip(read)
            .all(|(cause, read)| cause.adds(read, hop))
    };
    let mut new: Vec<(usize, &Proof<Head>, Handle, bool)> = new
        .iter()
        .enumerate()
        .map(|(place, (proof, handle, imported))| (place, *proof, *handle, *imported))
        .collect();
    new.sort_by_key(|(_, proof, handle, _)| (handle.certainty, proof.hops().count()));
    let mut held: Vec<Hop<Head>> = Vec::new();
    let mut leads: Vec<(usize, Handle)> = Vec::new();
    for (place, proof, handle, imported) in &new {
        let reading = (handle.certainty, *imported);
        let mut hops = proof.hops();
        if hops.any(|hop| !held.contains(hop) && adds(reading, hop)) {
            let added = proof.hops().filter(|hop| adds(reading, hop));
            held.extend(added.copied());
            leads.push((*place, *handle));
        }
    }
    if leads.is_empty() {
        let first = new
            .iter()
            .min_by_key(|(place, _, handle, _)| (handle.certainty, *place));
        leads.extend(first.map(|(place, _, handle, _)| (*place, *handle)));
    }
    leads.sort_by_key(|(place, handle)| (handle.certainty, *place));
    leads.into_iter().map(|(_, handle)| handle).collect()
}
