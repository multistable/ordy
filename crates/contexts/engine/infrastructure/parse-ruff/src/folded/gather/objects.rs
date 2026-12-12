// SPDX-License-Identifier: MIT OR Apache-2.0
//! `vars(x)`, given one argument: the namespace of `x`. Of a class or an
//! instance it binds no module's name, so only an `x` that may be a module
//! lets the file bind its names unseen, as `vars()` given nothing does: a
//! name that an import binds, from where it is read, or that no scope of
//! the file binds; a module that `sys.modules` gives; a call of
//! `import_module`, `__import__` or `reload`; an attribute of such a
//! module, which may be a module beneath it; and a name bound by a loop, or
//! plainly to such an expression. A parameter, or a call that returns the
//! module itself, is not seen.

use ruff_python_ast::{Expr, ExprCall};

use super::Gather;
use super::expressions::given_module;
use crate::folded::scopes::{How, Scopes, Unseen};

/// How many names are followed to their values, at most, to tell whether
/// what `vars` is given may be a module.
const FOLLOWED: usize = 8;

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
        self.objects.push((given, scope));
        true
    }
}

/// Returns which names the file may bind unseen, `unseen` as met, once each
/// call of `vars` in `objects` that is given what may be a module is read.
pub(super) fn with_objects<'a>(
    scopes: &Scopes<'a>,
    objects: &[(&'a Expr, usize)],
    unseen: Unseen,
) -> Unseen {
    let modules = objects
        .iter()
        .any(|(given, scope)| may_be_a_module(scopes, given, *scope, 0));
    if modules {
        unseen.max(Unseen::Namespaces)
    } else {
        unseen
    }
}

/// Returns whether `given`, read in the scope at `scope`, may be a module,
/// `depth` names followed so far.
fn may_be_a_module<'a>(scopes: &Scopes<'a>, given: &'a Expr, scope: usize, depth: usize) -> bool {
    if depth > FOLLOWED || given_module(given).is_some() {
        return true;
    }
    if let Expr::Name(name) = given {
        let binders = scopes.binders(scope, name.id.as_str());
        if binders.is_empty() {
            return true;
        }
        return binders.iter().any(|(binder, named)| {
            scopes.ways(*binder, named).iter().any(|way| match way {
                How::Import(..) | How::Each(_) => true,
                How::Plain(value) => may_be_a_module(scopes, value, *binder, depth + 1),
                How::Other => false,
            })
        });
    }
    if let Expr::Attribute(attribute) = given {
        return may_be_a_module(scopes, &attribute.value, scope, depth + 1);
    }
    if let Expr::Call(call) = given {
        let called = if let Expr::Name(name) = &*call.func {
            name.id.as_str()
        } else if let Expr::Attribute(attribute) = &*call.func {
            attribute.attr.id.as_str()
        } else {
            return false;
        };
        return matches!(called, "import_module" | "__import__" | "reload");
    }
    false
}
