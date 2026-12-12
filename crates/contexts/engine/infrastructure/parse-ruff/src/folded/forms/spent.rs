// SPDX-License-Identifier: MIT OR Apache-2.0
//! What an expression is once the fuel is spent or the depth passed: a
//! `str` where its form makes one, or a name whose every binding is one, a
//! loop's name where every item that it reads is one, so that a call that
//! names modules only by a string still reads what it is given. Reading so
//! makes no string and burns no fuel; each name is read once, and a name
//! met again while its own bindings are read is no string.

use std::collections::HashMap;

use ruff_python_ast::{Expr, Operator};

use super::{DEEPEST, Folder};
use crate::folded::scopes::{How, Name};

/// The names that a reading of `str`s is following, by the scope that
/// binds each, and the answer for each name once read.
#[derive(Default)]
struct Read<'a> {
    /// The names whose bindings are being read.
    open: Vec<(usize, Name<'a>)>,
    /// Whether each name read is a `str`.
    known: HashMap<(usize, Name<'a>), bool>,
}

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
        self.spent(expression, scope, 0, &mut Read::default())
    }

    /// Returns what `stringly` says of `expression`, read in the scope at
    /// `scope`, `depth` steps below the expression first asked, to
    /// [`DEEPEST`], with `read` the names followed so far.
    fn spent(&self, expression: &'a Expr, scope: usize, depth: usize, read: &mut Read<'a>) -> bool {
        if depth > DEEPEST {
            return false;
        }
        let depth = depth + 1;
        if let Expr::Name(name) = expression {
            let binders = self.scopes.binders(scope, name.id.as_str());
            return !binders.is_empty()
                && binders
                    .into_iter()
                    .all(|(binder, named)| self.named(binder, named, depth, read));
        }
        if let Expr::BinOp(operation) = expression {
            let left = self.spent(&operation.left, scope, depth, read);
            return match operation.op {
                Operator::Mod => left,
                Operator::Add => left || self.spent(&operation.right, scope, depth, read),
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
                return self.spent(&method.value, scope, depth, read);
            }
            return matches!(&*call.func, Expr::Name(called) if called.id.as_str() == "str")
                && self.scopes.given(scope, "str");
        }
        if let Expr::If(either) = expression {
            return self.spent(&either.body, scope, depth, read)
                && self.spent(&either.orelse, scope, depth, read);
        }
        matches!(expression, Expr::StringLiteral(_) | Expr::FString(_))
    }

    /// Returns whether `named`, as the scope at `binder` binds it, is a
    /// `str` in every way that it binds it: plainly to a `str`, or by a loop
    /// whose every item is one; none where it may be bound unseen, and no
    /// `str` where it is met again while its own bindings are read.
    fn named(&self, binder: usize, named: Name<'a>, depth: usize, read: &mut Read<'a>) -> bool {
        let key = (binder, named);
        if let Some(answer) = read.known.get(&key) {
            return *answer;
        }
        if read.open.contains(&key) {
            return false;
        }
        let ways = self.scopes.ways(binder, &key.1);
        if self.scopes.unseen(binder) || ways.is_empty() {
            return false;
        }
        read.open.push(key.clone());
        let answer = ways.iter().all(|way| match way {
            How::Plain(value) => self.spent(value, binder, depth, read),
            How::Each(each) => self.taken(*each).is_some_and(|(items, scope)| {
                items
                    .into_iter()
                    .all(|item| self.spent(item, scope, depth, read))
            }),
            How::Import(..) | How::Other => false,
        });
        read.open.pop();
        read.known.insert(key, answer);
        answer
    }
}
