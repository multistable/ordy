// SPDX-License-Identifier: MIT OR Apache-2.0
//! The breaches of a forbid, each counted by its identity and its certainty as the judgment finds it, and by its standing against every graph of the base, an owed one made new by a straight hop that no graph of the base holds or by its rule by imports, its proof built only where it is asked for (7.2, 7.6, 7.13, 7.14 and 7.17 of `docs/spec/rules.md`).

use std::collections::BTreeMap;

use graph::{Base, Certainty, Graph, Head, Hop, Unbound};

use super::aside::Aside;
use super::whole::{Handle, Split, Standing, Which};
use crate::breach::{Breach, Identity, Proof};
use crate::compare::{Across, Causes, Certainties, Read, State};
use crate::judge::{Counted, Straight, Tally, tallied};
use crate::rule::Rule;

mod imports;
mod led;

use imports::{Imports, through};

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
    /// The rule by imports, with its breaches listed, where a breach of the
    /// rule asks it (7.17).
    imports: Imports<'a>,
    /// The place, among the breaches of the rule by imports, of the one
    /// that makes each new breach of the head new, in their order, where
    /// one does and no straight hop does (7.17).
    through: Vec<Option<usize>>,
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
/// that takes it on, the straight hop that makes it new, and the place of
/// the breach of the rule by imports that makes it new.
type Stood = (
    Counted<Head>,
    State,
    Option<usize>,
    Option<Hop<Head>>,
    Option<usize>,
);

/// Returns each breach of `tally` by its identity, with its certainty.
fn certainties<'t, R: graph::Role>(tally: &'t Tally<'_, R>) -> Certainties<'t> {
    tally
        .breaches
        .iter()
        .map(|breach| (&breach.identity, breach.certainty))
        .collect()
}

/// Returns, for each breach of `tally`, whether some graph of `bases`, each
/// a tally with how its graph is paired with the head's, owes it (7.2,
/// 7.13).
fn owing(tally: &Tally<'_, Head>, bases: &[(&Tally<'_, Base>, Across<'_>)]) -> Vec<bool> {
    let on_bases: Vec<Certainties<'_>> = bases
        .iter()
        .map(|(tallied, _)| certainties(tallied))
        .collect();
    tally
        .breaches
        .iter()
        .map(|breach| {
            bases.iter().zip(&on_bases).any(|((_, across), on_base)| {
                across.owes(on_base, (&breach.identity, breach.certainty))
            })
        })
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
    /// `straight` on the head and by `causes` on each graph of the base; and
    /// the rule by imports of each rule that owes a breach, listed so with
    /// the same cuts and no accept (7.17).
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
        let judged: Vec<Result<_, Unbound>> = tallied(head, rules, &cuts)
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
                let tally = tally?;
                let owed = owing(&tally, &bases);
                Ok((tally, bases, owed))
            })
            .collect();
        let asking = |at: usize| {
            let owes = judged.get(at).is_some_and(|judged| {
                judged
                    .as_ref()
                    .is_ok_and(|(_, _, owed)| owed.contains(&true))
            });
            rules.get(at).filter(|_| owes).and_then(Rule::by_imports)
        };
        let mut imports = Self::imports(head, across, (rules, asides), asking, causes);
        judged
            .into_iter()
            .enumerate()
            .map(|(at, judged)| {
                let (tally, bases, owed) = judged?;
                let accepts = asides
                    .get(at)
                    .map_or(&[][..], |aside| aside.accepts.as_slice());
                let rule = rules.get(at).ok_or(Unbound)?;
                let read = (&mut *straight, &mut *causes);
                let imported = imports.get_mut(at).and_then(Option::take);
                Ok(Self::of(
                    (rule, tally),
                    (&bases, &owed),
                    accepts,
                    read,
                    imported,
                ))
            })
            .collect()
    }

    /// Returns the breaches of `tally`, `rule`'s on the head, against the
    /// rule's on each graph of `bases`, each that `owed` says some graph of
    /// the base owes, an owed one new where it has a straight hop that
    /// `straight` reads on the head and that each of `causes` reads as added
    /// on its graph of the base, or else where `imports`, its rule by
    /// imports listed, calls its breach of the same identity and certainty
    /// new (7.17), and each that one of `accepts` takes on accepted: owed,
    /// and never new (16.6 of `docs/spec/rules.md`).
    fn of(
        (rule, mut tally): (&Rule, Tally<'a, Head>),
        (bases, owed): (&[(&Tally<'_, Base>, Across<'_>)], &[bool]),
        accepts: &[crate::change::Accept],
        (straight, causes): (&mut Straight<'_>, &mut [Causes<'_>]),
        imports: Imports<'a>,
    ) -> Self {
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
        let added = added(rule, (&breaches, owed), (straight, causes));
        let through = through(imports.as_deref(), (&breaches, owed), &added);
        let mut head: Vec<Stood> = breaches
            .drain(..)
            .zip(owed)
            .zip(added)
            .zip(through)
            .map(|(((breach, owed), added), through)| {
                let mut by = None;
                let stood = if *owed && added.is_none() && through.is_none() {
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
                let through = through.filter(|_| state == State::New);
                (breach, state, by, added, through)
            })
            .collect();
        head.sort_by(|(one, ..), (other, ..)| {
            one.identity
                .fingerprint()
                .cmp(&other.identity.fingerprint())
        });
        let accepted_by: Vec<Option<usize>> = head.iter().map(|(_, _, by, ..)| *by).collect();
        let straight: Vec<Option<Proof<Head>>> = head
            .iter()
            .map(|(_, _, _, added, _)| added.map(|hop| Straight::proof(rule, hop)))
            .collect();
        let through: Vec<Option<usize>> = head.iter().map(|(.., through)| *through).collect();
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
            imports,
            through,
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
    /// of one that a straight hop makes new, that hop alone; of one that
    /// its rule by imports makes new, the proof that that rule's listing
    /// gives its breach (7.17).
    fn breach(&self, place: usize) -> Option<Breach<Head>> {
        if let Some((imports, at)) = self.imported(place) {
            return imports.breach(at);
        }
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

    /// Returns whether a straight hop alone makes `handle`'s breach new, of
    /// the rule or of its rule by imports (7.17).
    pub(super) fn straight(&self, handle: Handle) -> bool {
        match (handle.state, handle.breach) {
            (State::New, Which::At(place)) => {
                self.straight.get(place).is_some_and(Option::is_some)
                    || self.imported(place).is_some_and(|(imports, at)| {
                        imports.straight.get(at).is_some_and(Option::is_some)
                    })
            }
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
