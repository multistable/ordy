// SPDX-License-Identifier: MIT OR Apache-2.0
//! The forms that are folded, each to an operation of `ordy-fold`; any
//! other expression is any string.
//!
//! A string literal is its text, `True`, `False` and `None` the text that
//! `str` gives them, and so is an integer within 64 bits. `a + b` is a
//! concatenation where either side is a string, and else may be arithmetic.
//! An f-string fills its fields, each with its expression's value where it
//! has no conversion other than `!s`, no format and no `=`. `t % args` and
//! `t.format(…)`, with `t` one known string, fill the template as
//! `template.rs` reads it; `sep.join(…)` joins the items of a tuple or a
//! list written in place, or that a name binds plainly and the file
//! changes nowhere, or of a slice of one by literal integers, or either of
//! two such in a conditional, a starred item standing for any number of any
//! strings; `str(x)`, where `str` is the builtin, is the value of `x`;
//! `a if c else b` the join of the two. A name is the join of the values of its
//! bindings where every binding in the scope that it is looked up in is a
//! plain assignment or a loop's, each folded in its own scope: a loop's
//! name is each item of a tuple, a list, a set or a mapping's keys, values
//! or items written in the loop, or that a name of the module binds plainly
//! and the file changes nowhere, of at most a width's items; or the name of
//! each module that a call listing modules gives, its prefix and any string
//! after it, as `info.name` of each `info` that it gives is. And
//! `__name__`, `__package__`, `__spec__.parent` and `X.__name__` are
//! anchors (`anchor.rs`), `a.b.__name__` too where `import a.b` binds `a`.
//! A name met again while its own value is folded, a step more than
//! [`DEEPEST`] below the expression read, and every value once the fuel is
//! out (`fuel.rs`) are any string, a `str` where its form makes it one
//! (`stringly`), so that a call that names modules only by a string reads
//! it still.
//!
//! The ways that an expression may take, each item of a loop, each branch
//! of a conditional that `.join` reads and each count of a starred item,
//! are cases (`alternatives`): the expression read is folded once for each
//! way that the cases that it reads may take together, where they take at
//! most a width's, so that one prefix of each, and not the start that they
//! all share, is read. A conditional elsewhere is the join of its two
//! branches, folded once, as a name's value that many expressions share
//! is.

use std::collections::HashMap;

use ruff_python_ast::{
    ConversionFlag, Expr, ExprBinOp, ExprCall, ExprFString, FStringPartRef, InterpolatedElement,
    InterpolatedStringElement, Number, Operator,
};

use super::anchor::{Folding, Start};
use super::fuel::{Fuel, WIDTH};
use super::scopes::{Name, Scopes};

mod joins;
mod modules;
mod names;

/// The deepest step of folding, counted from the expression read: each
/// operand and each name followed is a step.
pub(super) const DEEPEST: usize = 64;

/// What an expression may be in one of several ways, which are folded
/// apart.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(super) enum Case<'a> {
    /// The name that a loop binds in the scope at the index: one way for
    /// each item.
    Each(usize, Name<'a>),
    /// A conditional, by its address: its body, or what follows its `else`.
    Either(usize),
    /// How many items a starred item holds, by its address, in as many ways
    /// as the second says: each count below the last, and the last for so
    /// many or more.
    Run(usize, usize),
}

/// The folding of one file's expressions.
pub(super) struct Folder<'a, 's> {
    /// The file's scopes and bindings.
    pub(super) scopes: &'s Scopes<'a>,
    /// The characters that the folding may still make.
    pub(super) fuel: Fuel,
    /// The value of each name in each scope that binds it, once folded,
    /// where it reads no case, shared with each expression that reads it and
    /// never copied.
    memo: HashMap<(usize, Name<'a>), Folding>,
    /// The value of each name that reads a case, for the reading under way
    /// alone.
    cased: HashMap<(usize, Name<'a>), Folding>,
    /// The way that each case takes on the reading under way, where one is
    /// fixed.
    fixed: HashMap<Case<'a>, usize>,
    /// The cases met while the expression read is folded, each once, with
    /// how many ways it may take.
    met: Vec<(Case<'a>, usize)>,
    /// How many times a case was read: a name whose folding reads one reads
    /// a case itself.
    reads: usize,
    /// The items that each loop's name takes, once folded, where they read
    /// no case.
    looped: HashMap<(usize, Name<'a>), Vec<Folding>>,
    /// The names whose values are being folded.
    open: Vec<(usize, Name<'a>)>,
}

impl<'a, 's> Folder<'a, 's> {
    /// Returns the folding of a file of `bytes` bytes, whose scopes are
    /// `scopes`.
    pub(super) fn new(scopes: &'s Scopes<'a>, bytes: usize) -> Self {
        Self {
            scopes,
            fuel: Fuel::of(bytes),
            memo: HashMap::new(),
            cased: HashMap::new(),
            fixed: HashMap::new(),
            met: Vec::new(),
            reads: 0,
            looped: HashMap::new(),
            open: Vec::new(),
        }
    }

    /// Returns what `expression`, read in the scope at `scope`, may be, in
    /// each way that the cases that it reads may take together: one folding
    /// for each, where they take at most a width's ways, and else the one
    /// folding of every way at once. A case is told apart on a reading only
    /// where the ways fixed so far leave it to be read, as the branch of a
    /// conditional that is not taken is not.
    pub(super) fn alternatives(&mut self, expression: &'a Expr, scope: usize) -> Vec<Folding> {
        let mut each = Vec::new();
        let mut whole = None;
        let mut waiting = vec![HashMap::new()];
        while let Some(fixed) = waiting.pop() {
            self.fixed = fixed;
            self.cased.clear();
            self.met.clear();
            let made = self.fold(expression, scope, 0);
            let Some((case, ways)) = self.met.first().cloned() else {
                each.push(made);
                continue;
            };
            let whole = whole.get_or_insert(made);
            if each.len() + waiting.len() + ways > WIDTH.strings() {
                each = vec![whole.clone()];
                break;
            }
            for way in (0..ways).rev() {
                let mut next = self.fixed.clone();
                next.insert(case.clone(), way);
                waiting.push(next);
            }
        }
        self.fixed.clear();
        self.cased.clear();
        self.met.clear();
        each
    }

    /// Returns the way that `case`, of `ways` ways, takes on the reading
    /// under way, where one is fixed, and keeps it among those met where
    /// none is.
    fn case(&mut self, case: Case<'a>, ways: usize) -> Option<usize> {
        self.reads += 1;
        if let Some(way) = self.fixed.get(&case) {
            return Some(*way);
        }
        if !self.met.iter().any(|(met, _)| *met == case) {
            self.met.push((case, ways));
        }
        None
    }

    /// Returns what `expression`, read in the scope at `scope`, may be,
    /// `depth` steps below the expression read.
    pub(super) fn fold(&mut self, expression: &'a Expr, scope: usize, depth: usize) -> Folding {
        if depth > DEEPEST || self.fuel.out() {
            return if self.stringly(expression, scope, 0) {
                Folding::any_string()
            } else {
                Folding::anything()
            };
        }
        let depth = depth + 1;
        match expression {
            Expr::StringLiteral(literal) => {
                Folding::string(self.fuel.literal(literal.value.to_str()))
            }
            Expr::FString(text) => self.fstring(text, scope, depth),
            Expr::BooleanLiteral(boolean) => {
                let text = if boolean.value { "True" } else { "False" };
                Folding::value(self.fuel.literal(text))
            }
            Expr::NoneLiteral(_) => Folding::value(self.fuel.literal("None")),
            Expr::NumberLiteral(number) => match &number.value {
                Number::Int(integer) => integer.as_i64().map_or_else(Folding::anything, |value| {
                    Folding::value(self.fuel.literal(&value.to_string()))
                }),
                Number::Float(_) | Number::Complex { .. } => Folding::anything(),
            },
            Expr::BinOp(operation) => self.operation(operation, scope, depth),
            Expr::Call(call) => self.call(call, scope, depth),
            Expr::If(either) => {
                let body = self.fold(&either.body, scope, depth);
                let orelse = self.fold(&either.orelse, scope, depth);
                body.or(orelse, &mut self.fuel)
            }
            Expr::Name(name) => self.name(name.id.as_str(), scope, depth),
            Expr::Attribute(attribute) => self.attribute(attribute, scope, depth),
            Expr::BoolOp(_)
            | Expr::Named(_)
            | Expr::UnaryOp(_)
            | Expr::Lambda(_)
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
            | Expr::TString(_)
            | Expr::BytesLiteral(_)
            | Expr::EllipsisLiteral(_)
            | Expr::Subscript(_)
            | Expr::Starred(_)
            | Expr::List(_)
            | Expr::Tuple(_)
            | Expr::Slice(_)
            | Expr::IpyEscapeCommand(_) => Folding::anything(),
        }
    }

    /// Returns whether `expression`, read in the scope at `scope`, is a
    /// `str` by its form alone, as the folding finds it with no fuel: a
    /// literal, an f-string, `+` with such an operand, `%`, `.format` or
    /// `.join` on such a template or separator, `str(…)` where the scope
    /// reads the builtin, or a conditional of two such branches; `depth`
    /// steps below the expression first asked, to [`DEEPEST`].
    fn stringly(&self, expression: &Expr, scope: usize, depth: usize) -> bool {
        if depth > DEEPEST {
            return false;
        }
        let depth = depth + 1;
        if let Expr::BinOp(operation) = expression {
            let left = self.stringly(&operation.left, scope, depth);
            return match operation.op {
                Operator::Mod => left,
                Operator::Add => left || self.stringly(&operation.right, scope, depth),
                Operator::Sub
                | Operator::Mult
                | Operator::MatMult
                | Operator::Div
                | Operator::Pow
                | Operator::LShift
                | Operator::RShift
                | Operator::BitOr
                | Operator::BitXor
                | Operator::BitAnd
                | Operator::FloorDiv => false,
            };
        }
        if let Expr::Call(call) = expression {
            if let Expr::Attribute(method) = &*call.func
                && matches!(method.attr.id.as_str(), "format" | "join")
            {
                return self.stringly(&method.value, scope, depth);
            }
            return matches!(&*call.func, Expr::Name(called) if called.id.as_str() == "str")
                && self.scopes.given(scope, "str");
        }
        if let Expr::If(either) = expression {
            return self.stringly(&either.body, scope, depth)
                && self.stringly(&either.orelse, scope, depth);
        }
        matches!(expression, Expr::StringLiteral(_) | Expr::FString(_))
    }

    /// Returns the value of an empty string, the start of a template.
    pub(super) fn empty(&mut self) -> Folding {
        Folding::string(self.fuel.literal(""))
    }

    /// Returns `made` followed by the text `text`.
    pub(super) fn text(&mut self, made: Folding, text: &str) -> Folding {
        let text = Folding::string(self.fuel.literal(text));
        made.then(text, &mut self.fuel)
    }

    /// Returns `made` followed by any string.
    pub(super) fn open(&mut self, made: Folding) -> Folding {
        made.then(Folding::anything(), &mut self.fuel)
    }

    /// Returns the value of an f-string: its parts in a row.
    fn fstring(&mut self, text: &'a ExprFString, scope: usize, depth: usize) -> Folding {
        let mut made = self.empty();
        for part in &text.value {
            match part {
                FStringPartRef::Literal(literal) => made = self.text(made, &literal.value),
                FStringPartRef::FString(formatted) => {
                    for element in &formatted.elements {
                        made = match element {
                            InterpolatedStringElement::Literal(literal) => {
                                self.text(made, &literal.value)
                            }
                            InterpolatedStringElement::Interpolation(field) => {
                                let value = self.field(field, scope, depth);
                                made.then(value, &mut self.fuel)
                            }
                        };
                    }
                }
            }
        }
        made
    }

    /// Returns the value of one field of an f-string: its expression's,
    /// where it is written with no conversion other than `!s`, no format
    /// and no `=`.
    fn field(&mut self, field: &'a InterpolatedElement, scope: usize, depth: usize) -> Folding {
        let plain = matches!(field.conversion, ConversionFlag::None | ConversionFlag::Str);
        if plain && field.format_spec.is_none() && field.debug_text.is_none() {
            self.fold(&field.expression, scope, depth)
        } else {
            Folding::anything()
        }
    }

    /// Returns the value of `a + b` and of `t % args`.
    fn operation(&mut self, operation: &'a ExprBinOp, scope: usize, depth: usize) -> Folding {
        match operation.op {
            Operator::Add => {
                let left = self.fold(&operation.left, scope, depth);
                let right = self.fold(&operation.right, scope, depth);
                if left.text || right.text {
                    left.then(right, &mut self.fuel)
                } else {
                    Folding::anything()
                }
            }
            Operator::Mod => {
                let left = self.fold(&operation.left, scope, depth);
                match left.known().map(str::to_owned) {
                    Some(template) => self.percent(&template, &operation.right, scope, depth),
                    None => Folding {
                        text: left.text,
                        ..Folding::anything()
                    },
                }
            }
            Operator::Sub
            | Operator::Mult
            | Operator::MatMult
            | Operator::Div
            | Operator::Pow
            | Operator::LShift
            | Operator::RShift
            | Operator::BitOr
            | Operator::BitXor
            | Operator::BitAnd
            | Operator::FloorDiv => Folding::anything(),
        }
    }

    /// Returns the value of a call: `t.format(…)`, `sep.join(…)` or `str(x)`.
    fn call(&mut self, call: &'a ExprCall, scope: usize, depth: usize) -> Folding {
        let arguments = &call.arguments;
        if let Expr::Attribute(method) = &*call.func {
            let receiver = method.attr.id.as_str();
            if receiver == "format" {
                let template = self.fold(&method.value, scope, depth);
                return match template.known().map(str::to_owned) {
                    Some(template) => self.format(&template, arguments, scope, depth),
                    None => Folding {
                        text: template.text,
                        ..Folding::anything()
                    },
                };
            }
            if receiver == "join" {
                let separator = self.fold(&method.value, scope, depth);
                if !separator.text {
                    return Folding::anything();
                }
                return self.joined(separator, arguments, scope, depth);
            }
        }
        if let Expr::Name(called) = &*call.func
            && called.id.as_str() == "str"
            && self.scopes.given(scope, "str")
            && arguments.keywords.is_empty()
        {
            return match &*arguments.args {
                [] => self.empty(),
                [argument] if !argument.is_starred_expr() => {
                    let value = self.fold(argument, scope, depth);
                    Folding {
                        text: true,
                        ..value
                    }
                }
                [_, ..] => Folding::any_string(),
            };
        }
        Folding::anything()
    }

    /// Returns the prefix of the names that a call listing the modules of
    /// `path`, read in the scope at `scope`, gives where it is given no
    /// prefix: where `path` is `X.__path__` of an imported `X`, or
    /// `__path__` alone, its module's, the anchor followed by a dot; any
    /// string otherwise.
    pub(super) fn path(&mut self, path: &'a Expr, scope: usize) -> Folding {
        let anchored = if let Expr::Name(name) = path
            && name.id.as_str() == "__path__"
        {
            Folding::anchored(Start::Module)
        } else if let Expr::Attribute(attribute) = path
            && attribute.attr.id.as_str() == "__path__"
        {
            if let Expr::Name(owner) = &*attribute.value {
                self.imported(owner.id.as_str(), scope)
            } else {
                self.submodule(&attribute.value, scope)
            }
        } else {
            return Folding::any_string();
        };
        if anchored.start.is_none() {
            return Folding::any_string();
        }
        self.text(anchored, ".")
    }

    /// Returns how many strings the values of the names folded so far hold,
    /// and their bytes, each value counted once however many names share
    /// it: a copy of a value where a name reads another would count again.
    #[cfg(test)]
    #[expect(
        clippy::iter_over_hash_type,
        reason = "a sum of the values, which no order changes"
    )]
    pub(super) fn held(&self) -> (u64, u64) {
        let mut counted = std::collections::BTreeSet::new();
        let (mut strings, mut bytes) = (0, 0);
        for folding in self.memo.values() {
            if counted.insert(std::rc::Rc::as_ptr(&folding.rest).addr()) {
                let texts: Vec<&str> = match folding.rest.shape() {
                    fold::Shape::Exact(text) => vec![text],
                    fold::Shape::Several(many) => many.iter().map(String::as_str).collect(),
                    fold::Shape::Open { prefix, suffix } => vec![prefix, suffix],
                    fold::Shape::Nothing | fold::Shape::Anything => Vec::new(),
                };
                strings += texts.len() as u64;
                bytes += texts.iter().map(|text| text.len() as u64).sum::<u64>();
            }
        }
        (strings, bytes)
    }
}

/// Returns the address of `expression`, which names it while its file is
/// folded.
fn address(expression: &Expr) -> usize {
    std::ptr::from_ref(expression).addr()
}

/// Returns whether the module holds `name` before its first statement: a
/// builtin, or a name such as `__file__` that its place gives. A module that
/// binds such a name may read it before it does, and gets Python's.
pub(super) fn before_the_file(name: &str) -> bool {
    (name.len() > 4 && name.starts_with("__") && name.ends_with("__"))
        || super::builtins::BUILTINS.binary_search(&name).is_ok()
}
