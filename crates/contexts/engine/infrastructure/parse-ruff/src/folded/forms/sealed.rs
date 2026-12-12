// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether the globals that `exec` is given, whose `__builtins__` written
//! as a string is an empty dict, may give `__builtins__` again by another
//! key: one not written as a string may, unless its folding shows that it
//! cannot be `__builtins__`, a known text or a start that differs. A name
//! that `+=` grows, and binds otherwise only plainly, starts with what its
//! plain values start with, so that `"_fn"` grown by `+=` is never
//! `__builtins__`.

use fold::Shape;
use ruff_python_ast::{Expr, ExprDict};

use super::Folder;
use crate::folded::anchor::Folding;
use crate::folded::scopes::{Found, How};

/// The key that gives the code its builtins.
const BUILTINS: &str = "__builtins__";

impl<'a> Folder<'a, '_> {
    /// Returns whether a key of `globals`, read in the scope at `scope`,
    /// that is not written as a string may be `__builtins__`.
    pub(crate) fn may_give_builtins(&mut self, globals: &'a ExprDict, scope: usize) -> bool {
        globals.items.iter().any(|item| match &item.key {
            Some(Expr::StringLiteral(_)) | None => false,
            Some(key) => self.may_be_builtins(key, scope),
        })
    }

    /// Returns whether `key`, read in the scope at `scope`, may be
    /// `__builtins__`.
    fn may_be_builtins(&mut self, key: &'a Expr, scope: usize) -> bool {
        let Expr::Name(name) = key else {
            let ways = self.alternatives(key, scope);
            return ways.iter().any(may_be);
        };
        let Some(named) = self.scopes.named(scope, name.id.as_str()) else {
            return true;
        };
        let Found::In(binder) = self.scopes.lookup(scope, &named) else {
            return true;
        };
        let grown = self
            .scopes
            .grown
            .get(&(binder, named.clone()))
            .copied()
            .unwrap_or(0);
        let ways = self.scopes.ways(binder, &named);
        let others = ways.iter().filter(|way| matches!(way, How::Other)).count();
        if self.scopes.unseen(binder) || others != grown || ways.len() == grown {
            return true;
        }
        ways.iter().any(|way| match way {
            How::Plain(value) => {
                let values = self.alternatives(value, binder);
                if grown > 0 {
                    values.iter().any(may_start)
                } else {
                    values.iter().any(may_be)
                }
            }
            How::Import(..) | How::Each(_) => true,
            How::Other => false,
        })
    }
}

/// Returns whether `value` may be `__builtins__`.
fn may_be(value: &Folding) -> bool {
    value.start.is_some() || !value.text || value.rest.admits(BUILTINS)
}

/// Returns whether `value` may start a text that is `__builtins__`, as a
/// name that `+=` grows may.
fn may_start(value: &Folding) -> bool {
    if value.start.is_some() || !value.text {
        return true;
    }
    match value.rest.shape() {
        Shape::Nothing => false,
        Shape::Exact(text) => BUILTINS.starts_with(text),
        Shape::Several(texts) => texts.iter().any(|text| BUILTINS.starts_with(text.as_str())),
        Shape::Open { prefix, .. } => BUILTINS.starts_with(prefix),
        Shape::Anything => true,
    }
}
