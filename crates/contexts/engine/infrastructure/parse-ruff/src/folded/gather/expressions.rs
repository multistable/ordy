// SPDX-License-Identifier: MIT OR Apache-2.0
//! Goes through every expression of a statement, by a list of steps and no
//! call of itself, for the computed strings to fold, the scopes of
//! `lambda`s and comprehensions, the names that they and `:=` bind, and
//! the reads that may bind names where the text does not say, which
//! `unseen.rs` judges.
//!
//! A computed string is what `candidate.rs` says. One is folded where it is no
//! operand of another: a side of `+` or `%`, a field of an f-string, an
//! argument of `.format`, `.join` or `str`, an item of the tuple or the
//! list that `.join` reads or of the tuple after `%`, or a branch of a
//! conditional that is one of these; and where the text written before
//! its first computed part reads as the start of a dotted name.

use ruff_python_ast::{
    CmpOp, Expr, ExprAttribute, ExprCall, ExprCompare, ExprContext, ExprList, ExprSubscript,
    ExprTuple, FStringPartRef, InterpolatedStringElement, InterpolatedStringElements, Operator,
    Pattern,
};

use super::Gather;
use crate::folded::called::{Passes, callee, passes};
use crate::folded::candidate::{computed, head, start};
use crate::folded::forms::may_run;
use crate::folded::kept::begins;
use crate::folded::scopes::Each;
use crate::folded::unseen::Through;

/// Where an expression stands among the operands of computed strings.
#[derive(Clone, Copy)]
pub(super) struct At {
    /// Whether it is an operand of a computed string, which folds it.
    operand: bool,
    /// Whether it is a side of a `+` or a `%`.
    side: bool,
}

/// An expression that is neither an operand nor a side.
pub(super) const FREE: At = At {
    operand: false,
    side: false,
};

/// One step of going through expressions.
pub(super) enum Step<'a> {
    /// Go through an expression, read in a scope, standing where it does.
    Look(&'a Expr, usize, At),
    /// Go through the fields of an f-string or a t-string, or of a format;
    /// each field's expression stands where it says.
    Fields(&'a InterpolatedStringElements, usize, At),
    /// Bind the names of a target other than a plain assignment's, and go
    /// through what it reads.
    Target(&'a Expr, usize),
    /// Bind the names of a target of a `for` or of a comprehension, in a
    /// scope, to what each item of what it goes through gives them, and go
    /// through what it reads.
    Each(&'a Expr, Each<'a>, usize),
    /// Go through a pattern of a `case`.
    Pattern(&'a Pattern, usize),
}

impl<'a> Gather<'a> {
    /// Goes through `expression`, read in the scope at `scope`.
    pub(super) fn expression(&mut self, expression: &'a Expr, scope: usize) {
        self.steps.push(Step::Look(expression, scope, FREE));
        self.run();
    }

    /// Takes each step that waits, until none waits.
    pub(super) fn run(&mut self) {
        while let Some(step) = self.steps.pop() {
            match step {
                Step::Look(expression, scope, at) => self.look(expression, scope, at),
                Step::Fields(fields, scope, at) => {
                    for field in fields {
                        if let InterpolatedStringElement::Interpolation(field) = field {
                            self.steps.push(Step::Look(&field.expression, scope, at));
                            if let Some(format) = &field.format_spec {
                                self.steps.push(Step::Fields(&format.elements, scope, FREE));
                            }
                        }
                    }
                }
                Step::Target(target, scope) => self.bound(target, scope),
                Step::Each(target, over, scope) => self.each_bound(target, over, scope),
                Step::Pattern(pattern, scope) => self.pattern(pattern, scope),
            }
        }
    }

    /// Adds a step for each of `expressions`.
    pub(super) fn push(
        &mut self,
        expressions: impl IntoIterator<Item = &'a Expr>,
        scope: usize,
        at: At,
    ) {
        self.steps.extend(
            expressions
                .into_iter()
                .map(|expression| Step::Look(expression, scope, at)),
        );
    }

    /// Keeps `expression`, a list, a tuple, or lists and tuples joined by
    /// `+`, that starts at `at`, read in the scope at `scope`, where its
    /// items may be a program's arguments (`may_run`).
    fn argv(&mut self, (at, expression): (u32, &'a Expr), scope: usize) {
        if let Some(items) = listed(expression).filter(|items| may_run(items)) {
            self.argvs.push((at, expression, Some(items), scope));
        }
    }

    /// Goes through one expression: keeps it where it is a computed string
    /// to fold, and adds a step for each part, an operand of a computed
    /// string standing as one.
    fn look(&mut self, expression: &'a Expr, scope: usize, at: At) {
        // A side of a `+` or a `%` that is no operand stands in one that is
        // not computed, and so is not computed either.
        let computed = !at.side && computed(expression);
        if computed && !at.operand && begins(&head(expression)) {
            self.candidates.push((start(expression), expression, scope));
        }
        let through = At {
            operand: computed || at.operand,
            side: false,
        };
        if let Expr::BinOp(operation) = expression {
            if operation.op == Operator::Add {
                self.argv((operation.range.start().to_u32(), expression), scope);
            }
            let joins = matches!(operation.op, Operator::Add | Operator::Mod);
            let side = At {
                operand: through.operand && joins,
                side: joins,
            };
            let right = &*operation.right;
            if let Expr::Tuple(items) = right
                && through.operand
                && operation.op == Operator::Mod
            {
                self.push(&items.elts, scope, through);
            } else {
                self.push([right], scope, side);
            }
            self.push([&*operation.left], scope, side);
        } else if let Expr::Call(call) = expression {
            if let Some(passes) = passes(call) {
                let items = passed(&call.arguments.args, passes);
                self.argvs
                    .push((call.range_start.to_u32(), expression, items, scope));
            }
            self.call(call, scope, through);
        } else if let Expr::FString(text) = expression {
            for part in &text.value {
                if let FStringPartRef::FString(text) = part {
                    self.steps
                        .push(Step::Fields(&text.elements, scope, through));
                }
            }
        } else if let Expr::If(either) = expression {
            let branch = At {
                operand: at.operand,
                side: false,
            };
            self.push([&*either.body, &*either.orelse], scope, branch);
            self.push([&*either.test], scope, FREE);
        } else {
            self.parts(expression, scope);
        }
    }

    /// Adds a step for each part of an expression that no computed string
    /// folds, each standing free. Every kind of expression is named, so
    /// that a kind that another version of the parser adds stops the build
    /// here; the four that `look` reads take no step here.
    fn parts(&mut self, expression: &'a Expr, scope: usize) {
        match expression {
            Expr::Named(named) => {
                if let Expr::Name(name) = &*named.target {
                    self.walrus(name.id.as_str(), scope);
                }
                self.push([&*named.value], scope, FREE);
            }
            Expr::Lambda(lambda) => self.lambda(lambda, scope),
            Expr::ListComp(list) => {
                self.comprehension(&list.generators, [Some(&*list.elt), None], scope);
            }
            Expr::SetComp(set) => {
                self.comprehension(&set.generators, [Some(&*set.elt), None], scope);
            }
            Expr::Generator(generator) => {
                self.comprehension(&generator.generators, [Some(&*generator.elt), None], scope);
            }
            Expr::DictComp(dict) => {
                self.comprehension(
                    &dict.generators,
                    [dict.key.as_deref(), Some(&*dict.value)],
                    scope,
                );
            }
            Expr::TString(text) => {
                for text in &text.value {
                    self.steps.push(Step::Fields(&text.elements, scope, FREE));
                }
            }
            Expr::Name(name) => {
                if matches!(name.ctx, ExprContext::Load) {
                    self.writes.name(name.id.as_str());
                    self.reads.entry((scope, name.id.as_str())).or_default().0 += 1;
                }
            }
            Expr::Dict(dict) => {
                for item in &dict.items {
                    self.push(item.key.as_ref(), scope, FREE);
                    self.push([&item.value], scope, FREE);
                }
            }
            Expr::BoolOp(joined) => self.push(&joined.values, scope, FREE),
            Expr::UnaryOp(unary) => self.push([&*unary.operand], scope, FREE),
            Expr::Set(set) => self.push(&set.elts, scope, FREE),
            Expr::List(ExprList { elts, range, .. })
            | Expr::Tuple(ExprTuple { elts, range, .. }) => {
                self.argv((range.start().to_u32(), expression), scope);
                self.push(elts, scope, FREE);
            }
            Expr::Await(awaited) => self.push([&*awaited.value], scope, FREE),
            Expr::Yield(yielded) => self.push(yielded.value.as_deref(), scope, FREE),
            Expr::YieldFrom(yielded) => self.push([&*yielded.value], scope, FREE),
            Expr::Compare(compared) => self.compare(compared, scope),
            Expr::Attribute(attribute) => self.attribute(attribute, scope),
            Expr::Subscript(item) => self.subscript(item, scope),
            Expr::Starred(starred) => self.push([&*starred.value], scope, FREE),
            Expr::Slice(slice) => {
                let parts = [&slice.lower, &slice.upper, &slice.step];
                self.push(
                    parts.into_iter().filter_map(|part| part.as_deref()),
                    scope,
                    FREE,
                );
            }
            Expr::BinOp(_)
            | Expr::Call(_)
            | Expr::FString(_)
            | Expr::If(_)
            | Expr::StringLiteral(_)
            | Expr::BytesLiteral(_)
            | Expr::NumberLiteral(_)
            | Expr::BooleanLiteral(_)
            | Expr::NoneLiteral(_)
            | Expr::EllipsisLiteral(_)
            | Expr::IpyEscapeCommand(_) => {}
        }
    }

    /// Adds the steps of a call: its arguments are operands where it is
    /// `.format`, `.join` or `str` and `through` says that it folds them. A
    /// call of `exec` or `eval` given a namespace of its own binds none of
    /// the module's names; any other reads the name, which may.
    fn call(&mut self, call: &'a ExprCall, scope: usize, through: At) {
        if let Some(called) = callee(call) {
            self.arguments
                .push((call.range_start.to_u32(), call, called, scope));
        }
        let arguments = &call.arguments;
        let values = arguments.keywords.iter().map(|keyword| &keyword.value);
        let function = &*call.func;
        if let Expr::Attribute(method) = function
            && matches!(method.attr.id.as_str(), "format" | "join")
        {
            if method.attr.id.as_str() == "join" {
                arguments
                    .args
                    .iter()
                    .for_each(|argument| self.joins(argument, scope));
            }
            let joins = through.operand && method.attr.id.as_str() == "join";
            let items = match &*arguments.args {
                [Expr::Tuple(items)] if joins => Some(&items.elts),
                [Expr::List(items)] if joins => Some(&items.elts),
                _ => None,
            };
            match items {
                Some(items) => self.push(items, scope, through),
                None => self.push(&arguments.args, scope, through),
            }
            self.push(values, scope, through);
            self.push([&*method.value], scope, through);
            return;
        }
        let (called, owner) = if let Expr::Name(called) = function {
            (called.id.as_str(), None)
        } else if let Expr::Attribute(attribute) = function {
            (attribute.attr.id.as_str(), Some(&*attribute.value))
        } else {
            ("", None)
        };
        let folds = owner.is_none() && called == "str";
        let given = if folds { through } else { FREE };
        self.push(&arguments.args, scope, given);
        self.push(values, scope, given);
        if owner.is_none()
            && matches!(called, "setattr" | "delattr")
            && let Some((module, through)) = arguments.args.first().and_then(given_module)
        {
            self.writes.module(module, through);
        }
        let namespaced = matches!(called, "exec" | "eval") && namespaced(call);
        if !folds && !namespaced {
            self.push([function], scope, FREE);
        } else if let Some(owner) = owner {
            self.push([owner], scope, FREE);
        }
    }

    /// Adds the steps of a comparison, whose collections that `in` and
    /// `not in` look in are read by going through them.
    fn compare(&mut self, compared: &'a ExprCompare, scope: usize) {
        compared
            .ops
            .iter()
            .zip(compared.comparators())
            .filter(|(operator, _)| matches!(operator, CmpOp::In | CmpOp::NotIn))
            .for_each(|(_, held)| self.leaves(held, scope));
        self.push(&compared.operands, scope, FREE);
    }

    /// Adds the steps of an item's subscript: a collection read so is read
    /// by going through it, and one whose item is set or deleted changes,
    /// as does a module's name whose item is set or deleted through an
    /// attribute of another object, which may be the module itself, as
    /// `me.M["k"] = v` is; through a module that `sys.modules` gives, the
    /// module's names may be bound unseen.
    fn subscript(&mut self, item: &'a ExprSubscript, scope: usize) {
        if matches!(item.ctx, ExprContext::Load) {
            self.leaves(&item.value, scope);
        } else if let Expr::Name(name) = &*item.value {
            self.changed.insert((scope, name.id.as_str()));
        } else if let Expr::Attribute(attribute) = &*item.value {
            self.changed.insert((0, attribute.attr.id.as_str()));
            if let Some((module, through)) = given_module(&attribute.value) {
                self.writes.module(module, through);
            }
        }
        self.push([&*item.value, &*item.slice], scope, FREE);
    }

    /// Keeps that `argument`, given to `.join`, where it is a name or a
    /// branch of a conditional that is one, is read by going through it.
    fn joins(&mut self, argument: &'a Expr, scope: usize) {
        let mut each = vec![argument];
        while let Some(argument) = each.pop() {
            if let Expr::If(either) = argument {
                each.extend([&*either.body, &*either.orelse]);
            } else {
                self.leaves(argument, scope);
            }
        }
    }

    /// Adds the step of an attribute, and keeps it where it may write a
    /// module's names: read on a frame or a function, or assigned, deleted
    /// or its `__dict__` read on a module that `sys.modules` gives.
    fn attribute(&mut self, attribute: &'a ExprAttribute, scope: usize) {
        let owner = if let Expr::Name(owner) = &*attribute.value {
            Some(owner.id.as_str())
        } else {
            None
        };
        let attr = attribute.attr.id.as_str();
        self.writes.attribute(owner, attr);
        if let Some(owner) = owner {
            if !matches!(attribute.ctx, ExprContext::Load) {
                self.changed.insert((scope, owner));
            } else if LEAVES.contains(&attr) {
                self.leaves(&attribute.value, scope);
            }
        }
        let writes = !matches!(attribute.ctx, ExprContext::Load) || attr == "__dict__";
        if writes && let Some((owner, through)) = given_module(&attribute.value) {
            self.writes.module(owner, through);
        }
        self.push([&*attribute.value], scope, FREE);
    }
}

/// The methods that read a collection and leave it as it is: its keys, its
/// values, its items, one item, a copy, a count and a place.
const LEAVES: [&str; 7] = ["keys", "values", "items", "get", "copy", "count", "index"];

/// Returns whether a call of `exec` or `eval` gives the code a namespace of
/// its own: a dict built in place, a display or a comprehension, as its
/// second argument or as `globals=`. `None`, a name or any other argument
/// may be the module's own namespace, and so is none.
fn namespaced(call: &ExprCall) -> bool {
    let arguments = &call.arguments;
    if arguments.args.iter().any(Expr::is_starred_expr) {
        return false;
    }
    let globals = arguments.args.get(1).or_else(|| {
        arguments
            .keywords
            .iter()
            .find(|keyword| {
                keyword
                    .arg
                    .as_ref()
                    .is_some_and(|name| name.id.as_str() == "globals")
            })
            .map(|keyword| &keyword.value)
    });
    globals.is_some_and(|globals| matches!(globals, Expr::Dict(_) | Expr::DictComp(_)))
}

/// Returns the name on which `sys.modules` is read where `expression` is a
/// module that the mapping gives, by a subscript or `.get(…)`, with what the
/// name may be: `sys`, whose `modules` it reads, or the mapping itself.
fn given_module(expression: &Expr) -> Option<(&str, Through)> {
    let mapping = if let Expr::Subscript(item) = expression {
        &*item.value
    } else if let Expr::Call(call) = expression
        && let Expr::Attribute(method) = &*call.func
        && method.attr.id.as_str() == "get"
    {
        &*method.value
    } else {
        return None;
    };
    if let Expr::Attribute(modules) = mapping
        && modules.attr.id.as_str() == "modules"
        && let Expr::Name(owner) = &*modules.value
    {
        return Some((owner.id.as_str(), Through::System));
    }
    if let Expr::Name(mapping) = mapping {
        return Some((mapping.id.as_str(), Through::Modules));
    }
    None
}

/// Returns the items of `expression`, in order, where it is a list or a
/// tuple, or lists and tuples joined by `+`.
fn listed(expression: &Expr) -> Option<Vec<&Expr>> {
    if let Expr::List(ExprList { elts, .. }) | Expr::Tuple(ExprTuple { elts, .. }) = expression {
        return Some(elts.iter().collect());
    }
    let Expr::BinOp(operation) = expression else {
        return None;
    };
    if operation.op != Operator::Add {
        return None;
    }
    let mut items = listed(&operation.left)?;
    items.extend(listed(&operation.right)?);
    Some(items)
}

/// Returns the program's arguments that `arguments`, a call's positional
/// arguments, pass as `passes` says, but the program's own name, which
/// Python never reads as an option; a list not written in place is kept as
/// one item, which is not worked out. None, so that the program is not
/// worked out, where an argument up to the own name's place is starred, a
/// list's first item written in place among them: the path or the own
/// name may then stand anywhere.
fn passed(arguments: &[Expr], passes: Passes) -> Option<Vec<&Expr>> {
    let path = match passes {
        Passes::Each => return Some(arguments.iter().collect()),
        Passes::Named(path) | Passes::Listed(path) => path,
    };
    if arguments.iter().take(path + 2).any(Expr::is_starred_expr) {
        return None;
    }
    let mut items: Vec<&Expr> = arguments.get(path).into_iter().collect();
    if let Passes::Listed(_) = passes {
        let list = arguments.get(path + 1);
        match list.and_then(listed) {
            Some(listed) if listed.first().is_some_and(|name| name.is_starred_expr()) => {
                return None;
            }
            Some(listed) => items.extend(listed.into_iter().skip(1)),
            None => items.extend(list),
        }
    } else {
        items.extend(arguments.iter().skip(path + 2));
    }
    Some(items)
}
