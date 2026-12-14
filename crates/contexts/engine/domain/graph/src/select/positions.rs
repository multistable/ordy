// SPDX-License-Identifier: MIT OR Apache-2.0
//! The positions of a selector, each with the sign of its place, read from the selector alone: the atoms that it names, the member in hand and its walks (4.4 and 1.23 of `docs/spec/rules.md`); and the selector with one atom replaced, as a question that names nothing offers it again (5.5 of `docs/spec/questions.md`).

use super::selector::{Call, Node, Operator, Routes, Selector};
use crate::kind::Kind;

/// A position of a selector: an atom, the member in hand, or a walk of the
/// graph's edges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Position<'s> {
    /// A path or a glob, from the codebase's top.
    Path(&'s str),
    /// A unit, by its name or by a glob.
    Unit(&'s str),
    /// An external package, by its dotted name.
    External(&'s str),
    /// Missing names, of a dotted name or every one.
    Missing(Option<&'s str>),
    /// A kind.
    Kind(Kind),
    /// `self`.
    Member,
    /// `siblings(self)`.
    Siblings,
    /// A reach, a dependents, an imports or an importers: a call that
    /// reads the graph's edges.
    Walk,
}

/// The sign of a position's place, against the selector's own (4.4 of
/// `docs/spec/rules.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    /// The selector's own: outside any second part of a difference and
    /// any set to avoid, or inside an even number of them.
    Same,
    /// The other: inside an odd number of them.
    Other,
}

impl Sign {
    /// Returns the other sign.
    #[must_use]
    pub const fn flipped(self) -> Self {
        match self {
            Self::Same => Self::Other,
            Self::Other => Self::Same,
        }
    }
}

impl Position<'_> {
    /// Returns the selector of this atom alone, so that the files that it
    /// names may be asked of a graph; none for the member in hand and for a
    /// walk, which are no atom.
    #[must_use]
    pub fn selector(&self) -> Option<Selector> {
        let node = match *self {
            Self::Path(path) => Node::Path(path.to_owned()),
            Self::Unit(name) => Node::Unit(name.to_owned()),
            Self::External(name) => Node::External(name.to_owned()),
            Self::Missing(name) => Node::Missing(name.map(str::to_owned)),
            Self::Kind(kind) => Node::Kind(kind),
            Self::Member | Self::Siblings | Self::Walk => return None,
        };
        Some(Selector::of_node(node))
    }
}

impl Selector {
    /// Returns each position of the selector, at any depth and in the order
    /// written, with the [`Sign`] of its place. A walk stands at the place
    /// of its call, and the positions of its set at the same place; those of
    /// the set that it avoids at the other sign.
    #[must_use]
    pub fn positions(&self) -> Vec<(Position<'_>, Sign)> {
        let mut positions = Vec::new();
        gather(self.node(), Sign::Same, &mut positions);
        positions
    }

    /// Returns the selector with its position at `at`, counted from 0 in
    /// the order of [`Selector::positions`], replaced by the atom `by`, the
    /// rest as it was; nothing where `at` is no atom's position, or `by`
    /// is no atom.
    #[must_use]
    pub fn replaced(&self, at: usize, by: Position<'_>) -> Option<Self> {
        let atom = by.selector()?;
        let mut seen = 0;
        let mut done = false;
        let node = replace(self.node(), at, atom.node(), &mut seen, &mut done);
        done.then(|| Self::of_node(node))
    }

    /// Returns whether the selector holds missing names, at any depth.
    #[must_use]
    pub fn holds_missing(&self) -> bool {
        self.positions()
            .iter()
            .any(|(position, _)| matches!(position, Position::Missing(_)))
    }

    /// Returns whether the selector holds missing names inside the set of a
    /// reach, a dependents, an imports or an importers, or a set that one
    /// avoids: where no walk asks of them (1.19 of
    /// `docs/spec/selector.md`).
    #[must_use]
    pub fn walks_missing(&self) -> bool {
        walks_missing(self.node())
    }

    /// Returns whether the selector holds `self` or `siblings(self)`, and so
    /// names a set only with a member in hand (4.3 of
    /// `docs/spec/selector.md`).
    #[must_use]
    pub fn names_a_member(&self) -> bool {
        self.positions()
            .iter()
            .any(|(position, _)| matches!(position, Position::Member | Position::Siblings))
    }
}

/// Returns whether `node` holds missing names inside a walk's set or a set
/// that one avoids.
fn walks_missing(node: &Node) -> bool {
    let held = |node: &Node| Selector::of_node(node.clone()).holds_missing();
    match node {
        Node::Operation(_, first, rest) => walks_missing(first) || rest.iter().any(walks_missing),
        Node::Call(Call::Reach(routes) | Call::Dependents(routes), set) => {
            held(set) || routes.avoiding.as_deref().is_some_and(held)
        }
        Node::Call(Call::Imports(_) | Call::Importers(_), set) => held(set),
        Node::Call(Call::Units | Call::Files, set) => walks_missing(set),
        Node::Path(_)
        | Node::Unit(_)
        | Node::External(_)
        | Node::Missing(_)
        | Node::Kind(_)
        | Node::Member
        | Node::Siblings => false,
    }
}

/// Returns `node` with the atom at the position `at` replaced by `by`,
/// counting each position as [`gather`] adds it from `seen` on, and
/// setting `done` where it was an atom's and was replaced.
fn replace(node: &Node, at: usize, by: &Node, seen: &mut usize, done: &mut bool) -> Node {
    match node {
        Node::Path(_)
        | Node::Unit(_)
        | Node::External(_)
        | Node::Missing(_)
        | Node::Kind(_)
        | Node::Member
        | Node::Siblings => {
            let here = *seen == at;
            *seen += 1;
            let atom = !matches!(node, Node::Member | Node::Siblings);
            if here && atom {
                *done = true;
                return by.clone();
            }
            node.clone()
        }
        Node::Operation(operator, first, rest) => {
            let first = replace(first, at, by, seen, done);
            let rest = rest
                .iter()
                .map(|one| replace(one, at, by, seen, done))
                .collect();
            Node::Operation(*operator, Box::new(first), rest)
        }
        Node::Call(call, set) => {
            if !matches!(call, Call::Units | Call::Files) {
                *seen += 1;
            }
            let set = Box::new(replace(set, at, by, seen, done));
            let mut avoiding_replaced = |routes: &Routes| Routes {
                when: routes.when,
                avoiding: routes
                    .avoiding
                    .as_deref()
                    .map(|avoided| Box::new(replace(avoided, at, by, seen, done))),
            };
            let call = match call {
                Call::Reach(routes) => Call::Reach(avoiding_replaced(routes)),
                Call::Dependents(routes) => Call::Dependents(avoiding_replaced(routes)),
                Call::Imports(_) | Call::Importers(_) | Call::Units | Call::Files => call.clone(),
            };
            Node::Call(call, set)
        }
    }
}

/// Adds the positions of `node` to `positions`, `sign` the sign of its place.
fn gather<'s>(node: &'s Node, sign: Sign, positions: &mut Vec<(Position<'s>, Sign)>) {
    match node {
        Node::Path(path) => positions.push((Position::Path(path), sign)),
        Node::Unit(name) => positions.push((Position::Unit(name), sign)),
        Node::External(name) => positions.push((Position::External(name), sign)),
        Node::Missing(name) => positions.push((Position::Missing(name.as_deref()), sign)),
        Node::Kind(kind) => positions.push((Position::Kind(*kind), sign)),
        Node::Member => positions.push((Position::Member, sign)),
        Node::Siblings => positions.push((Position::Siblings, sign)),
        Node::Operation(operator, first, rest) => {
            gather(first, sign, positions);
            let rest_sign = match operator {
                Operator::Union | Operator::Intersect => sign,
                Operator::Except => sign.flipped(),
            };
            for one in rest {
                gather(one, rest_sign, positions);
            }
        }
        Node::Call(call, set) => match call {
            Call::Reach(routes) | Call::Dependents(routes) => {
                positions.push((Position::Walk, sign));
                gather(set, sign, positions);
                if let Some(avoided) = &routes.avoiding {
                    gather(avoided, sign.flipped(), positions);
                }
            }
            Call::Imports(_) | Call::Importers(_) => {
                positions.push((Position::Walk, sign));
                gather(set, sign, positions);
            }
            Call::Units | Call::Files => gather(set, sign, positions),
        },
    }
}
