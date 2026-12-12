// SPDX-License-Identifier: MIT OR Apache-2.0
//! A name's value: the join of its bindings' values, each folded in its own
//! scope, a loop's name each item of what it goes through where that is a
//! constant, each item a case.

use ruff_python_ast::Expr;

use super::joins::displayed;
use super::{Case, Folder, before_the_file};
use crate::folded::anchor::{Folding, Start};
use crate::folded::fuel::WIDTH;
use crate::folded::scopes::{Each, Found, How, Name};

impl<'a> Folder<'a, '_> {
    /// Returns the value of the name `name`, read in the scope at `scope`.
    pub(super) fn name(&mut self, name: &'a str, scope: usize, depth: usize) -> Folding {
        match name {
            "__name__" | "__package__" => {
                if !self.scopes.given(scope, name) {
                    return Folding::anything();
                }
                return if name == "__name__" {
                    Folding::anchored(Start::Module)
                } else {
                    // `__package__` is `None` where the file runs as a
                    // script: no `str`.
                    Folding {
                        text: false,
                        ..Folding::anchored(Start::Package)
                    }
                };
            }
            _ => {}
        }
        let Some(name) = self.scopes.named(scope, name) else {
            return Folding::anything();
        };
        match self.scopes.lookup(scope, &name) {
            Found::In(binder) => self.bound(binder, &name, depth),
            Found::Class(body, module) => {
                let read = self.bound(body, &name, depth);
                let before = match module {
                    Some(module) => self.bound(module, &name, depth),
                    None if before_the_file(&name) => Folding::anything(),
                    None => return read,
                };
                read.or(before, &mut self.fuel)
            }
            Found::Unbound | Found::Unknown => Folding::anything(),
        }
    }

    /// Returns the value of the name `name` as the scope at `binder` binds
    /// it: the join of its plain assignments' values, where it binds it in
    /// no other way.
    pub(super) fn bound(&mut self, binder: usize, name: &Name<'a>, depth: usize) -> Folding {
        if self.scopes.unseen(binder) {
            return Folding::anything();
        }
        if binder == 0 && before_the_file(name) {
            return Folding::anything();
        }
        let key = (binder, name.clone());
        if let Some(known) = self.memo.get(&key) {
            return known.clone();
        }
        if let Some(known) = self.cased.get(&key) {
            self.reads += 1;
            return known.clone();
        }
        if self.open.contains(&key) {
            return Folding::anything();
        }
        let ways = self.scopes.ways(binder, name);
        let mut values = Vec::with_capacity(ways.len());
        let mut loops = Vec::new();
        for way in ways {
            match way {
                How::Plain(value) => values.push(*value),
                How::Each(each) => loops.push(*each),
                How::Import(..) | How::Other => return Folding::anything(),
            }
        }
        let reads = self.reads;
        self.open.push(key.clone());
        let mut made: Option<Folding> = None;
        for value in values {
            let folded = self.fold(value, binder, depth);
            made = Some(match made {
                Some(made) => made.or(folded, &mut self.fuel),
                None => folded,
            });
        }
        if !loops.is_empty() {
            let each = self.each(&key, &loops, depth);
            made = Some(match made {
                Some(made) => made.or(each, &mut self.fuel),
                None => each,
            });
        }
        self.open.pop();
        let made = made.unwrap_or_else(Folding::anything);
        if self.reads == reads {
            self.memo.insert(key, made.clone());
        } else {
            self.cased.insert(key, made.clone());
        }
        made
    }

    /// Returns the expression that the name `name`, read in the scope at
    /// `scope`, binds plainly, with the scope that binds it, where that is
    /// its one binding there and the file changes nothing that the name
    /// holds; none otherwise.
    pub(super) fn constant(&self, name: &'a str, scope: usize) -> Option<(&'a Expr, usize)> {
        let named = self.scopes.named(scope, name)?;
        let Found::In(binder) = self.scopes.lookup(scope, &named) else {
            return None;
        };
        if self.scopes.unseen(binder)
            || binder == 0 && before_the_file(&named)
            || self.scopes.touched.contains(&(binder, named.clone()))
        {
            return None;
        }
        match self.scopes.ways(binder, &named) {
            [How::Plain(value)] => Some((*value, binder)),
            _ => None,
        }
    }

    /// Returns the expressions that a loop bound as `each` says takes from
    /// the items of what it goes through, with the scope that they are read
    /// in: of a tuple, a list, a set or a mapping written in the loop, or
    /// that a name of the module binds plainly alone and the file changes
    /// nowhere, each item, or each key, value or item of a mapping as
    /// `.keys()`, `.values()` and `.items()` give them, at most a width's;
    /// the item itself, or its element at the place that `each` says, where
    /// the item is a tuple or a list written with no starred item. None
    /// otherwise.
    pub(super) fn taken(&self, each: Each<'a>) -> Option<(Vec<&'a Expr>, usize)> {
        let (over, method) = viewed(each.over);
        let (written, scope) = if let Expr::Name(name) = over {
            let (value, binder) = self.constant(name.id.as_str(), each.scope)?;
            (binder == 0).then_some((value, binder))?
        } else {
            (over, each.scope)
        };
        let mut items: Vec<&'a Expr> = Vec::new();
        match (written, method) {
            (Expr::Dict(mapping), None | Some("keys")) => {
                for item in &mapping.items {
                    items.push(item.key.as_ref()?);
                }
            }
            (Expr::Dict(mapping), Some("values")) => {
                for item in &mapping.items {
                    item.key.as_ref()?;
                    items.push(&item.value);
                }
            }
            (Expr::Dict(mapping), Some(_)) => {
                let at = each.at?;
                for item in &mapping.items {
                    let key = item.key.as_ref()?;
                    items.push(match at {
                        0 => key,
                        1 => &item.value,
                        _ => return None,
                    });
                }
                return (items.len() <= WIDTH.strings()).then_some((items, scope));
            }
            (Expr::Tuple(_) | Expr::List(_) | Expr::Set(_), None) => {
                let written = displayed(written)?;
                if written.iter().any(Expr::is_starred_expr) {
                    return None;
                }
                items.extend(written);
            }
            _ => return None,
        }
        if let Some(at) = each.at {
            for item in &mut items {
                let elements = displayed(item)?;
                if elements.iter().any(Expr::is_starred_expr) {
                    return None;
                }
                *item = elements.get(at)?;
            }
        }
        (items.len() <= WIDTH.strings()).then_some((items, scope))
    }

    /// Returns each item that the loops `loops` give a name, in order; none
    /// where one of them is not worked out (`taken`).
    pub(super) fn items(&mut self, loops: &[Each<'a>], depth: usize) -> Option<Vec<Folding>> {
        let mut items = Vec::new();
        for each in loops {
            if let Some(call) = self.listing(each.over, each.scope) {
                if each.at != Some(1) {
                    return None;
                }
                items.push(self.listed(call, each.scope, depth));
                continue;
            }
            let (taken, scope) = self.taken(*each)?;
            for item in taken {
                items.push(self.fold(item, scope, depth));
            }
        }
        Some(items)
    }

    /// Returns the value of the name of `key`, bound by the loops `loops`:
    /// the item that the reading under way takes, among every item that they
    /// take, each a case; any value where one of them is not worked out
    /// (`taken`), and any string past a width's items.
    pub(super) fn each(
        &mut self,
        key: &(usize, Name<'a>),
        loops: &[Each<'a>],
        depth: usize,
    ) -> Folding {
        let mut items = if let Some(items) = self.looped.get(key) {
            items.clone()
        } else {
            let reads = self.reads;
            let Some(items) = self.items(loops, depth) else {
                return Folding::anything();
            };
            if self.reads == reads {
                self.looped.insert(key.clone(), items.clone());
            }
            items
        };
        if items.len() > WIDTH.strings() {
            return Folding::any_string();
        }
        if items.len() < 2 {
            return items.pop().unwrap_or_else(Folding::anything);
        }
        if let Some(way) = self.case(Case::Each(key.0, key.1.clone()), items.len()) {
            return items.swap_remove(way);
        }
        let mut made = items.swap_remove(0);
        for item in items {
            made = made.or(item, &mut self.fuel);
        }
        made
    }
}

/// Returns what `over` goes through the keys, the values or the items of,
/// with which, where it calls `.keys()`, `.values()` or `.items()` with no
/// argument; and else `over` itself.
pub(super) fn viewed(over: &Expr) -> (&Expr, Option<&str>) {
    if let Expr::Call(call) = over
        && call.arguments.args.is_empty()
        && call.arguments.keywords.is_empty()
        && let Expr::Attribute(method) = &*call.func
        && matches!(method.attr.id.as_str(), "keys" | "values" | "items")
    {
        return (&method.value, Some(method.attr.id.as_str()));
    }
    (over, None)
}
