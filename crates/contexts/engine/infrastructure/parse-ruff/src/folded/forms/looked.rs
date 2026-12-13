// SPDX-License-Identifier: MIT OR Apache-2.0
//! An item looked up in a mapping that the module binds once, at its top,
//! to a dict written in place, and that the file changes nowhere: each of
//! its values may be the one looked up, so `M[key]` and `M.get(key,
//! default)` read as each value, the default too, and `M[key][place]` as
//! each value's element at that place, where every value is a string, or a
//! tuple whose element there is one, with no starred element up to it.
//! The file changes a mapping that it assigns with another name, and may
//! change one whose name it writes in another role, as an attribute of any
//! object, a string that `getattr` and its kin are given, or a name that a
//! `from` import takes (`gather.rs`). A store from another module is not
//! seen.

use ruff_python_ast::{Expr, ExprCall, ExprSubscript};

use super::Folder;
use super::joins::integer;
use crate::folded::anchor::Folding;

impl<'a> Folder<'a, '_> {
    /// Returns what `item`, read in the scope at `scope`, may be where it
    /// looks up a mapping that `values` reads, or an element of what such a
    /// lookup gives; none where it is no such lookup.
    pub(super) fn looked_up(&mut self, item: &'a ExprSubscript, scope: usize) -> Option<Folding> {
        if let Some(values) = self.values(&item.value, scope) {
            return self.each_of(&values);
        }
        let place = integer(&item.slice).and_then(|place| usize::try_from(place).ok())?;
        let rows = if let Expr::Subscript(inner) = &*item.value {
            self.values(&inner.value, scope)?
        } else if let Expr::Call(call) = &*item.value {
            self.got(call, scope)?
        } else {
            return None;
        };
        let elements: Option<Vec<&'a Expr>> = rows
            .into_iter()
            .map(|row| {
                if let Expr::Tuple(tuple) = row
                    && !tuple.elts.iter().take(place + 1).any(Expr::is_starred_expr)
                {
                    tuple.elts.get(place)
                } else {
                    None
                }
            })
            .collect();
        self.each_of(&elements?)
    }

    /// Returns what `call`, read in the scope at `scope`, may be where it is
    /// `.get(key)` or `.get(key, default)` of a mapping that `values` reads:
    /// each value, and the default where one is given; none otherwise.
    pub(super) fn got_value(&mut self, call: &'a ExprCall, scope: usize) -> Option<Folding> {
        let rows = self.got(call, scope)?;
        self.each_of(&rows)
    }

    /// Returns the values that `call` may give where it is `.get(key)` or
    /// `.get(key, default)` of a mapping that `values` reads, the default
    /// among them where one is given.
    fn got(&self, call: &'a ExprCall, scope: usize) -> Option<Vec<&'a Expr>> {
        let Expr::Attribute(method) = &*call.func else {
            return None;
        };
        let arguments = &call.arguments;
        if method.attr.id.as_str() != "get"
            || !arguments.keywords.is_empty()
            || arguments.args.iter().any(Expr::is_starred_expr)
        {
            return None;
        }
        let mut values = self.values(&method.value, scope)?;
        match &*arguments.args {
            [_] => {}
            [_, default] => values.push(default),
            _ => return None,
        }
        Some(values)
    }

    /// Returns the values of the mapping that `mapping`, read in the scope at
    /// `scope`, is, where it is a name that the module binds once, at its
    /// top, to a dict written in place with no `**`, and that the file
    /// changes nowhere.
    fn values(&self, mapping: &'a Expr, scope: usize) -> Option<Vec<&'a Expr>> {
        let Expr::Name(name) = mapping else {
            return None;
        };
        let named = self.scopes.named(scope, name.id.as_str())?;
        if self.scopes.attributes.contains(&named) {
            return None;
        }
        let (value, binder) = self.constant(name.id.as_str(), scope)?;
        let Expr::Dict(dict) = value else {
            return None;
        };
        if binder != 0 || dict.items.is_empty() {
            return None;
        }
        dict.items
            .iter()
            .map(|item| item.key.as_ref().map(|_| &item.value))
            .collect()
    }

    /// Returns the folding of each of `values`, each a string written in
    /// place, joined as one with one spend of the fuel, any string past a
    /// width's; none where one is not, before any is folded.
    fn each_of(&mut self, values: &[&'a Expr]) -> Option<Folding> {
        let texts: Option<Vec<&str>> = values
            .iter()
            .map(|value| {
                if let Expr::StringLiteral(text) = value {
                    Some(text.value.to_str())
                } else {
                    None
                }
            })
            .collect();
        let texts = texts.filter(|texts| !texts.is_empty())?;
        Some(Folding::string(self.fuel.literals(&texts)))
    }
}
