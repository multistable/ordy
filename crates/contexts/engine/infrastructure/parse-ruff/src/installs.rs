// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether a module installs names at load: whether its text writes,
//! anywhere in it, to `sys.modules`, `sys.meta_path` or `sys.path_hooks`
//! (2.62 of `docs/spec/graph.md`).
//!
//! A write is an assignment to an item of one, an augmented assignment to
//! one or to an item of it, or a call of its `setdefault`, `update`,
//! `__setitem__`, `append`, `insert` or `extend`. One is reached as an
//! attribute of a name that the module binds to `sys` by `import sys`, or
//! as a name that it binds to one of the three, by `from sys import` or by
//! an assignment from such an attribute; in any scope, since a function
//! that the module calls while it loads may write too. What is not seen: a
//! write through a name bound in a way that this does not read, as
//! `getattr(sys, "modules")`, `importlib`'s own functions, or a hook that a
//! file outside the codebase installs.
//!
//! The names are read from the statements alone, since no expression holds
//! a statement; and a module that binds no name to `sys` nor to one of the
//! three reaches none of them, so its writes are not looked for.

use std::collections::BTreeSet;

use ruff_python_ast::visitor::{Visitor, walk_expr, walk_stmt};
use ruff_python_ast::{Expr, Stmt};

/// The lists of `sys` whose writes install names.
const HOOKS: [&str; 3] = ["modules", "meta_path", "path_hooks"];

/// The methods whose calls write to one of [`HOOKS`].
const WRITERS: [&str; 6] = [
    "setdefault",
    "update",
    "__setitem__",
    "append",
    "insert",
    "extend",
];

/// Returns whether the module whose statements are `statements` installs
/// names at load.
pub(crate) fn installs(statements: &[Stmt]) -> bool {
    let mut names = Names::default();
    for statement in statements {
        names.visit_stmt(statement);
    }
    if names.sys.is_empty() && names.imported.is_empty() {
        return false;
    }
    let mut hooks = Hooks {
        names: &names,
        bound: BTreeSet::new(),
    };
    for statement in statements {
        hooks.visit_stmt(statement);
    }
    let mut writes = Writes {
        names: &names,
        hooks: &hooks.bound,
        found: false,
    };
    for statement in statements {
        writes.visit_stmt(statement);
    }
    writes.found
}

/// The names that a module binds to `sys`, and to one of [`HOOKS`] by
/// `from sys import`.
#[derive(Default)]
struct Names {
    /// The names bound to `sys`.
    sys: BTreeSet<String>,
    /// The names bound to one of [`HOOKS`] by `from sys import`.
    imported: BTreeSet<String>,
}

impl<'a> Visitor<'a> for Names {
    fn visit_stmt(&mut self, statement: &'a Stmt) {
        match statement {
            Stmt::Import(import) => {
                for alias in import
                    .names
                    .iter()
                    .filter(|alias| alias.name.as_str() == "sys")
                {
                    let name = alias.asname.as_ref().unwrap_or(&alias.name);
                    self.sys.insert(name.as_str().to_owned());
                }
            }
            Stmt::ImportFrom(import)
                if import.level == 0
                    && import
                        .module
                        .as_ref()
                        .is_some_and(|module| module.as_str() == "sys") =>
            {
                for alias in &import.names {
                    if HOOKS.contains(&alias.name.as_str()) {
                        let name = alias.asname.as_ref().unwrap_or(&alias.name);
                        self.imported.insert(name.as_str().to_owned());
                    }
                }
            }
            Stmt::FunctionDef(_)
            | Stmt::ClassDef(_)
            | Stmt::Return(_)
            | Stmt::Delete(_)
            | Stmt::TypeAlias(_)
            | Stmt::Assign(_)
            | Stmt::AugAssign(_)
            | Stmt::AnnAssign(_)
            | Stmt::For(_)
            | Stmt::While(_)
            | Stmt::If(_)
            | Stmt::With(_)
            | Stmt::Match(_)
            | Stmt::Raise(_)
            | Stmt::Try(_)
            | Stmt::Assert(_)
            | Stmt::ImportFrom(_)
            | Stmt::Global(_)
            | Stmt::Nonlocal(_)
            | Stmt::Expr(_)
            | Stmt::Pass(_)
            | Stmt::Break(_)
            | Stmt::Continue(_)
            | Stmt::IpyEscapeCommand(_) => walk_stmt(self, statement),
        }
    }

    // A name is bound to `sys` or to a hook by a statement alone, and no
    // expression holds a statement.
    fn visit_expr(&mut self, _: &'a Expr) {}
}

impl Names {
    /// Returns whether `expression` is one of [`HOOKS`]: an attribute of a
    /// name bound to `sys`, or a name in `hooks`.
    fn hook(&self, expression: &Expr, hooks: &BTreeSet<String>) -> bool {
        match expression {
            Expr::Attribute(attribute) => {
                HOOKS.contains(&attribute.attr.as_str())
                    && matches!(&*attribute.value, Expr::Name(name) if self.sys.contains(name.id.as_str()))
            }
            Expr::Name(name) => {
                self.imported.contains(name.id.as_str()) || hooks.contains(name.id.as_str())
            }
            Expr::BoolOp(_)
            | Expr::Named(_)
            | Expr::BinOp(_)
            | Expr::UnaryOp(_)
            | Expr::Lambda(_)
            | Expr::If(_)
            | Expr::Dict(_)
            | Expr::Set(_)
            | Expr::ListComp(_)
            | Expr::SetComp(_)
            | Expr::DictComp(_)
            | Expr::Generator(_)
            | Expr::Await(_)
            | Expr::Yield(_)
            | Expr::YieldFrom(_)
            | Expr::Compare(_)
            | Expr::Call(_)
            | Expr::FString(_)
            | Expr::TString(_)
            | Expr::StringLiteral(_)
            | Expr::BytesLiteral(_)
            | Expr::NumberLiteral(_)
            | Expr::BooleanLiteral(_)
            | Expr::NoneLiteral(_)
            | Expr::EllipsisLiteral(_)
            | Expr::Subscript(_)
            | Expr::Starred(_)
            | Expr::List(_)
            | Expr::Tuple(_)
            | Expr::Slice(_)
            | Expr::IpyEscapeCommand(_) => false,
        }
    }
}

/// The names that a module binds to one of [`HOOKS`], by `from sys import`
/// or by an assignment from one.
struct Hooks<'n> {
    /// The names bound to `sys` and imported from it.
    names: &'n Names,
    /// The names bound to one of [`HOOKS`].
    bound: BTreeSet<String>,
}

impl<'a> Visitor<'a> for Hooks<'_> {
    fn visit_stmt(&mut self, statement: &'a Stmt) {
        if let Stmt::Assign(assign) = statement
            && self.names.hook(&assign.value, &self.bound)
        {
            for target in &assign.targets {
                if let Expr::Name(name) = target {
                    self.bound.insert(name.id.as_str().to_owned());
                }
            }
        }
        walk_stmt(self, statement);
    }

    // A name is bound to a hook by an assignment alone, a statement, and no
    // expression holds a statement.
    fn visit_expr(&mut self, _: &'a Expr) {}
}

/// Whether a module writes to one of [`HOOKS`].
struct Writes<'n> {
    /// The names bound to `sys` and imported from it.
    names: &'n Names,
    /// The names bound to one of [`HOOKS`].
    hooks: &'n BTreeSet<String>,
    /// Whether a write was found.
    found: bool,
}

impl Writes<'_> {
    /// Returns whether `target`, assigned to, writes to one of [`HOOKS`]:
    /// an item of one.
    fn item(&self, target: &Expr) -> bool {
        matches!(target, Expr::Subscript(subscript) if self.names.hook(&subscript.value, self.hooks))
    }
}

impl<'a> Visitor<'a> for Writes<'_> {
    fn visit_stmt(&mut self, statement: &'a Stmt) {
        let writes = match statement {
            Stmt::Assign(assign) => assign.targets.iter().any(|target| self.item(target)),
            Stmt::AnnAssign(assign) => self.item(&assign.target),
            Stmt::AugAssign(assign) => {
                self.item(&assign.target) || self.names.hook(&assign.target, self.hooks)
            }
            Stmt::FunctionDef(_)
            | Stmt::ClassDef(_)
            | Stmt::Return(_)
            | Stmt::Delete(_)
            | Stmt::TypeAlias(_)
            | Stmt::For(_)
            | Stmt::While(_)
            | Stmt::If(_)
            | Stmt::With(_)
            | Stmt::Match(_)
            | Stmt::Raise(_)
            | Stmt::Try(_)
            | Stmt::Assert(_)
            | Stmt::Import(_)
            | Stmt::ImportFrom(_)
            | Stmt::Global(_)
            | Stmt::Nonlocal(_)
            | Stmt::Expr(_)
            | Stmt::Pass(_)
            | Stmt::Break(_)
            | Stmt::Continue(_)
            | Stmt::IpyEscapeCommand(_) => false,
        };
        if writes {
            self.found = true;
        } else {
            walk_stmt(self, statement);
        }
    }

    fn visit_expr(&mut self, expression: &'a Expr) {
        if let Expr::Call(call) = expression
            && let Expr::Attribute(method) = &*call.func
            && WRITERS.contains(&method.attr.as_str())
            && self.names.hook(&method.value, self.hooks)
        {
            self.found = true;
            return;
        }
        walk_expr(self, expression);
    }
}
