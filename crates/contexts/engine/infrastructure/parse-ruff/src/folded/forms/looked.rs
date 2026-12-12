// SPDX-License-Identifier: MIT OR Apache-2.0
//! An item looked up in a mapping that the module binds once, at its top,
//! to a dict written in place, and that the file changes nowhere: each of
//! its values may be the one looked up, so `M[key]` and `M.get(key,
//! default)` read as each value, the default too, and `M[key][place]` as
//! each value's element at that place, where every value is a string, or a
//! tuple whose element there is one. A store from another module is not
//! seen.

use ruff_python_ast::{Expr, ExprCall, ExprSubscript, Number};

use super::Folder;
use crate::folded::anchor::Folding;

impl<'a> Folder<'a, '_> {
    /// Returns what `item`, read in the scope at `scope`, may be where it
    /// looks up a mapping that `values` reads, or an element of what such a
    /// lookup gives; none where it is no such lookup.
    pub(super) fn looked_up(
        &mut self,
        item: &'a ExprSubscript,
        scope: usize,
        depth: usize,
    ) -> Option<Folding> {
        if let Some(values) = self.values(&item.value, scope) {
            return self.each_of(&values, depth);
        }
        let place = place(&item.slice)?;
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
                if let Expr::Tuple(tuple) = row {
                    tuple.elts.get(place)
                } else {
                    None
                }
            })
            .collect();
        self.each_of(&elements?, depth)
    }

    /// Returns what `call`, read in the scope at `scope`, may be where it is
    /// `.get(key)` or `.get(key, default)` of a mapping that `values` reads:
    /// each value, and the default where one is given; none otherwise.
    pub(super) fn got_value(
        &mut self,
        call: &'a ExprCall,
        scope: usize,
        depth: usize,
    ) -> Option<Folding> {
        let rows = self.got(call, scope)?;
        self.each_of(&rows, depth)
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
    /// place, joined as one; none where one is not.
    fn each_of(&mut self, values: &[&'a Expr], depth: usize) -> Option<Folding> {
        let mut made: Option<Folding> = None;
        for value in values {
            let Expr::StringLiteral(_) = value else {
                return None;
            };
            let each = self.fold(value, 0, depth);
            made = Some(match made {
                Some(made) => made.or(each, &mut self.fuel),
                None => each,
            });
        }
        made
    }
}

/// Returns the place that `slice` names, where it is a whole number
/// written in place.
fn place(slice: &Expr) -> Option<usize> {
    let Expr::NumberLiteral(number) = slice else {
        return None;
    };
    let Number::Int(place) = &number.value else {
        return None;
    };
    place.as_usize()
}
