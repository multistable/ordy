// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rule by imports of a forbid, listed beside it where one of its breaches is owed and no straight hop makes it new, and each such breach that it calls new (7.17 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use graph::{Certainty, Graph, Head, Hop};

use super::Listed;
use crate::breach::Identity;
use crate::change::aside::Aside;
use crate::change::whole::{Handle, Which};
use crate::compare::{Across, Causes, State};
use crate::judge::{Counted, Straight};
use crate::rule::Rule;

/// The rule by imports of a rule, with its breaches listed, where a
/// breach of the rule asks it (7.17).
pub(super) type Imports<'a> = Option<Box<(Rule, Listed<'a>)>>;

impl<'a> Listed<'a> {
    /// Returns, for each of `rules`, its rule by imports that `asking` gives
    /// at its place, with its breaches listed as [`Listed::all`] lists them
    /// on `head` and on each graph of its base, with the same cuts and no
    /// accept, its straight hops read anew; none where `asking` gives none
    /// or the rule by imports is judged on no graph (7.17).
    pub(super) fn imports(
        head: &Graph<'a, Head>,
        across: &[Across<'_>],
        (rules, asides): (&[Rule], &[&Aside]),
        asking: impl Fn(usize) -> Option<Rule>,
        causes: &mut [Causes<'_>],
    ) -> Vec<Imports<'a>> {
        let mut places = Vec::new();
        let mut asked = Vec::new();
        let mut set = Vec::new();
        for at in 0..rules.len() {
            if let Some(by_imports) = asking(at) {
                let aside = asides.get(at).copied().cloned().unwrap_or_default();
                places.push(at);
                asked.push(by_imports);
                set.push(Aside {
                    accepts: Vec::new(),
                    ..aside
                });
            }
        }
        let mut imports: Vec<Imports<'a>> = rules.iter().map(|_| None).collect();
        if asked.is_empty() {
            return imports;
        }
        let set: Vec<&Aside> = set.iter().collect();
        let cuts = asked
            .iter()
            .zip(&set)
            .map(|(rule, aside)| (rule.id.clone(), aside.head.clone()));
        let cuts = cuts.filter(|(_, cut)| !cut.is_empty()).collect();
        let mut straight = Straight::new(head).without(cuts);
        let listed = Self::all(head, across, (&asked, &set), (&mut straight, causes));
        for ((at, rule), listed) in places.into_iter().zip(asked.iter()).zip(listed) {
            if let (Some(slot), Ok(listed)) = (imports.get_mut(at), listed) {
                *slot = Some(Box::new((rule.clone(), listed)));
            }
        }
        imports
    }

    /// Returns the breaches of the rule by imports listed, and the place
    /// among them of the one that makes the breach at `place` new, where
    /// one does (7.17).
    pub(super) fn imported(&self, place: usize) -> Option<(&Self, usize)> {
        let at = self.through.get(place).copied().flatten()?;
        self.imports.as_deref().map(|(_, listed)| (listed, at))
    }

    /// Returns the rule by imports where it makes `handle`'s breach new,
    /// some graph of the base owing its identity and no straight hop making
    /// it new (7.17).
    pub(in crate::change) fn by_imports(&self, handle: Handle) -> Option<&Rule> {
        match (handle.state, handle.breach) {
            (State::New, Which::At(place)) => {
                self.imported(place)?;
                self.imports.as_deref().map(|(rule, _)| rule)
            }
            (
                State::New | State::Owed | State::Accepted,
                Which::At(_) | Which::Pair(..) | Which::Members(..),
            ) => None,
        }
    }
}

/// Returns, for each of `breaches` that `owed` says some graph of the base
/// owes and that no straight hop of `added` makes new, the place among the
/// breaches of `imports`, the rule by imports listed, of its new breach of
/// the same identity and certainty, where it has one (7.17).
pub(super) fn through(
    imports: Option<&(Rule, Listed<'_>)>,
    (breaches, owed): (&[Counted<Head>], &[bool]),
    added: &[Option<Hop<Head>>],
) -> Vec<Option<usize>> {
    let made: BTreeMap<(&Identity, Certainty), usize> =
        imports.map_or_else(BTreeMap::new, |(_, listed)| {
            let new = listed.head.iter().enumerate();
            new.filter(|(_, (_, state))| *state == State::New)
                .map(|(place, (breach, _))| ((&breach.identity, breach.certainty), place))
                .collect()
        });
    breaches
        .iter()
        .zip(owed)
        .zip(added)
        .map(|((breach, owed), added)| {
            let asked = *owed && added.is_none();
            let made = made.get(&(&breach.identity, breach.certainty));
            made.copied().filter(|_| asked)
        })
        .collect()
}
