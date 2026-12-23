// SPDX-License-Identifier: MIT OR Apache-2.0
//! A breach of the head built where it is asked for: its proof, and, of a new one, what the head adds to it against every graph of the base, and whether a straight hop alone or its rule by imports makes it new (7.8, 7.13 and 7.17 of `docs/spec/rules.md`).

use graph::{Alignment, Base, Cut, Head, Hop, Packages};

use super::aside::Aside;
use crate::breach::Breach;
use crate::compare::{Causes, State};
use crate::rule::Rule;

/// A breach of the head, built: with its proof and, where it is new, what
/// the change adds to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Built {
    /// The breach.
    pub breach: Breach<Head>,
    /// Its cause: each hop of its proof that no graph of the base holds,
    /// in the proof's order (7.8, 7.13); none of an owed breach. A breach
    /// that a straight hop makes new is proved by that hop alone, which is
    /// its cause (7.17).
    pub cause: Vec<Hop<Head>>,
    /// The import that the change adds between the breach's own two ends,
    /// the first of its cause that is one, where there is one: the breach
    /// stands for what that import causes.
    pub import: Option<Hop<Head>>,
    /// Whether a straight hop alone makes the breach new, some graph of the
    /// base owing its identity (7.17).
    pub straight: bool,
    /// Whether its rule by imports makes the breach new, some graph of the
    /// base owing its identity: its proof and its cause are that rule's
    /// (7.17).
    pub imports: bool,
}

/// Returns what the base holds of a breach, read for each graph of it
/// that `aligned` aligns with the head, its packages paired as `packages`
/// pairs them, each of `rules` without the cut there of what `asides`, at
/// its own place, sets aside of it; nothing asked yet.
pub(super) fn causes<'c>(
    aligned: &'c [Alignment<'c, 'c>],
    packages: &'c [Packages],
    (rules, asides): (&[Rule], &[Aside]),
) -> Vec<Causes<'c>> {
    let pairs = aligned.iter().zip(packages).enumerate();
    pairs
        .map(|(at, (aligned, packages))| {
            let cuts: Vec<(String, Cut<Base>)> = rules
                .iter()
                .zip(asides)
                .map(|(rule, aside)| (rule.id.clone(), aside.base(at)))
                .filter(|(_, cut)| !cut.is_empty())
                .collect();
            Causes::new(aligned, packages).without(cuts)
        })
        .collect()
}

/// Returns `breach`, of `rule`, built, with what the head adds to it
/// against every one of `causes` where its `state` is new, and whether a
/// straight hop alone makes it new, `straight`, and its rule by imports,
/// `imports`.
pub(super) fn caused(
    rule: &Rule,
    (breach, (straight, imports)): (Breach<Head>, (bool, bool)),
    state: State,
    causes: &mut [Causes<'_>],
) -> Built {
    let against: Vec<Vec<Hop<Head>>> = match state {
        State::New => causes
            .iter_mut()
            .map(|cause| cause.of(rule, &breach))
            .collect(),
        State::Owed | State::Accepted => Vec::new(),
    };
    let cause: Vec<Hop<Head>> = against
        .split_first()
        .map_or_else(Vec::new, |(first, others)| {
            first
                .iter()
                .filter(|hop| others.iter().all(|cause| cause.contains(hop)))
                .copied()
                .collect()
        });
    let import = breach.proof.routes().find_map(|route| match route {
        [hop] if cause.contains(hop) => Some(*hop),
        _ => None,
    });
    Built {
        breach,
        cause,
        import,
        straight,
        imports,
    }
}
