// SPDX-License-Identifier: MIT OR Apache-2.0
//! A selector's outline, what it is at its top: the atom that it is, or a union or an `except` with its operands, so that a writer of another form reads what a selector says without its text.

use super::selector::{Node, Operator, Selector};

/// What a selector is at its top.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outline<'s> {
    /// A path or a glob, from the codebase's top.
    Path(&'s str),
    /// A unit, by its name or by a glob over names.
    Unit(&'s str),
    /// An external package, by its dotted name.
    External(&'s str),
    /// The member in hand, `self`.
    Member,
    /// The others than the member in hand, `siblings(self)`.
    Siblings,
    /// A union: its operands, in their order, none of them a union.
    Union(Vec<Selector>),
    /// What the first names less what the second names: an `except`, whose
    /// second is the union of every operand taken out.
    Except(Selector, Selector),
    /// Anything else: a kind, missing names, an intersection or a call.
    Other,
}

impl Selector {
    /// Returns what the selector is at its top.
    ///
    /// # Examples
    ///
    /// ```
    /// use ordy_graph::{Selector, Outline};
    ///
    /// let selector = Selector::read("(//shop/a union //shop/b) except ext:requests", "")?;
    ///
    /// let Outline::Except(kept, taken) = selector.outline() else {
    ///     return Ok(());
    /// };
    /// assert_eq!(kept.to_string(), "//shop/a union //shop/b");
    /// assert_eq!(taken.outline(), Outline::External("requests"));
    /// # Ok::<(), ordy_graph::Refusal>(())
    /// ```
    #[must_use]
    pub fn outline(&self) -> Outline<'_> {
        match self.node() {
            Node::Path(path) => Outline::Path(path),
            Node::Unit(name) => Outline::Unit(name),
            Node::External(name) => Outline::External(name),
            Node::Member => Outline::Member,
            Node::Siblings => Outline::Siblings,
            Node::Operation(Operator::Union, first, rest) => {
                let mut operands = Vec::new();
                united(first, &mut operands);
                for operand in rest {
                    united(operand, &mut operands);
                }
                Outline::Union(operands)
            }
            Node::Operation(Operator::Except, first, rest) => {
                let kept = Self::of_node(Node::clone(first));
                let mut taken = rest.iter().map(|node| Self::of_node(node.clone()));
                // An operation holds an operand after its first: none is
                // made of one alone.
                taken.next().map_or(Outline::Other, |one| {
                    Outline::Except(kept, taken.fold(one, Self::or))
                })
            }
            Node::Operation(Operator::Intersect, ..)
            | Node::Missing(_)
            | Node::Kind(_)
            | Node::Call(..) => Outline::Other,
        }
    }
}

/// Adds to `operands` the operands of the union that `node` is, each of a
/// union within it in its place, or `node` itself where it is no union.
fn united(node: &Node, operands: &mut Vec<Selector>) {
    match node {
        Node::Operation(Operator::Union, first, rest) => {
            united(first, operands);
            for operand in rest {
                united(operand, operands);
            }
        }
        Node::Operation(Operator::Intersect | Operator::Except, ..)
        | Node::Path(_)
        | Node::Unit(_)
        | Node::External(_)
        | Node::Missing(_)
        | Node::Kind(_)
        | Node::Member
        | Node::Siblings
        | Node::Call(..) => operands.push(Selector::of_node(node.clone())),
    }
}
