// SPDX-License-Identifier: MIT OR Apache-2.0
//! Names the body of a `def` and the guard of a branch of an `if`, from the
//! text alone, and keeps each body and guard that something stands in once.
//! A pragma stands where the innermost statement whose lines hold its line
//! stands, and at the top level where no statement holds it: a statement's
//! lines run from its first to the line of its last token, a `def` or a
//! `class` from its first decorator, and a compound statement with its
//! bodies.
//!
//! A branch is read for types only where its test is `TYPE_CHECKING` as
//! `typing` or `typing_extensions` gives it: the name, where a statement
//! written earlier in the file imports it from one of the two under its
//! own name, or assigns it `False`, the name itself; or the attribute of a
//! name that a statement written earlier binds to one of the two by an
//! import, under the module's own name or another; each where no statement
//! before the test binds the name to anything else in the scope where
//! Python looks it up. An alias of the name is not followed, and neither
//! is a name `TYPE_CHECKING` that the file takes from elsewhere, nor the
//! attribute of a name bound to another module: such a branch is read as
//! any `if`, whose imports run.
//!
//! Where a spelling holds, scope by scope, is `spelled.rs`'s.
//!
//! A branch is a main guard where its `if` stands at the module's top level,
//! its test is, whole, `__name__ == "__main__"`, either way round, the text
//! in either quote, and no statement written before the `if` binds
//! `__name__` in the module's scope, as `spelled.rs` keeps it: a module whose
//! own statements make `__name__` the text runs that body while it loads.
//! An `elif` or an `else` of it is no main guard, and no other test is read
//! so, as `__name__ != "__main__"`, a comparison joined with `and`, or a
//! name rebound to the text.

use facts::{Body, Enclosure, Guard, Within};
use ruff_python_ast::{CmpOp, Expr, Identifier, Stmt};

use super::shape::{Shape, shape, span, start};
use super::spelled::{NAME, TYPE_CHECKING};
use super::statements::Walk;

impl Walk<'_> {
    /// Returns the body of the `def` named `name`: a method's where the
    /// nearest body around the statement is a class's, with or without
    /// guards between them, and a function's otherwise.
    pub(super) fn body_of(&self, name: &Identifier) -> Body {
        let name = name.id.to_string();
        let nearest = self
            .within
            .iter()
            .rev()
            .find_map(|(within, _)| match within {
                Within::Body(body) => Some(body),
                Within::Guard(_) => None,
            });
        match nearest {
            Some(Body::Class { .. }) => Body::Method { name },
            Some(Body::Function { .. } | Body::Method { .. }) | None => Body::Function { name },
        }
    }

    /// Returns the innermost body or guard around the statement being read,
    /// by its index among the enclosures, and none at the top level. Each
    /// body and guard around it that nothing stood in before is kept now,
    /// after the one that it stands in.
    pub(super) fn stands(&mut self) -> Option<u32> {
        let mut inside = None;
        for (within, kept) in &mut self.within {
            if kept.is_none() {
                let index = u32::try_from(self.found.enclosures.len()).ok();
                self.found.enclosures.push(Enclosure {
                    within: within.clone(),
                    inside,
                });
                *kept = index;
            }
            inside = *kept;
        }
        inside
    }

    /// Notes where `statement` starts, and gives each pragma on one of its
    /// lines the innermost body or guard around it. A statement is entered
    /// before those that it holds, so a statement inside it gives a pragma
    /// on one of its own lines its own place after it: the innermost
    /// statement decides.
    pub(super) fn enter(&mut self, statement: &Stmt) {
        self.statement = start(statement);
        if self.found.pragmas.is_empty() {
            return;
        }
        let spanned = span(statement);
        let first = self.lines.place(spanned.start).line;
        let last = self
            .lines
            .place(spanned.end.saturating_sub(1).max(spanned.start))
            .line;
        let pragmas = &self.found.pragmas;
        let from = pragmas.partition_point(|pragma| pragma.place.line < first);
        let to = pragmas.partition_point(|pragma| pragma.place.line <= last);
        if from < to {
            let within = self.stands();
            if let Some(places) = self.found.pragmas_within.get_mut(from..to) {
                places.fill(within);
            }
        }
    }
}

impl<'a> Walk<'a> {
    /// Reads `body`, a branch of an `if` whose test is `test`, or its `else`, in its guard, and returns the index that the guard is kept at, where something stands in it: a **named guard** too where the test names `TYPE_CHECKING` and is none of the two spellings.
    pub(super) fn branch(&mut self, test: Option<&Expr>, body: &'a [Stmt]) -> Option<u32> {
        let guard = test.map_or(Guard::If, |test| self.tested(test));
        let named = guard == Guard::If && test.is_some_and(names_checking);
        let kept = self.guarded(guard, body);
        self.found.named_guards.extend(kept.filter(|_| named));
        kept
    }

    /// Returns the guard of a branch of an `if` or an `elif` whose test is
    /// `test`: [`Guard::TypeChecking`] where the test is, whole, one of two
    /// spellings, and [`Guard::If`] otherwise.
    ///
    /// The two: the name `TYPE_CHECKING`, where a statement before it
    /// imports the name from `typing` or `typing_extensions` under its own
    /// name, or assigns it `False`; and the attribute `TYPE_CHECKING` of a
    /// name that a statement before it binds to one of the two by an
    /// import, as `typing.TYPE_CHECKING` after `import typing` and
    /// `t.TYPE_CHECKING` after `import typing as t`; each where, read from
    /// the test, the name is bound so, and to nothing else before it, as
    /// `spelled.rs` says. No other test is read so: not `not TYPE_CHECKING`,
    /// whose `else` runs, nor a comparison, a call, `and` or `or` with it,
    /// an alias of the name, a name that an assignment gives another value,
    /// nor a constant such as `False`.
    fn tested(&self, test: &Expr) -> Guard {
        let checking = match shape(test) {
            Shape::Name(name) => name.id.as_str() == TYPE_CHECKING && self.spelled.spells_name(),
            Shape::Attribute(attribute) => {
                attribute.attr.id.as_str() == TYPE_CHECKING && self.typing(&attribute.value)
            }
            Shape::Item(_)
            | Shape::Call(_)
            | Shape::Text(_)
            | Shape::Several(_)
            | Shape::Set(_)
            | Shape::Starred(_)
            | Shape::Joined(_)
            | Shape::Other => false,
        };
        if checking {
            Guard::TypeChecking
        } else {
            Guard::If
        }
    }

    /// Returns whether `module` is a name that a statement read so far
    /// binds to one of the two modules by an import.
    fn typing(&self, module: &Expr) -> bool {
        match shape(module) {
            Shape::Name(name) => self.spelled.spells_module(name.id.as_str()),
            Shape::Attribute(_)
            | Shape::Item(_)
            | Shape::Call(_)
            | Shape::Text(_)
            | Shape::Several(_)
            | Shape::Set(_)
            | Shape::Starred(_)
            | Shape::Joined(_)
            | Shape::Other => false,
        }
    }
}

/// Returns whether `test` is, whole, the name `TYPE_CHECKING` or an attribute so named, of any value.
fn names_checking(test: &Expr) -> bool {
    let name = test.as_name_expr().map(|name| &name.id);
    let attribute = test.as_attribute_expr().map(|attribute| &attribute.attr.id);
    name.or(attribute)
        .is_some_and(|name| name.as_str() == TYPE_CHECKING)
}

/// Returns whether `test`, the test of an `if`, is the main guard's:
/// `__name__ == "__main__"` or `"__main__" == __name__`, whole, the text a
/// plain string in either quote.
pub(super) fn main_test(test: &Expr) -> bool {
    let Expr::Compare(compare) = test else {
        return false;
    };
    let ([CmpOp::Eq], [left, right]) = (&*compare.ops, &*compare.operands) else {
        return false;
    };
    let dunder =
        |side: &Expr| matches!(shape(side), Shape::Name(written) if written.id.as_str() == NAME);
    let program = |side: &Expr| matches!(shape(side), Shape::Text(literal) if literal.value.to_str() == "__main__");
    (dunder(left) && program(right)) || (program(left) && dunder(right))
}
