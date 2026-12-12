// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each name that `+=` grows, kept for the reading of a key that may give
//! `exec` its builtins (`forms/sealed.rs`): a name grown so starts with what
//! its plain values start with.

use ruff_python_ast::{Expr, Operator, StmtAugAssign};

use super::Gather;

impl<'a> Gather<'a> {
    /// Keeps the name that `assign`, in the scope at `scope`, grows, where
    /// it is `name += …`.
    pub(super) fn grows(&mut self, assign: &'a StmtAugAssign, scope: usize) {
        if let (Expr::Name(name), Operator::Add) = (&*assign.target, assign.op) {
            self.grown.push((scope, name.id.as_str()));
        }
    }
}
