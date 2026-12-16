// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the standing `debt` exceptions of a rule hide on the head, which may only shrink: each new breach of the rule judged without their cut that the rule judged with it lacks is new all the same (16.2 of `docs/spec/rules.md`).

use graph::{Alignment, Base, Certainty, Graph, Head, Unbound};

use super::aside::Aside;
use super::groups::Walked;
use super::listed::Listed;
use super::mutual::{Mutual, mutual};
use super::tangled::{Tangled, tangled};
use super::whole::{Handle, Of, Standing, Which, cutting};
use crate::compare::Across;
use crate::compare::State;
use crate::rule::Rule;
use crate::verdict::Verdict;

/// A rule judged without the cut of its standing `debt` exceptions, and
/// the new breaches of that judgment that the rule judged with the cut
/// lacks: those that the exceptions would hide.
pub(super) struct Hidden<'a> {
    /// The rule judged without the cut of its standing `debt` exceptions,
    /// counted against the base judged so too.
    free: Of<'a>,
    /// Each new breach of `free` that the judgment with the cut lacks, as a
    /// handle of `free`.
    grown: Vec<Handle>,
}

impl<'a> Hidden<'a> {
    /// Returns what the standing `debt` exceptions of the rule at `at`
    /// would hide: the new breaches of `free`, the rule judged without
    /// their cut on the head and on each graph of the base, that `full`,
    /// the rule judged with every cut, lacks. A breach that the base, read
    /// without their cut, holds or owes is no new breach of `free`, and so
    /// stays hidden.
    pub(super) fn of(at: usize, full: &Of<'_>, free: Of<'a>) -> Self {
        let grown = free.new_handles(at);
        let grown = grown
            .into_iter()
            .filter(|handle| !full.finds(&free, *handle));
        Self {
            grown: grown.collect(),
            free,
        }
    }

    /// Returns `standing` with each breach that the exceptions would hide
    /// counted new, and its verdict raised to match.
    pub(super) fn counted(&self, mut standing: Standing) -> Standing {
        for handle in &self.grown {
            standing.new.add(handle.certainty, 1);
            let verdict = match handle.certainty {
                Certainty::Certain => Verdict::Broken,
                Certainty::Possible => Verdict::PossiblyBroken,
            };
            standing.verdict = standing.verdict.max(verdict);
        }
        standing
    }

    /// Returns a handle of each breach that the exceptions would hide, of
    /// the rule at `at`, among `leads`, the leads of `free`, or, where none
    /// of them is, the first of them, a certain one before a possible one.
    pub(super) fn leads(&self, at: usize, leads: &[Handle]) -> Vec<Handle> {
        let hidden = |place: usize, handle: &Handle| Handle {
            rule: at,
            breach: Which::Hidden(place),
            certainty: handle.certainty,
            state: State::New,
        };
        let led: Vec<Handle> = self
            .grown
            .iter()
            .enumerate()
            .filter(|(_, handle)| leads.contains(handle))
            .map(|(place, handle)| hidden(place, handle))
            .collect();
        if !led.is_empty() {
            return led;
        }
        let first = self
            .grown
            .iter()
            .enumerate()
            .min_by_key(|(place, handle)| (handle.certainty != Certainty::Certain, *place));
        first
            .map(|(place, handle)| hidden(place, handle))
            .into_iter()
            .collect()
    }

    /// Returns the judgment without the cut, and the handle in it of the
    /// breach that `handle` is, where it is one that the exceptions would
    /// hide.
    pub(super) fn breach(&self, handle: Handle) -> Option<(&Of<'a>, Handle)> {
        let Which::Hidden(place) = handle.breach else {
            return None;
        };
        Some((&self.free, *self.grown.get(place)?))
    }

    /// Returns the judgment without the cut.
    pub(super) const fn free(&self) -> &Of<'a> {
        &self.free
    }
}

impl Of<'_> {
    /// Returns a handle of each new breach of the head, of the rule at
    /// `at`.
    pub(super) fn new_handles(&self, at: usize) -> Vec<Handle> {
        match self {
            Self::Tangled(tangled) => tangled.new_handles(at),
            Self::Mutual(mutual) => mutual.new_handles(at),
            Self::Listed(listed) => listed.new_handles(at),
        }
    }

    /// Returns whether the head's breaches hold that of `handle`, a handle
    /// of `other`, a judgment of the same rule on the same graphs.
    pub(super) fn finds(&self, other: &Self, handle: Handle) -> bool {
        match (self, other) {
            (Self::Tangled(one), Self::Tangled(_)) => one.finds(handle),
            (Self::Mutual(one), Self::Mutual(_)) => one.finds(handle),
            (Self::Listed(one), Self::Listed(other)) => one.finds(other, handle),
            (Self::Tangled(_) | Self::Mutual(_) | Self::Listed(_), _) => false,
        }
    }

    /// Returns the place, among the accepts of its rule, of the first that
    /// takes on `handle`'s breach, where it is accepted.
    pub(super) fn accept_of(&self, handle: Handle) -> Option<usize> {
        match self {
            Self::Tangled(tangled) => tangled.accept_of(handle),
            Self::Mutual(mutual) => mutual.accept_of(handle),
            Self::Listed(listed) => listed.accept_of(handle),
        }
    }
}

/// Returns what the standing `debt` exceptions of each of `rules` would
/// hide, where `asides` gives one a cut without them: the rule judged on
/// `walked`, the head and each graph of the base, with that cut, counted
/// as `each` counts it with every cut, against what `each` holds. A forbid
/// is listed with its accepts left out, as every rule here is.
pub(super) fn hidden<'a>(
    (head, across, aligned): (&Graph<'a, Head>, &[Across<'_>], &'a [Alignment<'a, 'a>]),
    (on_head, on_bases): (&mut Walked<'a, Head>, &mut Vec<Walked<'a, Base>>),
    (rules, asides): (&'a [Rule], &'a [Aside]),
    each: &[Result<Of<'a>, Unbound>],
) -> Vec<Option<Hidden<'a>>> {
    let free = |at: usize| asides.get(at).and_then(|aside| aside.free.as_ref());
    let loose: Vec<(Rule, Aside)> = rules
        .iter()
        .enumerate()
        .filter(|(at, rule)| free(*at).is_some() && !tangled(rule) && !mutual(rule))
        .filter_map(|(at, rule)| {
            let (head, bases) = free(at)?;
            let aside = Aside {
                head: head.clone(),
                bases: bases.clone(),
                ..Aside::default()
            };
            Some((rule.clone(), aside))
        })
        .collect();
    let listed_rules: Vec<Rule> = loose.iter().map(|(rule, _)| rule.clone()).collect();
    let listed_asides: Vec<&Aside> = loose.iter().map(|(_, aside)| aside).collect();
    let mut listed = Listed::all(head, across, &listed_rules, &listed_asides).into_iter();
    let mut hidden = Vec::new();
    for (at, rule) in rules.iter().enumerate() {
        let Some((head_cut, base_cuts)) = free(at) else {
            hidden.push(None);
            continue;
        };
        let on_bases_cut: Vec<_> = base_cuts.iter().map(|cut| cutting(at, cut)).collect();
        let cuts = (cutting(at, head_cut), on_bases_cut.as_slice());
        let walked = (&mut *on_head, on_bases.as_mut_slice());
        let free = if tangled(rule) {
            Tangled::of(rule, walked, aligned, cuts).map(Of::Tangled)
        } else if mutual(rule) {
            Mutual::of(rule, walked, aligned, cuts).map(|mutual| Of::Mutual(Box::new(mutual)))
        } else {
            listed.next().unwrap_or(Err(Unbound)).map(Of::Listed)
        };
        let full = each.get(at).and_then(|of| of.as_ref().ok());
        hidden.push(
            full.zip(free.ok())
                .map(|(full, free)| Hidden::of(at, full, free)),
        );
    }
    hidden
}
