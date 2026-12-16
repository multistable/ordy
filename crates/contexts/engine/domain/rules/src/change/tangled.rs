// SPDX-License-Identifier: MIT OR Apache-2.0
//! The breaches of an acyclic rule at the grain of files, counted by the components that its members share on the head and on each graph of its base: two members are a breach exactly where they share one (1.6 of `docs/spec/rules.md`), so members that share the same components of every graph stand alike against every other member, and a cycle costs its files and not its pairs (7.2, 7.6, 7.11 and 7.13 there).

use std::collections::{BTreeMap, BTreeSet};

use graph::{Alignment, Base, Certainty, FileId, Graph, Head, Hop, Unbound};

use super::aside::Accept;
use super::groups::{Cutting, Judged, Two, Walked, breach, holds};
use super::whole::{Handle, Split, Standing, Which};
use crate::breach::{Breach, Identity, Member};
use crate::compare::{Causes, State};
use crate::judge::cycle;
use crate::rule::{Form, Grain, Rule};
use crate::verdict::Verdict;

/// Returns whether `rule` is judged by the components of its view: an
/// acyclic rule at the grain of files with no set to avoid, whose routes
/// the components do not see.
pub(super) fn tangled(rule: &Rule) -> bool {
    matches!(
        &rule.form,
        Form::Acyclic { subject, avoiding: None } if subject.grain == Grain::Files
    )
}

/// What a file of the head is against the base: its own groups, and those
/// of the file paired with it on each graph of the base.
type Place = (Two<Head>, Vec<Two<Base>>);

/// Returns how two files of the head placed as `one` and `other` stand:
/// how surely they are a breach, and whether a graph of the base owes it;
/// none where they are none.
fn stand(one: &Place, other: &Place) -> Option<(Certainty, State)> {
    let certainty = breach(one.0, other.0)?;
    let mut bases = one.1.iter().zip(&other.1);
    let owed = bases.any(|(one, other)| holds(breach(*one, *other), certainty));
    Some((certainty, if owed { State::Owed } else { State::New }))
}

/// What a path of the base is on each graph of it: its groups there, and
/// those of the head's file paired with it.
type Past = Vec<(Two<Base>, Two<Head>)>;

/// Each file of a group of one graph of the base, with what its path is on
/// each.
type Pasts = BTreeMap<FileId<Base>, Past>;

/// Returns the certainty at which the head pays the breach that two paths
/// of the base, `one` and `other`, are; none where it pays none, or where
/// a graph of the base before `at` pays it, which counts it.
fn cleared(one: &Past, other: &Past, at: usize) -> Option<Certainty> {
    let each = one.iter().zip(other).map(|(one, other)| {
        breach(one.0, other.0).filter(|held| !holds(breach(one.1, other.1), *held))
    });
    let paid: Vec<Option<Certainty>> = each.collect();
    let before = paid.iter().take(at).any(Option::is_some);
    let here = paid.get(at).copied().flatten().is_some();
    (here && !before)
        .then(|| paid.into_iter().flatten().min())
        .flatten()
}

/// Calls `each` with the pairs of `files`, counted and not listed: two keys
/// that `key` gives, and how many pairs are of a file of each.
fn counted<F: Copy, K: Ord>(
    files: &[F],
    key: impl Fn(F) -> K,
    mut each: impl FnMut(&K, &K, usize),
) {
    let mut alike: BTreeMap<K, usize> = BTreeMap::new();
    for file in files {
        *alike.entry(key(*file)).or_default() += 1;
    }
    let alike: Vec<(K, usize)> = alike.into_iter().collect();
    for (at, (one, many)) in alike.iter().enumerate() {
        each(one, one, many.saturating_mul(many - 1) / 2);
        for (other, more) in alike.iter().skip(at + 1) {
            each(one, other, many.saturating_mul(*more));
        }
    }
}

/// An acyclic rule at the grain of files, judged on a head and on each
/// graph of its base.
pub(super) struct Tangled {
    /// What the rule counts.
    pub(super) standing: Standing,
    /// Its groups on the head.
    head: Judged<Head>,
    /// Each file of a group of the head's, with what it is against the
    /// base.
    places: BTreeMap<FileId<Head>, Place>,
    /// For each graph of the base, its groups, and each file of one with
    /// what its path is on each graph of the base.
    bases: Vec<(Judged<Base>, Pasts)>,
    /// The pairs of the head that an accept takes on, each with its
    /// certainty and the place of the first accept that takes it on among
    /// the rule's (16.6 of `docs/spec/rules.md`).
    accepted: BTreeMap<(FileId<Head>, FileId<Head>), (Certainty, usize)>,
}

impl Tangled {
    /// Returns `rule` judged on `head` and on each of `bases`, the graphs
    /// of its base, each paired with the head as `aligned` says at its
    /// place, and each without the edges of the rule's cut there, as
    /// `cuts` gives it on the head and on each graph of the base.
    pub(super) fn of(
        rule: &Rule,
        (head, bases): (&mut Walked<'_, Head>, &mut [Walked<'_, Base>]),
        aligned: &[Alignment<'_, '_>],
        cuts: (Cutting<'_, Head>, &[Cutting<'_, Base>]),
    ) -> Result<Self, Unbound> {
        let head = Judged::of(rule, head, cuts.0)?;
        let bases = bases
            .iter_mut()
            .enumerate()
            .map(|(at, base)| Judged::of(rule, base, cuts.1.get(at).copied().flatten()))
            .collect::<Result<Vec<_>, Unbound>>()?;
        let each: Vec<(&Judged<Base>, &Alignment<'_, '_>)> = bases.iter().zip(aligned).collect();
        let against = |file: &FileId<Head>| {
            let paired = each.iter().map(|(base, aligned)| {
                let paired = aligned.base_file(*file);
                paired.map_or((None, None), |file| base.two(file))
            });
            (*file, (head.two(*file), paired.collect()))
        };
        let places = head.strict.0.of.keys().map(against).collect();
        let pasts: Vec<Pasts> = each
            .iter()
            .map(|(base, of)| {
                let files = base.strict.0.of.keys();
                let past = files.map(|file| (*file, past(of.base().path(*file), &head, &each)));
                past.collect()
            })
            .collect();
        let mut judged = Self {
            standing: Standing {
                verdict: if !head.lenient.0.files.is_empty() {
                    Verdict::Broken
                } else if !head.strict.0.files.is_empty() {
                    Verdict::PossiblyBroken
                } else {
                    Verdict::Kept
                },
                new: Split::default(),
                owed: Split::default(),
                paid: Split::default(),
                accepted: Split::default(),
            },
            head,
            places,
            bases: bases.into_iter().zip(pasts).collect(),
            accepted: BTreeMap::new(),
        };
        judged.count();
        Ok(judged)
    }

    /// Takes on the pairs of the head, files of `graph`, that each of
    /// `accepts` names, listing those pairs alone, and moves each from the
    /// new or the owed breaches to the owed and accepted ones; returns how
    /// many each takes on (16.5, 16.6 of `docs/spec/rules.md`).
    pub(super) fn accept(&mut self, graph: &Graph<'_, Head>, accepts: &[Accept]) -> Vec<usize> {
        let mut taken = vec![0; accepts.len()];
        for (by, (count, accept)) in taken.iter_mut().zip(accepts).enumerate() {
            let files = |names: &BTreeSet<String>| -> Vec<FileId<Head>> {
                let held = names.iter().filter_map(|name| graph.file(name));
                held.filter(|file| self.places.contains_key(file)).collect()
            };
            let (members, seconds) = (files(&accept.members), files(&accept.seconds));
            let pairs = members.iter().flat_map(|one| {
                let others = seconds.iter().filter(move |other| *other != one);
                others.map(move |other| ((*one).min(*other), (*one).max(*other)))
            });
            let pairs: BTreeSet<(FileId<Head>, FileId<Head>)> = pairs.collect();
            for pair in pairs {
                let places = self.places.get(&pair.0).zip(self.places.get(&pair.1));
                let stood = places.and_then(|(one, other)| stand(one, other));
                let Some((certainty, state)) = stood else {
                    continue;
                };
                if !accept.standing || state == State::Owed {
                    *count += 1;
                    if let std::collections::btree_map::Entry::Vacant(entry) =
                        self.accepted.entry(pair)
                    {
                        entry.insert((certainty, by));
                        self.standing.of(state).take(certainty, 1);
                        self.standing.owed.add(certainty, 1);
                        self.standing.accepted.add(certainty, 1);
                    }
                }
            }
        }
        taken
    }

    /// Returns the place, among the accepts of its rule, of the first that
    /// takes on `handle`'s breach, where it is accepted.
    pub(super) fn accept_of(&self, handle: Handle) -> Option<usize> {
        match (handle.state, handle.breach) {
            (State::Accepted, Which::Pair(first, second)) => {
                self.accepted.get(&(first, second)).map(|(_, by)| *by)
            }
            _ => None,
        }
    }

    /// Returns whether the head holds the breach of `handle`, a handle of
    /// a judgment of the same rule on the same head.
    pub(super) fn finds(&self, handle: Handle) -> bool {
        let Which::Pair(first, second) = handle.breach else {
            return false;
        };
        let places = self.places.get(&first).zip(self.places.get(&second));
        places.and_then(|(one, other)| stand(one, other)).is_some()
    }

    /// Returns a handle of each new breach of the head, of the rule at
    /// `at`.
    pub(super) fn new_handles(&self, at: usize) -> Vec<Handle> {
        self.handles(at)
            .filter(|handle| handle.state == State::New)
            .collect()
    }

    /// Counts the pairs of each group, of the head's and of the base's.
    fn count(&mut self) {
        let Self {
            standing,
            head,
            places,
            bases,
            ..
        } = self;
        for files in head.strict.0.files.values() {
            counted(
                files,
                |file| places.get(&file),
                |one, other, many| {
                    let stood = one.zip(*other).and_then(|(one, other)| stand(one, other));
                    if let Some((certainty, state)) = stood {
                        standing.of(state).add(certainty, many);
                    }
                },
            );
        }
        for (at, (base, pasts)) in bases.iter().enumerate() {
            for files in base.strict.0.files.values() {
                counted(
                    files,
                    |file| pasts.get(&file),
                    |one, other, many| {
                        let paid = one.zip(*other);
                        let paid = paid.and_then(|(one, other)| cleared(one, other, at));
                        if let Some(certainty) = paid {
                            standing.paid.add(certainty, many);
                        }
                    },
                );
            }
        }
    }

    /// Returns each pair of the head that is a breach, in the order of
    /// their fingerprints, with how it stands, as a handle of the rule at
    /// `at`.
    fn handles(&self, at: usize) -> impl Iterator<Item = Handle> {
        self.head.strict.0.pairs().filter_map(move |pair| {
            let (one, other) = (self.places.get(&pair.0)?, self.places.get(&pair.1)?);
            stand(one, other).map(|(certainty, state)| Handle {
                rule: at,
                breach: Which::Pair(pair.0, pair.1),
                certainty,
                state: if self.accepted.contains_key(&pair) {
                    State::Accepted
                } else {
                    state
                },
            })
        })
    }

    /// Returns the leads of `rule`, at `at` of its rule set: each new
    /// breach between whose two files an import that the head adds against
    /// every one of `causes` goes, on the reading that finds the breach, or
    /// the first new breach, a certain one before a possible one.
    pub(super) fn leads(
        &self,
        (at, rule): (usize, &Rule),
        head: &Walked<'_, Head>,
        causes: &mut [Causes<'_>],
    ) -> Vec<Handle> {
        let mut leads: Vec<Handle> = Vec::new();
        for (certainty, view, many) in [
            (
                Certainty::Certain,
                self.head.lenient.1,
                self.standing.new.certain,
            ),
            (
                Certainty::Possible,
                self.head.strict.1,
                self.standing.new.possible,
            ),
        ] {
            let Some((_, view, _)) = head.views.get(view).filter(|_| many > 0) else {
                continue;
            };
            let read: Vec<_> = causes
                .iter_mut()
                .map(|cause| cause.read(rule, certainty))
                .collect();
            let added = |hop: &Hop<Head>| {
                let mut each = causes.iter().zip(&read);
                each.all(|(cause, read)| cause.adds(read, hop))
            };
            let mut joined: BTreeSet<(FileId<Head>, FileId<Head>)> = BTreeSet::new();
            for (file, place) in &self.places {
                for edge in view.edges_from(*file).filter(|edge| edge.to != *file) {
                    let stood = self.places.get(&edge.to).and_then(|to| stand(place, to));
                    let pair = (edge.from.min(edge.to), edge.from.max(edge.to));
                    let accepted = self.accepted.contains_key(&pair);
                    if stood == Some((certainty, State::New))
                        && !accepted
                        && added(&Hop::File(edge))
                    {
                        joined.insert(pair);
                    }
                }
            }
            leads.extend(joined.into_iter().map(|(first, second)| Handle {
                rule: at,
                breach: Which::Pair(first, second),
                certainty,
                state: State::New,
            }));
        }
        if leads.is_empty() && self.standing.new.total() > 0 {
            let first = if self.standing.new.certain > 0 {
                Certainty::Certain
            } else {
                Certainty::Possible
            };
            let mut new = self.handles(at);
            leads
                .extend(new.find(|handle| handle.state == State::New && handle.certainty == first));
        }
        leads
    }

    /// Returns the first `many` owed breaches, of the rule at `at`.
    pub(super) fn owed(&self, at: usize, many: usize) -> Vec<Handle> {
        let many = many.min(self.standing.owed.total());
        let owed = self
            .handles(at)
            .filter(|handle| matches!(handle.state, State::Owed | State::Accepted));
        owed.take(many).collect()
    }

    /// Returns the first `many` breaches of the base that the head pays, of
    /// the rule `id`, each graph of the base paired as `aligned` says.
    pub(super) fn paid(
        &self,
        id: &str,
        aligned: &[Alignment<'_, '_>],
        many: usize,
    ) -> Vec<Identity> {
        let many = many.min(self.standing.paid.total());
        let mut paid: Vec<Identity> = Vec::new();
        for (at, ((base, pasts), aligned)) in self.bases.iter().zip(aligned).enumerate() {
            let cleared = base.strict.0.pairs().filter(|(one, other)| {
                let both = pasts.get(one).zip(pasts.get(other));
                both.is_some_and(|(one, other)| cleared(one, other, at).is_some())
            });
            let named = cleared.take(many).filter_map(|pair| {
                let graph = aligned.base();
                identity(id, (graph.path(pair.0)?, graph.path(pair.1)?))
            });
            paid.extend(named);
        }
        paid.sort_by(|one, other| one.fingerprint().cmp(&other.fingerprint()));
        paid.truncate(many);
        paid
    }

    /// Returns the breach of `handle`, of `rule`, proved on `head`.
    pub(super) fn built(
        &self,
        rule: &Rule,
        head: &Walked<'_, Head>,
        handle: Handle,
    ) -> Option<Breach<Head>> {
        let Which::Pair(first, second) = handle.breach else {
            return None;
        };
        let at = match handle.certainty {
            Certainty::Certain => self.head.lenient.1,
            Certainty::Possible => self.head.strict.1,
        };
        let (_, view, components) = head.views.get(at)?;
        let graph = head.asked.graph();
        Some(Breach {
            identity: identity(&rule.id, (graph.path(first)?, graph.path(second)?))?,
            proof: cycle(view, components.of(first)?, (first, second))?,
            certainty: handle.certainty,
        })
    }
}

/// Returns the identity of the breach of the acyclic rule `id` that the
/// files at `first` and `second` are, the first by its path first.
fn identity(id: &str, (first, second): (&str, &str)) -> Option<Identity> {
    (first < second).then(|| Identity::Acyclic {
        rule: id.to_owned(),
        first: Member::File(first.to_owned()),
        second: Member::File(second.to_owned()),
    })
}

/// Returns what the path `path` of the base is on each graph of it,
/// `bases`, each with how it is paired with the head, whose groups are
/// `head`.
fn past(
    path: Option<&str>,
    head: &Judged<Head>,
    bases: &[(&Judged<Base>, &Alignment<'_, '_>)],
) -> Past {
    let on = |(base, aligned): &(&Judged<Base>, &Alignment<'_, '_>)| {
        let Some(file) = path.and_then(|path| aligned.base().file(path)) else {
            return ((None, None), (None, None));
        };
        let paired = aligned.head_file(file);
        (
            base.two(file),
            paired.map_or((None, None), |file| head.two(file)),
        )
    };
    bases.iter().map(on).collect()
}
