// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the walk notes for readings that need every binding first: each
//! `class` statement, whether it is plain; each name that `+=` grows; the
//! first parameter of each function defined directly in a class's body;
//! and what each `vars(x)` given one argument is given.
//!
//! `vars(x)` is the namespace of `x`. Of a class or an instance it binds
//! no module's name, so only an `x` that may be a module lets the file bind
//! its names unseen, as `vars()` given nothing does. `x` is a class or an
//! instance where it is a name bound once, by a `class` statement or
//! plainly to a call of a class that the file defines, or the first
//! parameter, `self` or `cls`, of a function defined directly in a class's
//! body, bound there alone; anything else may be a module.

use std::borrow::Cow;

use ruff_python_ast::{Expr, ExprCall, Operator, Parameters, StmtAugAssign, StmtClassDef};

use super::Gather;
use crate::folded::scopes::{How, Kind, Scope, Scopes, Unseen};

/// What the walk notes for the readings that need every binding first.
#[derive(Default)]
pub(super) struct Noted<'a> {
    /// What each call of `vars` given one argument is given, with the scope
    /// that it is read in.
    objects: Vec<(&'a Expr, usize)>,
    /// Each name that a `class` statement binds, in the scope at its index,
    /// with whether the class is plain.
    classes: Vec<(usize, &'a str, bool)>,
    /// Each name that `+=` binds, in the scope at its index, once for each.
    grown: Vec<(usize, &'a str)>,
    /// The first parameter of each function defined directly in a class's
    /// body, with the function's scope.
    firsts: Vec<(usize, &'a str)>,
}

impl<'a> Noted<'a> {
    /// Keeps the name that `class`, standing in the scope at `scope`, binds,
    /// and whether it is plain: no decorator, no keyword and no base but
    /// `object`.
    pub(super) fn class(&mut self, class: &'a StmtClassDef, scope: usize) {
        let plain = class.decorator_list.is_empty()
            && class.arguments.as_ref().is_none_or(|arguments| {
                arguments.keywords.is_empty()
                    && arguments.args.iter().all(
                        |base| matches!(base, Expr::Name(name) if name.id.as_str() == "object"),
                    )
            });
        self.classes.push((scope, class.name.id.as_str(), plain));
    }

    /// Keeps the name that `assign`, in the scope at `scope`, grows, where
    /// it is `name += …`.
    pub(super) fn grown(&mut self, assign: &'a StmtAugAssign, scope: usize) {
        if let (Expr::Name(name), Operator::Add) = (&*assign.target, assign.op) {
            self.grown.push((scope, name.id.as_str()));
        }
    }

    /// Keeps the first parameter of a function whose `parameters` bind in
    /// the scope at `inner`, where the function stands directly in a
    /// class's body, `around`.
    pub(super) fn first(
        &mut self,
        parameters: &'a Parameters,
        around: Option<&Scope<'a>>,
        inner: usize,
    ) {
        if !around.is_some_and(|around| around.kind == Kind::Class) {
            return;
        }
        let first = parameters
            .posonlyargs
            .first()
            .or_else(|| parameters.args.first());
        if let Some(first) = first {
            self.firsts.push((inner, first.parameter.name.id.as_str()));
        }
    }

    /// Puts what was noted in `scopes`, whose bindings are all known, and
    /// reads each call of `vars` given what may be a module as one that may
    /// bind the file's names unseen.
    pub(super) fn settle(self, scopes: &mut Scopes<'a>) {
        for (scope, name, plain) in self.classes {
            for key in scopes.binders(scope, name) {
                scopes.classes.insert(key, plain);
            }
        }
        for (scope, name) in self.grown {
            for key in scopes.binders(scope, name) {
                *scopes.grown.entry(key).or_default() += 1;
            }
        }
        scopes.firsts = self
            .firsts
            .into_iter()
            .map(|(scope, name)| (scope, Cow::Borrowed(name)))
            .collect();
        if self
            .objects
            .iter()
            .any(|(given, scope)| !an_object(scopes, given, *scope))
        {
            scopes.unseen = scopes.unseen.max(Unseen::Namespaces);
        }
    }
}

impl<'a> Gather<'a> {
    /// Keeps `call`, read in the scope at `scope`, where it calls `vars`
    /// alone, given one argument and nothing else, so that what it is given
    /// is read once the file's bindings are known; returns whether it was
    /// kept so.
    pub(super) fn objected(&mut self, call: &'a ExprCall, scope: usize) -> bool {
        let arguments = &call.arguments;
        let [given] = &*arguments.args else {
            return false;
        };
        if !arguments.keywords.is_empty() || given.is_starred_expr() {
            return false;
        }
        self.noted.objects.push((given, scope));
        true
    }
}

/// Returns whether `given`, read in the scope at `scope`, is a class or an
/// instance, as this file's doc says.
fn an_object<'a>(scopes: &Scopes<'a>, given: &'a Expr, scope: usize) -> bool {
    let Expr::Name(name) = given else {
        return false;
    };
    let binders = scopes.binders(scope, name.id.as_str());
    let [(binder, named)] = &*binders else {
        return false;
    };
    let key = (*binder, named.clone());
    match scopes.ways(*binder, named) {
        [How::Other] => scopes.classes.contains_key(&key) || scopes.firsts.contains(&key),
        [How::Plain(Expr::Call(call))] => {
            let Expr::Name(class) = &*call.func else {
                return false;
            };
            let classes = scopes.binders(*binder, class.id.as_str());
            matches!(&*classes, [key] if scopes.classes.contains_key(key)
                && matches!(scopes.ways(key.0, &key.1), [How::Other]))
        }
        _ => false,
    }
}
