// SPDX-License-Identifier: MIT OR Apache-2.0
//! The positions of a selector, each with the sign of its place, read from the selector alone: the atoms that it names, the member in hand and its walks (4.4 and 1.23 of `docs/spec/rules.md`); and the selector with one atom replaced, and with each operand that repeats another written once, as a question that names nothing offers it again (5.5 of `docs/spec/questions.md`).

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

    /// Returns the selector with each operand that repeats another of its
    /// operation dropped, at any depth: of `union` and of `intersect`, one
    /// equal to an operand before it, the operands of an operand of the
    /// same operator counted as its own, since either reads alike however
    /// it is grouped; and of `except`, one after the first equal to another
    /// after the first, which the first is never compared with. An
    /// operation left with one operand is that operand. It names the same
    /// set on every graph.
    #[must_use]
    pub fn collapsed(&self) -> Self {
        Self::of_node(collapse(self.node()))
    }

    /// Returns whether the selector holds missing names, at any depth.
    #[must_use]
    pub fn holds_missing(&self) -> bool {
        self.positions()
            .iter()
            .any(|(position, _)| matches!(position, Position::Missing(_)))
    }

    /// Returns whether the selector holds units, at any depth: a unit, or
    /// the units of a set, inside a call, a set that a walk avoids and the
    /// files of a set too; whatever set the whole names.
    #[must_use]
    pub fn holds_units(&self) -> bool {
        holds_units(self.node())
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

/// Returns whether `node` holds a unit or the units of a set, at any depth.
fn holds_units(node: &Node) -> bool {
    match node {
        Node::Unit(_) | Node::Call(Call::Units, _) => true,
        Node::Operation(_, first, rest) => holds_units(first) || rest.iter().any(holds_units),
        Node::Call(Call::Reach(routes) | Call::Dependents(routes), set) => {
            holds_units(set) || routes.avoiding.as_deref().is_some_and(holds_units)
        }
        Node::Call(Call::Imports(_) | Call::Importers(_) | Call::Files, set) => holds_units(set),
        Node::Path(_)
        | Node::External(_)
        | Node::Missing(_)
        | Node::Kind(_)
        | Node::Member
        | Node::Siblings => false,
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
            Node::Operation(*operator, std::sync::Arc::new(first), rest)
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

/// Returns `node` with each operand that repeats another of its operation
/// dropped, as [`Selector::collapsed`] says.
fn collapse(node: &Node) -> Node {
    match node {
        Node::Path(_)
        | Node::Unit(_)
        | Node::External(_)
        | Node::Missing(_)
        | Node::Kind(_)
        | Node::Member
        | Node::Siblings => node.clone(),
        Node::Operation(operator, first, rest) => {
            let mut collapsed = collapse(first);
            let operands = rest.iter().flat_map(|one| spread(*operator, collapse(one)));
            for one in operands {
                if !repeats(*operator, &collapsed, &one) {
                    collapsed = Node::joined(*operator, collapsed, one);
                }
            }
            collapsed
        }
        Node::Call(call, set) => {
            let routes = |routes: &Routes| Routes {
                when: routes.when,
                avoiding: routes
                    .avoiding
                    .as_deref()
                    .map(|avoided| Box::new(collapse(avoided))),
            };
            let call = match call {
                Call::Reach(given) => Call::Reach(routes(given)),
                Call::Dependents(given) => Call::Dependents(routes(given)),
                Call::Imports(_) | Call::Importers(_) | Call::Units | Call::Files => call.clone(),
            };
            Node::Call(call, Box::new(collapse(set)))
        }
    }
}

/// Returns the operands that `node` gives an operation of `operator`: its
/// own, where both are of `union` or both of `intersect`, which read alike
/// however they are grouped; else `node` alone.
fn spread(operator: Operator, node: Node) -> Vec<Node> {
    let grouped = match operator {
        Operator::Union | Operator::Intersect => true,
        Operator::Except => false,
    };
    match node {
        Node::Operation(inner, first, rest) if grouped && inner == operator => {
            std::iter::once(std::sync::Arc::unwrap_or_clone(first))
                .chain(rest)
                .collect()
        }
        Node::Operation(..)
        | Node::Path(_)
        | Node::Unit(_)
        | Node::External(_)
        | Node::Missing(_)
        | Node::Kind(_)
        | Node::Member
        | Node::Siblings
        | Node::Call(..) => vec![node],
    }
}

/// Returns whether `one` repeats an operand of `node` read as an operation
/// of `operator`, a node of another kind its one operand: any operand of
/// `union` and of `intersect`, and one after the first of `except`, since
/// what the rest take away from is the first.
fn repeats(operator: Operator, node: &Node, one: &Node) -> bool {
    let (first, rest) = if let Node::Operation(inner, first, rest) = node
        && *inner == operator
    {
        (first.as_ref(), rest.as_slice())
    } else {
        (node, [].as_slice())
    };
    let first_counts = match operator {
        Operator::Union | Operator::Intersect => true,
        Operator::Except => false,
    };
    rest.contains(one) || (first_counts && first == one)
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
