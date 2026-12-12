// SPDX-License-Identifier: MIT OR Apache-2.0
//! `textwrap.dedent` of a string: each text that the string may be with the
//! leading whitespace that its lines share taken off, as `CPython` 3.15's
//! `textwrap` takes it, so that code written indented in a program's text
//! is read as the program reads it.

use fold::Shape;
use ruff_python_ast::{Expr, ExprCall};

use super::Folder;
use crate::folded::anchor::Folding;
use crate::folded::scopes::{How, Imports};

/// Returns `text` as `textwrap.dedent` gives it: a line of whitespace alone
/// made empty, and from every other line the run of spaces and tabs that
/// the first and the last of them in order begin with taken off.
fn dedent(text: &str) -> String {
    let blank = |line: &str| !line.is_empty() && line.chars().all(char::is_whitespace);
    let lines: Vec<&str> = text.split('\n').collect();
    let written = lines.iter().filter(|line| !line.is_empty() && !blank(line));
    let (first, last) = (written.clone().min(), written.max());
    let margin = match (first, last) {
        (Some(first), Some(last)) => first
            .bytes()
            .zip(last.bytes())
            .take_while(|(one, other)| one == other && matches!(one, b' ' | b'\t'))
            .count(),
        _ => 0,
    };
    let each: Vec<&str> = lines
        .iter()
        .map(|line| {
            if blank(line) {
                ""
            } else {
                line.get(margin..).unwrap_or_default()
            }
        })
        .collect();
    each.join("\n")
}

impl<'a> Folder<'a, '_> {
    /// Returns the value of `call`, read in the scope at `scope`, `depth`
    /// steps below the expression read, where it is `textwrap.dedent` given
    /// one argument by its place, or `dedent` that the file imports from
    /// `textwrap`: each known text that the argument may be, dedented, and
    /// any string where the argument is a `str` not known whole; none where
    /// it is no such call.
    pub(super) fn dedented(
        &mut self,
        call: &'a ExprCall,
        scope: usize,
        depth: usize,
    ) -> Option<Folding> {
        let named = if let Expr::Attribute(method) = &*call.func {
            method.attr.id.as_str() == "dedent"
                && matches!(&*method.value, Expr::Name(module) if module.id.as_str() == "textwrap")
        } else if let Expr::Name(name) = &*call.func
            && name.id.as_str() == "dedent"
        {
            let binders = self.scopes.binders(scope, "dedent");
            !binders.is_empty()
                && binders.iter().all(|(binder, named)| {
                    self.scopes.ways(*binder, named).iter().all(|way| {
                        matches!(way, How::Import(_, Imports::Name { module: "textwrap" }))
                    })
                })
        } else {
            false
        };
        let [argument] = &*call.arguments.args else {
            return None;
        };
        if !named || argument.is_starred_expr() || !call.arguments.keywords.is_empty() {
            return None;
        }
        let value = self.fold(argument, scope, depth);
        if !value.text || value.start.is_some() {
            return Some(Folding::any_string());
        }
        let texts: Vec<String> = match value.rest.shape() {
            Shape::Exact(text) => vec![dedent(text)],
            Shape::Several(texts) => texts.iter().map(|text| dedent(text)).collect(),
            Shape::Open { .. } | Shape::Anything | Shape::Nothing => {
                return Some(Folding::any_string());
            }
        };
        let mut made: Option<fold::Value> = None;
        for text in texts {
            let one = self.fuel.literal(&text);
            made = Some(match made {
                Some(before) => self.fuel.join(&before, &one),
                None => one,
            });
        }
        made.map(Folding::string)
    }
}
