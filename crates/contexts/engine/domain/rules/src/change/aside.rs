// SPDX-License-Identifier: MIT OR Apache-2.0
//! What declarations set aside of one rule of a check: the cut that its exceptions give it on the head and on each graph of the base, and the ends of each of its accepts, which takes on the head's breaches that it names (section 16 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use graph::{Base, Cut, Head};

use crate::breach::{Forbidden, Identity, Member};
use crate::compare::State;

/// What declarations set aside of one rule: the imports that its
/// exceptions mask on each graph, and the breaches of the head that its
/// accepts take on.
#[derive(Clone, Debug)]
pub struct Aside {
    /// The cut of its exceptions on the head.
    pub head: Cut<Head>,
    /// Its cut on each graph of the base, in their order; none past the end.
    pub bases: Vec<Cut<Base>>,
    /// The ends of each of its accepts, in their order.
    pub accepts: Vec<Accept>,
    /// Where a standing `debt` exception masks an import of it, the cut of
    /// its other exceptions, on the head and on each graph of the base:
    /// what the standing `debt` exceptions hide is read against it, and may
    /// only shrink (16.2 of `docs/spec/rules.md`).
    pub free: Option<(Cut<Head>, Vec<Cut<Base>>)>,
}

impl Default for Aside {
    fn default() -> Self {
        Self {
            head: Cut::of([]),
            bases: Vec::new(),
            accepts: Vec::new(),
            free: None,
        }
    }
}

impl Aside {
    /// Returns its cut on the graph of the base at `at`, none where it has
    /// none there.
    pub(super) fn base(&self, at: usize) -> Cut<Base> {
        self.bases.get(at).cloned().unwrap_or_else(|| Cut::of([]))
    }
}

/// The ends of one accept, as a breach's identity names them: the members
/// that its first end names, and what its second names (16.5 of
/// `docs/spec/rules.md`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Accept {
    /// The members that its first end names: files by their paths and
    /// units by their names.
    pub members: BTreeSet<String>,
    /// What its second end names: files by their paths and units by their
    /// names, external packages by their dotted names, and missing names.
    pub seconds: BTreeSet<String>,
    /// Whether the base declares it too, with the same rule and ends: then
    /// it takes on only the breaches that the base owes (16.6 of
    /// `docs/spec/rules.md`).
    pub standing: bool,
}

impl Accept {
    /// Returns whether it takes on the breach of `identity`: a forbid's
    /// whose member its first end names and whose file, package or missing
    /// name its second does; an acyclic rule's whose one member its first
    /// end names and whose other its second does, in either order.
    #[must_use]
    pub fn takes(&self, identity: &Identity) -> bool {
        match identity {
            Identity::Forbid {
                member, reached, ..
            } => {
                let second = match reached {
                    Forbidden::File(name) | Forbidden::Package(name) | Forbidden::Missing(name) => {
                        name
                    }
                };
                self.members.contains(name(member)) && self.seconds.contains(second)
            }
            Identity::Acyclic { first, second, .. } => {
                let (first, second) = (name(first), name(second));
                (self.members.contains(first) && self.seconds.contains(second))
                    || (self.members.contains(second) && self.seconds.contains(first))
            }
        }
    }

    /// Returns whether it takes on the breach of `identity`, which stands
    /// `stood` with no accept, owed where the base holds it and else new:
    /// one whose two ends it names, and, of an accept that the base declares
    /// too, one that the base owes, so that a standing accept takes on no
    /// breach that the change adds (16.6 of `docs/spec/rules.md`).
    #[must_use]
    pub fn applies(&self, identity: &Identity, stood: State) -> bool {
        (stood == State::Owed || !self.standing) && self.takes(identity)
    }
}

/// Returns the name of `member`.
fn name(member: &Member) -> &str {
    match member {
        Member::File(name) | Member::Unit(name) => name,
    }
}
