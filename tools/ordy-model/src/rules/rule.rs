// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule: its id, its form, its subject and its grain, a bound's two sides as two rules, the edges that a rule follows, and its universe (section 1 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use crate::graph::{Followed, Graph, Mechanism, PARENT_PACKAGE};
use crate::selector::Selector;

use super::universe::Universe;

/// A rule: an id, a form, the edges that it follows, and the files that it
/// judges (1.1, 1.2, 1.9, 1.10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// The rule's id; for a side of a bound, the bound's id, which the side
    /// completes (1.8).
    pub id: String,
    /// What the rule says.
    pub form: Form,
    /// The edges that the rule follows: up to its point, which its key
    /// `when` names, and of the mechanisms it names (1.9).
    pub followed: Followed,
    /// The files that the rule judges (1.10, 1.11, 1.18).
    pub universe: Universe,
}

/// What a forbid says that no member does (1.5, 1.13).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Forbids {
    /// Reach a file of the second set, by a route.
    Reaching,
    /// Name a file of the second set, by one hop: a forbid with
    /// `direct = true`.
    Naming,
}

/// The three forms of a rule (1.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Form {
    /// No member of `subject` reaches a file of `to` (1.5), or, with
    /// `direct = true`, names one (1.13).
    Forbid {
        /// The members.
        subject: Subject,
        /// The second set, which may hold `self` and `siblings(self)`.
        to: Selector,
        /// Whether the forbid judges what its members reach or what they
        /// name.
        forbids: Forbids,
        /// The set to avoid, where the forbid has one: a member breaches only
        /// by a route no step of which is in it (1.32).
        avoiding: Option<Selector>,
        /// What a forbid with `direct = true` lets through: each file of a
        /// grant's path that a file of its `to` names, as a unit's closure
        /// publishes to its consumers (13.5 of `docs/spec/rules.md`). A
        /// forbid on reaching holds none.
        granted: Vec<Grant>,
    },
    /// No two members of `subject` reach each other (1.6), or, with a set
    /// to avoid, by routes that take no step in it (1.32).
    Acyclic {
        /// The members.
        subject: Subject,
        /// The set to avoid, where the rule has one: two members breach
        /// only by routes there and back no step of which is in it (1.32).
        avoiding: Option<Selector>,
    },
    /// The count holds at most, or at least, `limit` files: for each member
    /// of `subject`, or once where there is none (1.7).
    Bound {
        /// The members, if the bound has any.
        subject: Option<Subject>,
        /// The set counted, which may hold `self` and `siblings(self)` where
        /// the bound has a subject.
        count: Selector,
        /// Which side of the limit the count must stay on.
        side: Side,
        /// The limit, a whole number of files.
        limit: usize,
    },
}

/// A grant of a forbid with `direct = true`: the files of `path` that the
/// files of `to` may name, which the forbid's second set holds for the
/// others (13.5 of `docs/spec/rules.md`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grant {
    /// The files granted.
    pub path: Selector,
    /// The files that may name them.
    pub to: Selector,
}

/// A rule's subject: a set, and the grain of its members (1.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subject {
    /// The set.
    pub set: Selector,
    /// The grain of the members.
    pub grain: Grain,
}

/// The grain of a subject's members (1.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grain {
    /// Each file of the set is a member, which holds itself.
    Files,
    /// Each unit that holds a file of the set is a member, which holds the
    /// files of the set that are in it.
    Units,
}

/// A side of a bound (1.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    /// The count holds at most as many files as the limit.
    Upper,
    /// The count holds at least as many files as the limit.
    Lower,
}

impl Rule {
    /// Returns the rules of a bound declared with an upper limit, a lower
    /// limit or both, following the edges that `followed` follows and
    /// judging the source files alone: one rule for each side given, the
    /// lower first (1.8).
    #[must_use]
    pub fn bound(
        id: &str,
        subject: Option<&Subject>,
        count: &Selector,
        at_least: Option<usize>,
        at_most: Option<usize>,
        followed: &Followed,
    ) -> Vec<Self> {
        [(Side::Lower, at_least), (Side::Upper, at_most)]
            .into_iter()
            .filter_map(|(side, limit)| {
                Some(Self {
                    id: id.to_owned(),
                    form: Form::Bound {
                        subject: subject.cloned(),
                        count: count.clone(),
                        side,
                        limit: limit?,
                    },
                    followed: followed.clone(),
                    universe: Universe::Sources,
                })
            })
            .collect()
    }

    /// Returns the rule **by imports**: the same rule following each
    /// mechanism that it follows but `parent package`, so that each of its
    /// routes takes no hop through a package's `__init__.py` alone (7.17).
    /// A rule that names no mechanism follows each label of an edge of
    /// `graphs` but that one. None of a forbid with `direct = true`, which
    /// follows import statements alone, nor of a rule of another form, nor
    /// of one that follows no edge by a parent package or none but those.
    #[must_use]
    pub fn by_imports(&self, graphs: [&Graph; 2]) -> Option<Self> {
        let Form::Forbid {
            forbids: Forbids::Reaching,
            ..
        } = self.form
        else {
            return None;
        };
        let named = match &self.followed.mechanisms {
            Some(named) if !named.is_empty() => named.clone(),
            Some(_) | None => graphs
                .iter()
                .flat_map(|graph| {
                    let edges = graph.edges().iter().map(|edge| edge.mechanism.clone());
                    let out = graph.externals().iter();
                    edges.chain(out.map(|edge| edge.means.mechanism().to_owned()))
                })
                .collect(),
        };
        if !named.contains(PARENT_PACKAGE) {
            return None;
        }
        let others: BTreeSet<Mechanism> = named
            .into_iter()
            .filter(|label| label != PARENT_PACKAGE)
            .collect();
        (!others.is_empty()).then(|| Self {
            followed: Followed {
                up_to: self.followed.up_to,
                mechanisms: Some(others),
            },
            ..self.clone()
        })
    }
}
