// SPDX-License-Identifier: MIT OR Apache-2.0
//! What an expression is once the fuel is spent or the depth passed: a
//! `str` where its form makes one, or a name whose every binding is one,
//! so that a call that names modules only by a string still reads what it
//! is given. Reading so makes no string and burns no fuel.

use ruff_python_ast::{Expr, Operator};

use super::{DEEPEST, Folder};
use crate::folded::scopes::How;

impl<'a> Folder<'a, '_> {
    /// Returns whether `expression`, read in the scope at `scope`, is a
    /// `str` by its form alone, as the folding finds it with no fuel: a
    /// literal, an f-string, `+` with such an operand, `%`, `.format` or
    /// `.join` on such a template or separator, `str(…)` where the scope
    /// reads the builtin, a conditional of two such branches, or a name
    /// that the file binds plainly to such an expression alone, in each
    /// scope that may bind it, where nothing may bind it unseen; `depth`
    /// steps below the expression first asked, to [`DEEPEST`].
    pub(super) fn stringly(&self, expression: &'a Expr, scope: usize, depth: usize) -> bool {
        if depth > DEEPEST {
            return false;
        }
        let depth = depth + 1;
        if let Expr::Name(name) = expression {
            let binders = self.scopes.binders(scope, name.id.as_str());
            return !binders.is_empty()
                && binders.iter().all(|(binder, named)| {
                    let ways = self.scopes.ways(*binder, named);
                    !self.scopes.unseen(*binder)
                        && !ways.is_empty()
                        && ways.iter().all(|way| {
                            matches!(way, How::Plain(value) if self.stringly(value, *binder, depth))
                        })
                });
        }
        if let Expr::BinOp(operation) = expression {
            let left = self.stringly(&operation.left, scope, depth);
            return match operation.op {
                Operator::Mod => left,
                Operator::Add => left || self.stringly(&operation.right, scope, depth),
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
                return self.stringly(&method.value, scope, depth);
            }
            return matches!(&*call.func, Expr::Name(called) if called.id.as_str() == "str")
                && self.scopes.given(scope, "str");
        }
        if let Expr::If(either) = expression {
            return self.stringly(&either.body, scope, depth)
                && self.stringly(&either.orelse, scope, depth);
        }
        matches!(expression, Expr::StringLiteral(_) | Expr::FString(_))
    }
}
