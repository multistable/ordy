// SPDX-License-Identifier: MIT OR Apache-2.0
//! The breaches of an acyclic rule at the grain of units, held as the members that each member reaches and is reached by, on each reading of the head and of each graph of its base: two members are a breach exactly where each is in the other's set (1.6 of `docs/spec/rules.md`), and a unit is named by its name on every graph (7.12 and 13.1 there), so new, owed and paid are counted by the arithmetic of those sets, and a pair is built only where it is asked for (7.2, 7.6 and 7.13 there).
//!
//! Members that reach each other are no components at this grain: a unit's
//! files may stand in several components, so one unit may pair with two that
//! do not pair with each other.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Base, Certainty, Head, Unbound, Witness};

use super::groups::Walked;
use super::listed::led;
use super::rows::Rows;
use super::sides::{Pairs, Side, paired};
use super::whole::{Handle, Split, Standing, Which};
use crate::breach::{Breach, Identity, Member, Proof};
use crate::compare::{Causes, State};
use crate::judge::Reading;
use crate::rule::{Form, Grain, Rule};
use crate::verdict::Verdict;

/// Returns whether `rule` is held as the sets of its members: an acyclic
/// rule at the grain of units.
pub(super) fn mutual(rule: &Rule) -> bool {
    matches!(&rule.form, Form::Acyclic { subject, .. } if subject.grain == Grain::Units)
}

/// An acyclic rule at the grain of units, judged on a head and on each
/// graph of its base, its pairs held by the places of their names.
pub(super) struct Mutual<'a> {
    /// What the rule counts.
    pub(super) standing: Standing,
    /// The names of the members of every graph and reading, in their
    /// order.
    names: Vec<String>,
    /// The head's strict reading.
    strict: Side<'a, Head>,
    /// The head's lenient reading.
    lenient: Side<'a, Head>,
    /// The head's pairs.
    head: Pairs,
    /// The pairs that some graph of the base holds.
    base: Pairs,
    /// The base's pairs that the head pays, certain where some graph of the
    /// base pays one as certain, and the others.
    paid: (Rows, Rows),
}

impl<'a> Mutual<'a> {
    /// Returns `rule` judged on `head` and on each of `bases`, the graphs
    /// of its base.
    ///
    /// # Errors
    ///
    /// Returns [`Unbound`] where its subject or its set to avoid names the
    /// member in hand.
    pub(super) fn of(
        rule: &Rule,
        head: &mut Walked<'a, Head>,
        bases: &mut [Walked<'_, Base>],
    ) -> Result<Self, Unbound> {
        let mut strict = Side::asked(&mut head.asked, rule, Reading::Strict)?;
        let mut lenient = Side::asked(&mut head.asked, rule, Reading::Lenient)?;
        let mut on_bases: Vec<(Side<'_, Base>, Side<'_, Base>)> = bases
            .iter_mut()
            .map(|base| {
                let strict = Side::asked(&mut base.asked, rule, Reading::Strict)?;
                Ok((
                    strict,
                    Side::asked(&mut base.asked, rule, Reading::Lenient)?,
                ))
            })
            .collect::<Result<_, Unbound>>()?;
        let mut names: Vec<String> = strict.names().chain(lenient.names()).collect();
        for (one, other) in &on_bases {
            names.extend(one.names().chain(other.names()));
        }
        names.sort_unstable();
        names.dedup();
        strict.place(&names);
        lenient.place(&names);
        for (one, other) in &mut on_bases {
            one.place(&names);
            other.place(&names);
        }
        let on_head = paired(&mut head.asked, rule, (&mut strict, &mut lenient))?;
        let on_bases: Vec<Pairs> = bases
            .iter_mut()
            .zip(&mut on_bases)
            .map(|(base, (one, other))| paired(&mut base.asked, rule, (one, other)))
            .collect::<Result<_, Unbound>>()?;
        let (base, paid) = against(&on_head, &on_bases, names.len());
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
            names,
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
        standing.paid = Split {
            certain: self.paid.0.pairs(),
            possible: self.paid.1.pairs(),
        };
        self.standing = standing;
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
        (0..self.names.len()).flat_map(move |first| {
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

    /// Returns the leads of `rule`, at `at` of its rule set, as those of a
    /// rule whose breaches are listed are found: of its new breaches, each
    /// built, each whose proof holds a hop that the head adds against every
    /// one of `causes` and that no lead before it holds.
    pub(super) fn leads(
        &self,
        (at, rule): (usize, &Rule),
        causes: &mut [Causes<'_>],
    ) -> Vec<Handle> {
        if self.standing.new.total() == 0 {
            return Vec::new();
        }
        let handles: Vec<Handle> = self.handles(at, State::New).collect();
        let built = self.proved(&rule.id, &handles);
        let new: Vec<(&Breach<Head>, Handle)> = handles
            .iter()
            .zip(&built)
            .filter_map(|(handle, breach)| Some((breach.as_ref()?, *handle)))
            .collect();
        led(&new, rule, causes)
    }

    /// Returns the first `many` owed breaches, of the rule at `at`.
    pub(super) fn owed(&self, at: usize, many: usize) -> Vec<Handle> {
        self.handles(at, State::Owed).take(many).collect()
    }

    /// Returns the first `many` breaches of the base that the head pays, of
    /// the rule `id`, in the order of their fingerprints.
    pub(super) fn paid(&self, id: &str, many: usize) -> Vec<Identity> {
        let (certain, possible) = &self.paid;
        let either = certain.with(possible, |one, other| one | other);
        let named = |at: usize| self.names.get(at).cloned();
        let mut paid = Vec::new();
        for first in 0..self.names.len() {
            for second in either.ones(first).filter(|second| *second > first) {
                if paid.len() == many {
                    return paid;
                }
                if let (Some(one), Some(other)) = (named(first), named(second)) {
                    paid.push(Identity::Acyclic {
                        rule: id.to_owned(),
                        first: Member::Unit(one),
                        second: Member::Unit(other),
                    });
                }
            }
        }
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

/// Returns, against `head`'s pairs, the pairs that some graph of `bases`
/// holds, and those of the base that the head pays: a certain one where
/// the head holds no certain pair of its names, and a possible one where
/// it holds none, each paid once and as certain where some graph pays it
/// as certain (7.6, 7.13); over `names` names.
fn against(head: &Pairs, bases: &[Pairs], names: usize) -> (Pairs, (Rows, Rows)) {
    let mut on_base = Pairs {
        any: Rows::new(names),
        certain: Rows::new(names),
    };
    let mut paid = (Rows::new(names), Rows::new(names));
    for base in bases {
        on_base.any = on_base.any.with(&base.any, |one, other| one | other);
        on_base.certain = on_base
            .certain
            .with(&base.certain, |one, other| one | other);
        let certain = base.certain.with(&head.certain, |one, other| one & !other);
        let possible = base.any.with(&base.certain, |any, certain| any & !certain);
        let possible = possible.with(&head.any, |one, other| one & !other);
        paid.0 = paid.0.with(&certain, |one, other| one | other);
        paid.1 = paid.1.with(&possible, |one, other| one | other);
    }
    paid.1 = paid.1.with(&paid.0, |one, other| one & !other);
    (on_base, paid)
}
