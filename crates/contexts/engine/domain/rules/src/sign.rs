// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule's sign: on which graphs a rule kept on a graph stays kept, from the signs of the places where it reads the graph (section 4 of `docs/spec/rules.md`).

use graph::{Position, Selector, Sign};

use crate::rule::{Form, Rule};

/// A rule's sign: on which graphs a rule kept on a graph stays kept (4.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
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

/// The signs at which something reads the graph: at a positive place, at a
/// negative one, or both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Reads {
    /// Whether it reads the graph at a positive place.
    positive: bool,
    /// Whether it reads the graph at a negative place.
    negative: bool,
}

impl Reads {
    /// Returns these signs taken at a place of `sign`: as they are at the
    /// selector's own, each the other at the other.
    const fn at(self, sign: Sign) -> Self {
        match sign {
            Sign::Same => self,
            Sign::Other => Self {
                positive: self.negative,
                negative: self.positive,
            },
        }
    }

    /// Returns the signs of both.
    const fn and(self, other: Self) -> Self {
        Self {
            positive: self.positive || other.positive,
            negative: self.negative || other.negative,
        }
    }
}

/// Reading at a positive place alone: where a forbid and an acyclic rule
/// read what their members reach or name (4.3).
const POSITIVE: Reads = Reads {
    positive: true,
    negative: false,
};

/// Returns the sign of `rule`, from the signs of the places where it reads
/// the graph (4.2 to 4.5): the subject and the second set stand at
/// positive places, and so does the reading of what a member reaches or
/// names; a forbid's set to avoid stands at a negative place (4.4);
/// `self` and `siblings(self)` read the graph where the subject does, at
/// the sign of the place where they stand (4.7).
#[must_use]
pub fn holds(rule: &Rule) -> Holds {
    let members = reads(&rule.form.subject().set, Reads::default());
    let avoided = rule.form.avoiding().map_or_else(Reads::default, |set| {
        reads(set, Reads::default()).at(Sign::Other)
    });
    let reads = match &rule.form {
        Form::Forbid { to, .. } => POSITIVE.and(members).and(reads(to, members)).and(avoided),
        Form::Acyclic { .. } => POSITIVE.and(members).and(avoided),
    };
    match (reads.positive, reads.negative) {
        (true, false) => Holds::OnSmaller,
        (false, true) => Holds::OnLarger,
        (false, false) => Holds::OnBoth,
        (true, true) => Holds::Unknown,
    }
}

/// Returns the signs at which `selector`, standing at a positive place,
/// reads the graph (4.4): each walk at the sign of its place, and each
/// `self` and `siblings(self)` the signs `members` of the subject, taken at
/// the sign of its place.
fn reads(selector: &Selector, members: Reads) -> Reads {
    selector.positions().into_iter().fold(
        Reads::default(),
        |found, (position, sign)| match position {
            Position::Walk => found.and(POSITIVE.at(sign)),
            Position::Member | Position::Siblings => found.and(members.at(sign)),
            Position::Path(_)
            | Position::Unit(_)
            | Position::External(_)
            | Position::Missing(_)
            | Position::Kind(_) => found,
        },
    )
}
