// SPDX-License-Identifier: MIT OR Apache-2.0
//! What an expression is once the fuel is spent or the depth passed: a
//! `str` where its form makes one, or a name whose every binding is one, a
//! loop's name where every item that it reads is one, so that a call that
//! names modules only by a string still reads what it is given. Reading so
//! makes no string and burns no fuel. The names that the expression reads,
//! through their bindings, are found once each, and which of them are a
//! `str` is solved for all together, from none upward, so that a name bound
//! to itself is one only where another of its bindings makes it so and the
//! answer does not depend on the order in which the names are met.

use std::collections::HashSet;

use ruff_python_ast::{Expr, Operator};

use super::{DEEPEST, Folder};
use crate::folded::scopes::{How, Name};

/// A name as the scope that binds it binds it.
type Key<'a> = (usize, Name<'a>);

impl<'a> Folder<'a, '_> {
    /// Returns whether `expression`, read in the scope at `scope`, is a
    /// `str` by its form alone, as the folding finds it with no fuel: a
    /// literal, an f-string, `+` with such an operand, `%`, `.format` or
    /// `.join` on such a template or separator, `str(…)` where the scope
    /// reads the builtin, a conditional of two such branches, a name that
    /// the file binds plainly to such an expression alone in each scope
    /// that may bind it, where nothing may bind it unseen, or a loop's name
    /// whose every item is such.
    pub(super) fn stringly(&self, expression: &'a Expr, scope: usize) -> bool {
        let mut names = Vec::new();
        self.names_in(expression, scope, 0, &mut names, &mut HashSet::new());
        let mut strings: HashSet<Key<'a>> = HashSet::new();
        loop {
            let found: Vec<Key<'a>> = names
                .iter()
                .filter(|key| !strings.contains(*key) && self.binds_a_str(key, &strings))
                .cloned()
                .collect();
            if found.is_empty() {
                break;
            }
            strings.extend(found);
        }
        self.spent(expression, scope, 0, &strings)
    }

    /// Keeps in `names` each name that `expression`, read in the scope at
    /// `scope`, reads, and each that their bindings read in turn, each once
    /// (`seen`), `depth` steps below the expression read, to [`DEEPEST`].
    fn names_in(
        &self,
        expression: &'a Expr,
        scope: usize,
        depth: usize,
        names: &mut Vec<Key<'a>>,
        seen: &mut HashSet<Key<'a>>,
    ) {
        if depth > DEEPEST {
            return;
        }
        let depth = depth + 1;
        let read = |expression: &'a Expr,
                    scope: usize,
                    names: &mut Vec<Key<'a>>,
                    seen: &mut HashSet<Key<'a>>| {
            self.names_in(expression, scope, depth, names, seen);
        };
        if let Expr::Name(name) = expression {
            for (binder, named) in self.scopes.binders(scope, name.id.as_str()) {
                let key = (binder, named);
                if !seen.insert(key.clone()) {
                    continue;
                }
                names.push(key.clone());
                for way in self.scopes.ways(binder, &key.1) {
                    if let How::Plain(value) = way {
                        read(value, binder, names, seen);
                    } else if let How::Each(each) = way
                        && let Some((items, scope)) = self.taken(*each)
                    {
                        for item in items {
                            read(item, scope, names, seen);
                        }
                    }
                }
            }
        } else if let Expr::BinOp(operation) = expression {
            read(&operation.left, scope, names, seen);
            read(&operation.right, scope, names, seen);
        } else if let Expr::Call(call) = expression
            && let Expr::Attribute(method) = &*call.func
        {
            read(&method.value, scope, names, seen);
        } else if let Expr::If(either) = expression {
            read(&either.body, scope, names, seen);
            read(&either.orelse, scope, names, seen);
        }
    }

    /// Returns whether the name `key` is a `str` in every way that its scope
    /// binds it, where each name of `strings` is one: plainly to a `str`, or
    /// by a loop whose every item is one; none where it may be bound unseen.
    fn binds_a_str(&self, (binder, named): &Key<'a>, strings: &HashSet<Key<'a>>) -> bool {
        let ways = self.scopes.ways(*binder, named);
        !self.scopes.unseen(*binder)
            && !ways.is_empty()
            && ways.iter().all(|way| match way {
                How::Plain(value) => self.spent(value, *binder, 0, strings),
                How::Each(each) => self.taken(*each).is_some_and(|(items, scope)| {
                    items
                        .into_iter()
                        .all(|item| self.spent(item, scope, 0, strings))
                }),
                How::Import(..) | How::Other => false,
            })
    }

    /// Returns what `stringly` says of `expression`, read in the scope at
    /// `scope`, `depth` steps below the expression first asked, to
    /// [`DEEPEST`], where the names of `strings` are each a `str` and no
    /// other name is.
    fn spent(
        &self,
        expression: &'a Expr,
        scope: usize,
        depth: usize,
        strings: &HashSet<Key<'a>>,
    ) -> bool {
        if depth > DEEPEST {
            return false;
        }
        let depth = depth + 1;
        if let Expr::Name(name) = expression {
            let binders = self.scopes.binders(scope, name.id.as_str());
            return !binders.is_empty() && binders.iter().all(|key| strings.contains(key));
        }
        if let Expr::BinOp(operation) = expression {
            let left = self.spent(&operation.left, scope, depth, strings);
            return match operation.op {
                Operator::Mod => left,
                Operator::Add => left || self.spent(&operation.right, scope, depth, strings),
                Operator::Sub
                | Operator::Mult
                | Operator::MatMult
                | Operator::Div
                | Operator::Pow
                | Operator::LShift
                | Operator::RShift
                | Operator::BitOr
                | Operator::BitXor
                | Operator::BitAnd
                | Operator::FloorDiv => false,
            };
        }
        if let Expr::Call(call) = expression {
            if let Expr::Attribute(method) = &*call.func
                && matches!(method.attr.id.as_str(), "format" | "join")
            {
                return self.spent(&method.value, scope, depth, strings);
            }
            return matches!(&*call.func, Expr::Name(called) if called.id.as_str() == "str")
                && self.scopes.given(scope, "str");
        }
        if let Expr::If(either) = expression {
            return self.spent(&either.body, scope, depth, strings)
                && self.spent(&either.orelse, scope, depth, strings);
        }
        matches!(expression, Expr::StringLiteral(_) | Expr::FString(_))
    }
}
