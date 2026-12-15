// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sign of each position of a rule, and the rule's own sign (section 4 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use crate::selector::Selector;

use super::rule::{Form, Rule, Side};

/// The sign of a position: whether a larger set, or more edges, makes the
/// rule stricter or looser there (4.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sign {
    /// Larger is stricter.
    Positive,
    /// Larger is looser.
    Negative,
}

impl Sign {
    /// Returns the other sign: the sign of the second part of a difference.
    #[must_use]
    pub const fn flipped(self) -> Self {
        match self {
            Self::Positive => Self::Negative,
            Self::Negative => Self::Positive,
        }
    }
}

/// A rule's sign: on which graphs a rule kept on a graph stays kept (4.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holds {
    /// It reads the graph at positive positions alone: kept on a graph, it
    /// is kept on every graph of the same files with fewer edges.
    OnSmaller,
    /// It reads the graph at negative positions alone: kept on a graph, it
    /// is kept on every graph of the same files with more edges.
    OnLarger,
    /// It never reads the graph.
    OnBoth,
    /// It reads the graph at both signs, and neither is known.
    Unknown,
}

/// Returns the sign of `rule`, from the signs of the positions where it
/// reads the graph (4.2 to 4.5).
#[must_use]
pub fn holds(rule: &Rule) -> Holds {
    let mut signs = BTreeSet::new();
    let none = BTreeSet::new();
    match &rule.form {
        Form::Forbid {
            subject,
            to,
            avoiding,
            ..
        } => {
            signs.insert(Sign::Positive);
            let mut members = BTreeSet::new();
            reads(&subject.set, Sign::Positive, &none, &mut members);
            reads(to, Sign::Positive, &members, &mut signs);
            if let Some(avoided) = avoiding {
                reads(avoided, Sign::Negative, &none, &mut signs);
            }
            signs.extend(members);
        }
        Form::Acyclic { subject, avoiding } => {
            signs.insert(Sign::Positive);
            reads(&subject.set, Sign::Positive, &none, &mut signs);
            if let Some(avoided) = avoiding {
                reads(avoided, Sign::Negative, &none, &mut signs);
            }
        }
        Form::Bound {
            subject,
            count,
            side,
            ..
        } => {
            let mut members = BTreeSet::new();
            if let Some(subject) = subject {
                reads(&subject.set, Sign::Positive, &none, &mut members);
            }
            let at = match side {
                Side::Upper => Sign::Positive,
                Side::Lower => Sign::Negative,
            };
            reads(count, at, &members, &mut signs);
            signs.extend(members);
        }
    }
    match (
        signs.contains(&Sign::Positive),
        signs.contains(&Sign::Negative),
    ) {
        (true, false) => Holds::OnSmaller,
        (false, true) => Holds::OnLarger,
        (false, false) => Holds::OnBoth,
        (true, true) => Holds::Unknown,
    }
}

/// Adds to `signs` the sign of each place where `selector`, standing at
/// `sign`, reads the graph (4.4). `self` and `siblings(self)` read it where
/// the subject's set does, `members` giving those signs, each taken again
/// at the sign of the place where the name stands.
fn reads(selector: &Selector, sign: Sign, members: &BTreeSet<Sign>, signs: &mut BTreeSet<Sign>) {
    match selector {
        Selector::Paths(_)
        | Selector::Unit(_)
        | Selector::Kind(_)
        | Selector::External(_)
        | Selector::Missing(_) => {}
        Selector::Member | Selector::Siblings => {
            signs.extend(members.iter().map(|member| match sign {
                Sign::Positive => *member,
                Sign::Negative => member.flipped(),
            }));
        }
        Selector::Union(first, second) | Selector::Intersection(first, second) => {
            reads(first, sign, members, signs);
            reads(second, sign, members, signs);
        }
        Selector::Difference(first, second) => {
            reads(first, sign, members, signs);
            reads(second, sign.flipped(), members, signs);
        }
        Selector::Reach(set, own) | Selector::Dependents(set, own) => {
            signs.insert(sign);
            reads(set, sign, members, signs);
            if let Some(avoided) = &own.avoiding {
                reads(avoided, sign.flipped(), members, signs);
            }
        }
        Selector::Imports(set, _) | Selector::Importers(set, _) => {
            signs.insert(sign);
            reads(set, sign, members, signs);
        }
        Selector::Units(set) | Selector::Files(set) => reads(set, sign, members, signs),
    }
}
