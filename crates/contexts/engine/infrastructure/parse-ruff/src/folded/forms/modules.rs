// SPDX-License-Identifier: MIT OR Apache-2.0
//! The names of modules that an attribute gives: `X.__name__` of an
//! imported `X`, `a.b.__name__` of a module that `import a.b` imports, and
//! the name of each module that a call listing modules gives.

use facts::Callee;
use ruff_python_ast::{Expr, ExprAttribute, ExprCall};

use super::Folder;
use crate::folded::anchor::{Folding, Start};
use crate::folded::called::{Given, callee, given, the_library_s};
use crate::folded::scopes::{Each, Found, How, Imports};

impl<'a> Folder<'a, '_> {
    /// Returns the call listing modules that `over`, read in the scope at
    /// `scope`, is, or that a name binds plainly alone, where it is
    /// `walk_packages`' or `iter_modules`', as `called.rs` reads it.
    pub(super) fn listing(&self, over: &'a Expr, scope: usize) -> Option<&'a ExprCall> {
        let (over, scope) = if let Expr::Name(name) = over {
            self.constant(name.id.as_str(), scope)?
        } else {
            (over, scope)
        };
        let Expr::Call(call) = over else {
            return None;
        };
        let called = callee(call)?;
        let lists = matches!(called.callee, Callee::WalkPackages | Callee::IterModules);
        let bound = called
            .bare
            .is_none_or(|name| the_library_s(self.scopes, name, scope));
        (lists && bound).then_some(call)
    }

    /// Returns the name of a module that `call`, which lists modules, read
    /// in the scope at `scope`, gives: its prefix where it is given one,
    /// followed by any string; any string where it is not, the name being
    /// the module's own name alone.
    pub(super) fn listed(&mut self, call: &'a ExprCall, scope: usize, depth: usize) -> Folding {
        let Some(called) = callee(call) else {
            return Folding::any_string();
        };
        match given(call, called) {
            Given::Name(prefix) => {
                let prefix = self.fold(prefix, scope, depth);
                self.open(prefix)
            }
            Given::Imported { .. }
            | Given::Path(_)
            | Given::Target(_)
            | Given::Code(_)
            | Given::Sealed { .. }
            | Given::Absent => Folding::any_string(),
        }
    }

    /// Returns the value of an attribute: an anchor where it is
    /// `__spec__.parent`, `X.__name__` of an imported `X` or `a.b.__name__`
    /// of a module that `import a.b` imports; and the name of a module that
    /// a listing gives, `info.name` of each `info` that it gives.
    pub(super) fn attribute(
        &mut self,
        attribute: &'a ExprAttribute,
        scope: usize,
        depth: usize,
    ) -> Folding {
        let attr = attribute.attr.id.as_str();
        let Expr::Name(owner) = &*attribute.value else {
            return if attr == "__name__" {
                self.submodule(&attribute.value, scope)
            } else {
                Folding::anything()
            };
        };
        let owner = owner.id.as_str();
        match attr {
            "parent" if owner == "__spec__" && self.scopes.given(scope, owner) => {
                Folding::anchored(Start::Package)
            }
            "__name__" => self.imported(owner, scope),
            "__module__" => self.defined(owner, scope),
            "name" => self.module_info(owner, scope, depth),
            _ => Folding::anything(),
        }
    }

    /// Returns the name of a module that `owner`, read in the scope at
    /// `scope`, holds, where every binding of it there is a loop's over a
    /// call that lists modules, which gives it each module's `ModuleInfo`;
    /// any value otherwise.
    pub(super) fn module_info(&mut self, owner: &'a str, scope: usize, depth: usize) -> Folding {
        let Some(named) = self.scopes.named(scope, owner) else {
            return Folding::anything();
        };
        let Found::In(binder) = self.scopes.lookup(scope, &named) else {
            return Folding::anything();
        };
        if self.scopes.unseen(binder) {
            return Folding::anything();
        }
        let mut made: Option<Folding> = None;
        for way in self.scopes.ways(binder, &named) {
            let How::Each(each @ Each { at: None, .. }) = *way else {
                return Folding::anything();
            };
            let Some(call) = self.listing(each.over, each.scope) else {
                return Folding::anything();
            };
            let name = self.listed(call, each.scope, depth);
            made = Some(match made {
                Some(made) => made.or(name, &mut self.fuel),
                None => name,
            });
        }
        made.unwrap_or_else(Folding::anything)
    }

    /// Returns the anchor of the module `a.b`, written as `module`, read in
    /// the scope at `scope`, where the one binding of `a` there is
    /// `import a.b` or an import of a module beneath it, with no alias: the
    /// first part that it binds, followed by the rest as written; any
    /// value otherwise.
    pub(super) fn submodule(&mut self, module: &'a Expr, scope: usize) -> Folding {
        let mut parts = Vec::new();
        let mut at = module;
        while let Expr::Attribute(attribute) = at {
            parts.push(attribute.attr.id.as_str());
            at = &attribute.value;
        }
        let Expr::Name(first) = at else {
            return Folding::anything();
        };
        parts.reverse();
        let Some(named) = self.scopes.named(scope, first.id.as_str()) else {
            return Folding::anything();
        };
        let Found::In(binder) = self.scopes.lookup(scope, &named) else {
            return Folding::anything();
        };
        if self.scopes.unseen(binder) {
            return Folding::anything();
        }
        let [How::Import(import, Imports::Module(imported))] = self.scopes.ways(binder, &named)
        else {
            return Folding::anything();
        };
        let beneath = imported.split('.').skip(1);
        if parts.len() > beneath.clone().count()
            || !parts.iter().zip(beneath).all(|(one, other)| *one == other)
        {
            return Folding::anything();
        }
        let rest = parts
            .iter()
            .fold(String::new(), |rest, part| format!("{rest}.{part}"));
        let anchored = Folding::anchored(Start::Imported(*import));
        self.text(anchored, &rest)
    }

    /// Returns the value of `X.__module__`, the name of the module whose
    /// `class` statement defines `X`, read in the scope at `scope`, where
    /// `X` is bound there by one plain `class` statement alone, with no
    /// decorator, no keyword and no base but `object`, which the file reads
    /// nowhere but for its `__module__`, where `__name__` is Python's own
    /// and no scope of the file binds `__module__`: the module's own name,
    /// an anchor. Any string otherwise: a class that another module defines
    /// among them.
    fn defined(&self, owner: &'a str, scope: usize) -> Folding {
        let Some(named) = self.scopes.named(scope, owner) else {
            return Folding::anything();
        };
        let Found::In(binder) = self.scopes.lookup(scope, &named) else {
            return Folding::anything();
        };
        let key = (binder, named);
        let rebound = self
            .scopes
            .bindings
            .keys()
            .any(|(_, name)| name == "__module__");
        if self.scopes.unseen(binder)
            || self.scopes.touched.contains(&key)
            || !self.scopes.given(scope, "__name__")
            || rebound
        {
            return Folding::anything();
        }
        match self.scopes.ways(binder, &key.1) {
            [How::Other] if self.scopes.classes.get(&key) == Some(&true) => {
                Folding::anchored(Start::Module)
            }
            _ => Folding::anything(),
        }
    }

    /// Returns the anchor of the module that the one import binding `owner`
    /// in the scope at `scope` binds; any value where no one import binds
    /// it there.
    pub(super) fn imported(&self, owner: &'a str, scope: usize) -> Folding {
        let Some(named) = self.scopes.named(scope, owner) else {
            return Folding::anything();
        };
        match self.scopes.lookup(scope, &named) {
            Found::In(binder) if !self.scopes.unseen(binder) => {
                match self.scopes.ways(binder, &named) {
                    [How::Import(at, _)] => Folding::anchored(Start::Imported(*at)),
                    _ => Folding::anything(),
                }
            }
            Found::In(_) | Found::Unbound | Found::Class(..) | Found::Unknown => {
                Folding::anything()
            }
        }
    }
}
