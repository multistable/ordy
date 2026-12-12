// SPDX-License-Identifier: MIT OR Apache-2.0
//! The comparison of decisions: the records' decisions held against the oracle's, decision by decision, as section 10 of `docs/spec/record.md` states it.

use std::collections::{BTreeMap, BTreeSet};

use super::explained::Explanation;
use super::outcome::{Comparison, Difference, Explained, Failure, Outcome, Recordings};
use super::paths::Paths;
use super::read::{Answer, Change, Oracle, Selected, Side};

/// What an explanation names beside its decision, as a comparison reads it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Names {
    /// No test: the decision as a whole.
    Whole,
    /// The test of this number.
    Test(usize),
    /// A test whose path no side names, which nothing can match.
    Unknown,
}

/// The explanations, each found by what it names, with whether the comparison has used it, and whether it has named where the records say less.
struct Explanations<'a> {
    /// Each explanation, in the order given.
    given: &'a [Explanation],
    /// The place of each explanation, in the order given, by its decision, or none for every decision, and what it names beside it; one that names an unknown test is in none.
    places: BTreeMap<(Option<&'a Change>, Names), Vec<usize>>,
    /// Whether each has covered something.
    used: Vec<bool>,
    /// Whether each has named where the records say less.
    overreached: Vec<bool>,
}

impl<'a> Explanations<'a> {
    /// Returns the explanations of `given`, each test looked up in `paths`, none of them used.
    fn of(given: &'a [Explanation], paths: &Paths) -> Self {
        let mut places: BTreeMap<_, Vec<usize>> = BTreeMap::new();
        for (place, explanation) in given.iter().enumerate() {
            let names = match explanation.test.as_deref().map(|path| paths.find(path)) {
                None => Names::Whole,
                Some(Some(test)) => Names::Test(test),
                Some(None) => Names::Unknown,
            };
            if names != Names::Unknown {
                places
                    .entry((explanation.change.as_ref(), names))
                    .or_default()
                    .push(place);
            }
        }
        Self {
            given,
            places,
            used: vec![false; given.len()],
            overreached: vec![false; given.len()],
        }
    }

    /// Returns the place of each explanation that names `test` at `change`, or `change` as a whole for no test: those of that decision first, then those of every decision.
    fn naming(&self, change: &Change, test: Option<usize>) -> Vec<usize> {
        let names = test.map_or(Names::Whole, Names::Test);
        let at = self.places.get(&(Some(change), names));
        let every = test.and_then(|_| self.places.get(&(None, names)));
        at.into_iter().chain(every).flatten().copied().collect()
    }

    /// Returns the reason of the explanation that covers `test` at `change`, or `change` as a whole for no test, and marks it used: one of that decision before one of every decision.
    fn cover(&mut self, change: &Change, test: Option<usize>) -> Option<String> {
        let found = *self.naming(change, test).first()?;
        if let Some(used) = self.used.get_mut(found) {
            *used = true;
        }
        self.given.get(found).map(|given| given.reason.clone())
    }

    /// Marks each explanation that names `test` at `change`, or `change` as a whole for no test, where the records say less.
    fn refuse(&mut self, change: &Change, test: Option<usize>) {
        for found in self.naming(change, test) {
            if let Some(overreached) = self.overreached.get_mut(found) {
                *overreached = true;
            }
        }
    }

    /// Returns the difference that each explanation is, in the order given: one that named where the records say less, and one that covered nothing.
    fn differences(&self) -> Vec<Difference> {
        let marks = self.used.iter().zip(&self.overreached);
        self.given
            .iter()
            .zip(marks)
            .filter_map(|(given, (used, overreached))| {
                if *overreached {
                    Some(Difference::Overreach(given.clone()))
                } else if *used {
                    None
                } else {
                    Some(Difference::Unused(given.clone()))
                }
            })
            .collect()
    }
}

/// What the comparison has found so far.
#[derive(Default)]
struct Tally {
    /// Each difference, decision by decision.
    differences: Vec<Difference>,
    /// Each extra that an explanation covers.
    explained: Vec<Explained>,
    /// How many decisions are equal, explained supersets, and unexplained.
    counts: [usize; 3],
    /// How many tests the oracle's narrowed decisions owe, at the decisions compared.
    tests: usize,
}

/// Judges one decision, `change`, of the oracle's `oracle` against the records' `records`, and adds what it finds to `tally`.
fn judge(
    change: &Change,
    (oracle, records): (&Answer, &Answer),
    explanations: &mut Explanations<'_>,
    paths: &Paths,
    tally: &mut Tally,
) {
    let before = (tally.differences.len(), tally.explained.len());
    if oracle.changed != records.changed {
        tally.differences.push(Difference::Changed(change.clone()));
        explanations.refuse(change, None);
    }
    match (&oracle.selected, &records.selected) {
        (Selected::Everything, Selected::Everything) => {}
        (Selected::Everything, Selected::Narrowed(_)) => {
            tally.differences.push(Difference::Narrowed(change.clone()));
            explanations.refuse(change, None);
        }
        (Selected::Narrowed(owed), Selected::Everything) => {
            tally.tests += owed.len();
            match explanations.cover(change, None) {
                Some(reason) => tally.explained.push(Explained {
                    change: change.clone(),
                    test: None,
                    reason,
                }),
                None => tally
                    .differences
                    .push(Difference::Everything(change.clone())),
            }
        }
        (Selected::Narrowed(owed), Selected::Narrowed(selected)) => {
            tally.tests += owed.len();
            narrowed(change, (owed, selected), explanations, paths, tally);
        }
    }
    let index = if tally.differences.len() > before.0 {
        2
    } else {
        usize::from(tally.explained.len() > before.1)
    };
    if let Some(count) = tally.counts.get_mut(index) {
        *count += 1;
    }
}

/// Judges the tests of two narrowed decisions of `change`: each that the records lack, then each that they add, each in the order of its path.
fn narrowed(
    change: &Change,
    (owed, selected): (&BTreeSet<usize>, &BTreeSet<usize>),
    explanations: &mut Explanations<'_>,
    paths: &Paths,
    tally: &mut Tally,
) {
    for (path, test) in by_path(owed.difference(selected), paths) {
        tally.differences.push(Difference::Lacks {
            change: change.clone(),
            test: path.to_owned(),
        });
        explanations.refuse(change, Some(test));
    }
    for (path, test) in by_path(selected.difference(owed), paths) {
        let path = path.to_owned();
        match explanations.cover(change, Some(test)) {
            Some(reason) => tally.explained.push(Explained {
                change: change.clone(),
                test: Some(path),
                reason,
            }),
            None => tally.differences.push(Difference::Extra {
                change: change.clone(),
                test: path,
            }),
        }
    }
}

/// Returns each of `tests` with its path from `paths`, in the order of the paths, so that a report never follows the order in which the files first named them.
fn by_path<'p>(tests: impl Iterator<Item = &'p usize>, paths: &'p Paths) -> Vec<(&'p str, usize)> {
    let mut named: Vec<(&str, usize)> = tests.map(|test| (paths.name(*test), *test)).collect();
    named.sort_unstable();
    named
}

/// Compares the records' decisions with the oracle's, as section 10 of `docs/spec/record.md` states, with each of `explanations` for what the records select beyond the oracle, and each test's path read from `paths`.
///
/// The comparison is over the oracle's decisions: each is equal, an
/// explained superset or unexplained, and a decision that the records alone
/// make changes no outcome. The differences are given decision by decision,
/// in the order of the oracle's changes, and the tests at a decision in the
/// order of their paths, then the explanations' own, in the order given; the
/// explained extras likewise. No order depends on the order of the files.
///
/// # Errors
///
/// A [`Failure`], whose exit is `2`, where the oracle could not make a
/// decision; else where the sides were given other recordings at a
/// decision that both answer; else where a side decided a working tree at
/// such a decision; else where no decision of the oracle's is
/// answered by a record.
pub fn compare(
    oracle: &Oracle,
    records: &Side,
    explanations: &[Explanation],
    paths: &Paths,
) -> Result<Comparison, Failure> {
    if !oracle.unmade.is_empty() {
        return Err(Failure::Unmade(oracle.unmade.clone()));
    }
    let both: Vec<(&Change, (&Answer, &Answer))> = oracle
        .decisions
        .iter()
        .filter_map(|(change, decided)| Some((change, (decided, records.get(change)?))))
        .collect();
    let recordings: Vec<Recordings> = both
        .iter()
        .filter(|(_, (oracle, records))| oracle.recording != records.recording)
        .map(|(change, (oracle, records))| Recordings {
            change: (*change).clone(),
            oracle: oracle.recording.clone(),
            records: records.recording.clone(),
        })
        .collect();
    if !recordings.is_empty() {
        return Err(Failure::Recordings(recordings));
    }
    let working: Vec<Change> = both
        .iter()
        .filter(|(_, (oracle, records))| oracle.working || records.working)
        .map(|(change, _)| (*change).clone())
        .collect();
    if !working.is_empty() {
        return Err(Failure::Working(working));
    }
    if both.is_empty() {
        return Err(Failure::NothingCompared);
    }
    let mut explanations = Explanations::of(explanations, paths);
    let mut tally = Tally::default();
    for change in oracle
        .decisions
        .keys()
        .filter(|change| !records.contains_key(*change))
    {
        tally.differences.push(Difference::Missing(change.clone()));
        explanations.refuse(change, None);
    }
    for (change, sides) in &both {
        judge(change, *sides, &mut explanations, paths, &mut tally);
    }
    tally
        .differences
        .sort_by(|one, other| changed(one).cmp(&changed(other)));
    tally.differences.extend(explanations.differences());
    let [equal, supersets, unexplained] = tally.counts;
    let outcome = if !tally.differences.is_empty() {
        Outcome::Unexplained {
            differences: tally.differences,
            explained: tally.explained,
        }
    } else if tally.explained.is_empty() {
        Outcome::Equal
    } else {
        Outcome::ExplainedSuperset {
            explained: tally.explained,
        }
    };
    Ok(Comparison {
        outcome,
        compared: both.len(),
        equal,
        supersets,
        unexplained,
        oracle_alone: oracle.decisions.len() - both.len(),
        records_alone: records
            .keys()
            .filter(|change| !oracle.decisions.contains_key(*change))
            .count(),
        tests: tally.tests,
    })
}

/// Returns the decision that a difference of the sides is at, by which its place in the report is kept; none for an explanation's.
fn changed(difference: &Difference) -> Option<&Change> {
    match difference {
        Difference::Missing(change)
        | Difference::Changed(change)
        | Difference::Narrowed(change)
        | Difference::Everything(change)
        | Difference::Lacks { change, .. }
        | Difference::Extra { change, .. } => Some(change),
        Difference::Unused(_) | Difference::Overreach(_) => None,
    }
}
