// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two readings of a graph, and a rule's three verdicts (section 5 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use crate::graph::{Certainty, EVERY, Graph};
use crate::selector::{Reading, Unbound};

use super::breach::{Breach, Identity, Proof};
use super::cut::Cut;
use super::read::read_without;
use super::rule::Rule;

/// A rule's three verdicts (5.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The strict reading finds no breach.
    Kept,
    /// The strict reading finds a breach, and the lenient reading none.
    PossiblyBroken,
    /// The lenient reading finds a breach.
    Broken,
}

/// What judging a rule on a graph gives: its verdict, and its breaches in
/// the order of their identities.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judgment {
    /// The rule's verdict.
    pub verdict: Verdict,
    /// Every breach of the strict reading, certain where the lenient reading
    /// finds it too.
    pub breaches: Vec<Breach>,
}

/// Returns the strict reading: the possible graph at every positive
/// position, the certain graph at every negative one (5.1), every edge
/// counted where a rule says nothing else.
#[must_use]
pub fn strict() -> Reading<'static> {
    Reading {
        positive: Certainty::Possible,
        negative: Certainty::Certain,
        followed: &EVERY,
    }
}

/// Returns the lenient reading: the certain graph at every positive
/// position, the possible graph at every negative one (5.1), every edge
/// counted where a rule says nothing else.
#[must_use]
pub fn lenient() -> Reading<'static> {
    strict().flipped()
}

/// Returns the judgment of `rule` on `graph`: its breaches on the two
/// readings, and its verdict (5.2, 5.3).
///
/// # Errors
///
/// Returns [`Unbound`] where the rule holds `self` or `siblings(self)` where
/// no member is in hand.
pub fn judge(rule: &Rule, graph: &Graph) -> Result<Judgment, Unbound> {
    judge_without(rule, graph, &Cut::default())
}

/// Returns the judgment of `rule` on `graph` with the cut `cut`: its routes
/// and what its members name follow no edge that the cut holds, and its
/// sets are read as they are without it (1.35).
///
/// # Errors
///
/// Returns [`Unbound`] as [`judge`] does.
pub fn judge_without(rule: &Rule, graph: &Graph, cut: &Cut) -> Result<Judgment, Unbound> {
    let found_strict = read_without(rule, graph, strict(), cut)?;
    let found_lenient = read_without(rule, graph, lenient(), cut)?;
    Ok(judgment(found_strict, &found_lenient))
}

/// Returns the judgment of the breaches that the strict and the lenient
/// reading found: a breach of the lenient reading is certain, with its
/// proof; one of the strict reading alone is possible, with the strict
/// reading's proof.
#[must_use]
pub fn judgment(
    found_strict: BTreeMap<Identity, Proof>,
    found_lenient: &BTreeMap<Identity, Proof>,
) -> Judgment {
    let verdict = if !found_lenient.is_empty() {
        Verdict::Broken
    } else if !found_strict.is_empty() {
        Verdict::PossiblyBroken
    } else {
        Verdict::Kept
    };
    let mut breaches: BTreeMap<Identity, Breach> = found_strict
        .into_iter()
        .map(|(identity, proof)| {
            (
                identity.clone(),
                Breach {
                    identity,
                    proof,
                    certainty: Certainty::Possible,
                },
            )
        })
        .collect();
    for (identity, proof) in found_lenient {
        #[cfg(test)]
        let proof =
            &super::fault::proved(proof, breaches.get(identity).map(|strict| &strict.proof));
        let breach = Breach {
            identity: identity.clone(),
            proof: proof.clone(),
            certainty: Certainty::Certain,
        };
        breaches.insert(identity.clone(), breach);
    }
    #[cfg(test)]
    let breaches = {
        let mut listed: Vec<Breach> = breaches.into_values().collect();
        super::fault::listed(verdict, &mut listed);
        listed
    };
    #[cfg(not(test))]
    let breaches: Vec<Breach> = breaches.into_values().collect();
    Judgment { verdict, breaches }
}
