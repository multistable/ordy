// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a rule holds missing names that this version reads nowhere but in the second set of a forbid with `direct = true` (1.38 of `docs/spec/rules.md`, 1.19 of `docs/spec/selector.md`).

use crate::selector::Selector;

use super::rule::{Forbids, Form, Rule};

/// Where a refused rule holds missing names, which is why it is refused: a
/// missing name is reached by no route, and this version asks no route of
/// one (1.38). A universe that holds one is refused where it is read, as
/// [`super::Plain::of`] refuses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Misplaced {
    /// In the rule's subject.
    Subject,
    /// In the second set of a forbid that judges what its members reach.
    Reaching,
    /// In a forbid's set to avoid.
    Avoiding,
    /// In a bound's count.
    Count,
    /// In the argument of a reach, a dependents, an imports or an
    /// importers, wherever it stands.
    Walk,
}

impl Rule {
    /// Returns whether the rule holds missing names in any of its sets.
    #[must_use]
    pub fn holds_missing(&self) -> bool {
        let sets = match &self.form {
            Form::Forbid {
                subject,
                to,
                avoiding,
                ..
            } => vec![Some(&subject.set), Some(to), avoiding.as_ref()],
            Form::Acyclic { subject, avoiding } => vec![Some(&subject.set), avoiding.as_ref()],
            Form::Bound { subject, count, .. } => {
                vec![subject.as_ref().map(|subject| &subject.set), Some(count)]
            }
        };
        sets.into_iter().flatten().any(holds_missing)
    }

    /// Returns where the rule holds missing names that this version does
    /// not read there, the first in the order of [`Misplaced`] that it
    /// does; none where it holds them only in the second set of a forbid
    /// with `direct = true`, outside every argument of a reach, a
    /// dependents, an imports and an importers.
    #[must_use]
    pub fn misplaced(&self) -> Option<Misplaced> {
        let (subject, to, avoiding, count) = match &self.form {
            Form::Forbid {
                subject,
                to,
                forbids,
                avoiding,
                ..
            } => {
                let reaching = matches!(forbids, Forbids::Reaching).then_some(to);
                (Some(&subject.set), reaching, avoiding.as_ref(), None)
            }
            Form::Acyclic { subject, avoiding } => {
                (Some(&subject.set), None, avoiding.as_ref(), None)
            }
            Form::Bound { subject, count, .. } => (
                subject.as_ref().map(|subject| &subject.set),
                None,
                None,
                Some(count),
            ),
        };
        let holds = |set: Option<&Selector>| set.is_some_and(holds_missing);
        let walked = match &self.form {
            Form::Forbid { to, .. } => walks_missing(to),
            Form::Acyclic { .. } | Form::Bound { .. } => false,
        };
        [
            (holds(subject), Misplaced::Subject),
            (holds(to), Misplaced::Reaching),
            (holds(avoiding), Misplaced::Avoiding),
            (holds(count), Misplaced::Count),
            (walked, Misplaced::Walk),
        ]
        .into_iter()
        .find_map(|(held, place)| held.then_some(place))
    }
}

/// Returns whether `set` holds missing names, at any depth.
fn holds_missing(set: &Selector) -> bool {
    match set {
        Selector::Missing(_) => true,
        Selector::Paths(_)
        | Selector::Unit(_)
        | Selector::Kind(_)
        | Selector::External(_)
        | Selector::Member
        | Selector::Siblings => false,
        Selector::Union(first, second)
        | Selector::Intersection(first, second)
        | Selector::Difference(first, second) => holds_missing(first) || holds_missing(second),
        Selector::Reach(part, own) | Selector::Dependents(part, own) => {
            holds_missing(part) || own.avoiding.as_deref().is_some_and(holds_missing)
        }
        Selector::Imports(part, _)
        | Selector::Importers(part, _)
        | Selector::Units(part)
        | Selector::Files(part) => holds_missing(part),
    }
}

/// Returns whether `set` holds missing names inside the argument of a
/// reach, a dependents, an imports or an importers, or a set that one
/// avoids.
fn walks_missing(set: &Selector) -> bool {
    match set {
        Selector::Paths(_)
        | Selector::Unit(_)
        | Selector::Kind(_)
        | Selector::External(_)
        | Selector::Missing(_)
        | Selector::Member
        | Selector::Siblings => false,
        Selector::Union(first, second)
        | Selector::Intersection(first, second)
        | Selector::Difference(first, second) => walks_missing(first) || walks_missing(second),
        Selector::Reach(part, own) | Selector::Dependents(part, own) => {
            holds_missing(part) || own.avoiding.as_deref().is_some_and(holds_missing)
        }
        Selector::Imports(part, _) | Selector::Importers(part, _) => holds_missing(part),
        Selector::Units(part) | Selector::Files(part) => walks_missing(part),
    }
}
