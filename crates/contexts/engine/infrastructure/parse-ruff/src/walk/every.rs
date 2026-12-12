// SPDX-License-Identifier: MIT OR Apache-2.0
//! Goes through every expression that a statement writes, wherever it runs
//! and whatever it is: a decorator, a default, an annotation, the body of a
//! `lambda`, a field of an f-string or of a t-string, a pattern of a
//! `case`. It looks for the strings and the calls that name modules
//! (`strings.rs`), the chains (`chains.rs`) and the calls of pytest
//! (`pytest.rs`) that the facts keep; and, wherever it runs, a method
//! called on `globals()`, which binds the module's `__name__`, and a `:=`
//! or a `case` capture of a name that the scope declares `global`, which
//! binds it in the module's scope (2.6). A `lambda`'s body is a scope of
//! its own, which declares nothing `global`: a `:=` there binds the
//! lambda's own name.
//!
//! The statements say when their expressions are looked at
//! (`statements.rs`), each where it is written, so that the innermost
//! enclosure of each is the one that the statement stands in, and the
//! first place of a text is the first written. An expression is gone
//! through by a list of steps and no call of itself, as `uses.rs` goes
//! through one, so that no depth of the expression is spent on the stack.

use ruff_python_ast::{
    ArgOrKeyword, Arguments, Comprehension, Expr, FStringPartRef, InterpolatedStringElement,
    InterpolatedStringElements, Pattern, TypeParam, TypeParams,
};

use super::names::on_globals;
use super::spelled::Scope;
use super::statements::Walk;

/// One step of looking at the expressions of a statement.
pub(super) enum Look<'a> {
    /// Look at an expression.
    Expression(&'a Expr),
    /// Look at the fields of an f-string or a t-string, or of a format.
    Fields(&'a InterpolatedStringElements),
    /// Look at a pattern of a `case`.
    Pattern(&'a Pattern),
    /// Enter the body of a `lambda`, a function's scope of its own.
    Enter,
    /// Leave the body of the `lambda` entered last.
    Leave,
}

impl<'a> Walk<'a> {
    /// Looks at `expression`, and at every expression inside it.
    pub(super) fn every(&mut self, expression: &'a Expr) {
        self.looks.push(Look::Expression(expression));
        self.look();
    }

    /// Looks at `expression`, if there is one.
    pub(super) fn every_if(&mut self, expression: Option<&'a Expr>) {
        if let Some(expression) = expression {
            self.every(expression);
        }
    }

    /// Looks at each of `expressions`, in the order written.
    pub(super) fn every_of(&mut self, expressions: impl DoubleEndedIterator<Item = &'a Expr>) {
        self.look_each(expressions);
        self.look();
    }

    /// Looks at `pattern`: the expressions that it compares with.
    pub(super) fn every_pattern(&mut self, pattern: &'a Pattern) {
        self.looks.push(Look::Pattern(pattern));
        self.look();
    }

    /// Looks at each argument of `arguments`, a call's or a class's.
    pub(super) fn every_argument(&mut self, arguments: &'a Arguments) {
        self.look_arguments(arguments);
        self.look();
    }

    /// Looks at the bound and the default of each type parameter of
    /// `parameters`, if there are any.
    pub(super) fn every_type_parameter(&mut self, parameters: Option<&'a TypeParams>) {
        let Some(parameters) = parameters else {
            return;
        };
        for parameter in &parameters.type_params {
            match parameter {
                TypeParam::TypeVar(variable) => {
                    self.every_if(variable.bound.as_deref());
                    self.every_if(variable.default.as_deref());
                }
                TypeParam::TypeVarTuple(variables) => self.every_if(variables.default.as_deref()),
                TypeParam::ParamSpec(specification) => {
                    self.every_if(specification.default.as_deref());
                }
            }
        }
    }

    /// Takes each step that waits, the last added first, until none waits.
    fn look(&mut self) {
        while let Some(look) = self.looks.pop() {
            match look {
                Look::Expression(expression) => self.seen(expression),
                Look::Fields(fields) => self.look_fields(fields),
                Look::Pattern(pattern) => self.look_pattern(pattern),
                Look::Enter => self.spelled.enter(Scope::Function),
                Look::Leave => self.spelled.leave(),
            }
        }
    }

    /// Adds a step for `expression`, unless it holds nothing that the
    /// facts keep and no expression inside it: a name or a literal other
    /// than a string, the most of what is written, takes no step.
    fn wait(&mut self, expression: &'a Expr) {
        if !leaf(expression) {
            self.looks.push(Look::Expression(expression));
        }
    }

    /// Adds a step for each of `expressions`, so that they are looked at in
    /// the order written.
    fn look_each(&mut self, expressions: impl DoubleEndedIterator<Item = &'a Expr>) {
        self.looks.extend(
            expressions
                .rev()
                .filter(|expression| !leaf(expression))
                .map(Look::Expression),
        );
    }

    /// Adds a step for each of `expressions`, which go only forwards, so
    /// that they are looked at in the order written: they are gathered in
    /// the list kept for it, which allocates nothing once it has grown.
    fn look_gathered(&mut self, expressions: impl Iterator<Item = &'a Expr>) {
        let mut gathered = std::mem::take(&mut self.gathered);
        gathered.extend(expressions);
        self.looks.extend(
            gathered
                .drain(..)
                .rev()
                .filter(|expression| !leaf(expression))
                .map(Look::Expression),
        );
        self.gathered = gathered;
    }

    /// Adds a step for each argument of `arguments`, in the order written.
    fn look_arguments(&mut self, arguments: &'a Arguments) {
        self.look_gathered(
            arguments
                .iter_source_order()
                .map(|argument| match argument {
                    ArgOrKeyword::Arg(value) => value,
                    ArgOrKeyword::Keyword(keyword) => &keyword.value,
                }),
        );
    }

    /// Adds the steps of a comprehension or a generator expression: its
    /// `elements`, then each `for` clause's target, iterable and conditions.
    fn look_comprehension(
        &mut self,
        generators: &'a [Comprehension],
        elements: [Option<&'a Expr>; 2],
    ) {
        for generator in generators.iter().rev() {
            self.look_each(generator.ifs.iter());
            self.wait(&generator.iter);
            self.wait(&generator.target);
        }
        self.look_each(elements.into_iter().flatten());
    }

    /// Adds a step for each field of `fields`: its expression, then the
    /// fields of its format. A literal part is no string of the facts.
    fn look_fields(&mut self, fields: &'a InterpolatedStringElements) {
        for field in fields.iter().rev() {
            match field {
                InterpolatedStringElement::Interpolation(field) => {
                    if let Some(format) = &field.format_spec {
                        self.looks.push(Look::Fields(&format.elements));
                    }
                    self.wait(&field.expression);
                }
                InterpolatedStringElement::Literal(_) => {}
            }
        }
    }

    /// Adds the steps of one pattern: each expression that it compares
    /// with, and each pattern inside it, in the order written.
    fn look_pattern(&mut self, pattern: &'a Pattern) {
        match pattern {
            Pattern::MatchValue(value) => self.wait(&value.value),
            Pattern::MatchSingleton(_) => {}
            Pattern::MatchStar(star) => {
                if let Some(name) = &star.name {
                    self.spelled.binds_global(name.id.as_str());
                }
            }
            Pattern::MatchSequence(sequence) => {
                self.looks
                    .extend(sequence.patterns.iter().rev().map(Look::Pattern));
            }
            Pattern::MatchMapping(mapping) => {
                if let Some(rest) = &mapping.rest {
                    self.spelled.binds_global(rest.id.as_str());
                }
                let pairs = mapping.keys.len().max(mapping.patterns.len());
                for at in (0..pairs).rev() {
                    if let Some(pattern) = mapping.patterns.get(at) {
                        self.looks.push(Look::Pattern(pattern));
                    }
                    if let Some(key) = mapping.keys.get(at) {
                        self.wait(key);
                    }
                }
            }
            Pattern::MatchClass(class) => {
                let keywords = class.arguments.keywords.iter().rev();
                self.looks
                    .extend(keywords.map(|keyword| Look::Pattern(&keyword.pattern)));
                let patterns = class.arguments.patterns.iter().rev();
                self.looks.extend(patterns.map(Look::Pattern));
                self.wait(&class.cls);
            }
            Pattern::MatchAs(named) => {
                if let Some(name) = &named.name {
                    self.spelled.binds_global(name.id.as_str());
                }
                if let Some(pattern) = &named.pattern {
                    self.looks.push(Look::Pattern(pattern));
                }
            }
            Pattern::MatchOr(either) => {
                self.looks
                    .extend(either.patterns.iter().rev().map(Look::Pattern));
            }
        }
    }

    /// Looks at one expression: a string literal, a chain and a call are
    /// read for what the facts keep, and each part of any kind waits its
    /// turn, in the order written. Every kind of expression is named, so
    /// that a kind that another version of the parser adds stops the build
    /// here.
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each of the parser's kinds of expression, matched in full: the list is as long as the kinds are many"
    )]
    fn seen(&mut self, expression: &'a Expr) {
        match expression {
            Expr::StringLiteral(literal) => self.literal(literal),
            Expr::Attribute(attribute) => {
                if let Some(root) = self.chain(attribute) {
                    self.wait(root);
                }
            }
            Expr::Call(call) => {
                if on_globals(call) {
                    self.spelled.rebinds_module_name();
                }
                self.folded(expression, call.range_start.to_usize());
                self.keep_call(call);
                self.keep_argv(expression);
                self.requested_by(call);
                self.look_arguments(&call.arguments);
                self.wait(&call.func);
            }
            Expr::BoolOp(joined) => self.look_each(joined.values.iter()),
            Expr::Named(named) => {
                if let Expr::Name(target) = &*named.target {
                    self.spelled.binds_global(target.id.as_str());
                }
                self.look_each([&*named.target, &*named.value].into_iter());
            }
            Expr::BinOp(joined) => {
                self.folded(expression, joined.range.start().to_usize());
                self.keep_argv(expression);
                self.look_each([&*joined.left, &*joined.right].into_iter());
            }
            Expr::UnaryOp(unary) => self.wait(&unary.operand),
            Expr::Lambda(lambda) => {
                // The body is looked at in a scope of its own, entered after
                // the defaults, which stand in the scope around it.
                self.looks.push(Look::Leave);
                self.wait(&lambda.body);
                self.looks.push(Look::Enter);
                if let Some(parameters) = &lambda.parameters {
                    self.look_gathered(
                        parameters
                            .iter_source_order()
                            .filter_map(ruff_python_ast::AnyParameterRef::default),
                    );
                }
            }
            Expr::If(either) => {
                self.look_each([&*either.body, &*either.test, &*either.orelse].into_iter());
            }
            Expr::Dict(dict) => {
                for item in dict.items.iter().rev() {
                    self.wait(&item.value);
                    if let Some(key) = &item.key {
                        self.wait(key);
                    }
                }
            }
            Expr::Set(set) => self.look_each(set.elts.iter()),
            Expr::List(list) => {
                self.keep_argv(expression);
                self.look_each(list.elts.iter());
            }
            Expr::Tuple(tuple) => {
                self.keep_argv(expression);
                self.look_each(tuple.elts.iter());
            }
            Expr::ListComp(list) => {
                self.look_comprehension(&list.generators, [Some(&list.elt), None]);
            }
            Expr::SetComp(set) => self.look_comprehension(&set.generators, [Some(&set.elt), None]),
            Expr::DictComp(dict) => {
                self.look_comprehension(&dict.generators, [dict.key.as_deref(), Some(&dict.value)]);
            }
            Expr::Generator(generator) => {
                self.look_comprehension(&generator.generators, [Some(&generator.elt), None]);
            }
            Expr::Await(awaited) => self.wait(&awaited.value),
            Expr::Yield(yielded) => {
                if let Some(value) = &yielded.value {
                    self.wait(value);
                }
            }
            Expr::YieldFrom(yielded) => self.wait(&yielded.value),
            Expr::Compare(compared) => self.look_each(compared.operands.iter()),
            Expr::FString(text) => {
                self.folded(expression, text.range.start().to_usize());
                for part in text.value.iter().collect::<Vec<_>>().into_iter().rev() {
                    match part {
                        FStringPartRef::FString(text) => {
                            self.looks.push(Look::Fields(&text.elements));
                        }
                        FStringPartRef::Literal(_) => {}
                    }
                }
            }
            Expr::TString(text) => {
                let texts: Vec<_> = text.value.iter().collect();
                self.looks.extend(
                    texts
                        .into_iter()
                        .rev()
                        .map(|text| Look::Fields(&text.elements)),
                );
            }
            Expr::Subscript(item) => self.look_each([&*item.value, &*item.slice].into_iter()),
            Expr::Starred(starred) => self.wait(&starred.value),
            Expr::Slice(slice) => {
                let parts = [&slice.lower, &slice.upper, &slice.step];
                self.look_each(parts.into_iter().filter_map(|part| part.as_deref()));
            }
            Expr::Name(_)
            | Expr::BytesLiteral(_)
            | Expr::NumberLiteral(_)
            | Expr::BooleanLiteral(_)
            | Expr::NoneLiteral(_)
            | Expr::EllipsisLiteral(_)
            | Expr::IpyEscapeCommand(_) => {}
        }
    }
}

/// Returns whether `expression` holds nothing that the facts keep and no
/// expression inside it.
fn leaf(expression: &Expr) -> bool {
    matches!(
        expression,
        Expr::Name(_)
            | Expr::NumberLiteral(_)
            | Expr::BooleanLiteral(_)
            | Expr::NoneLiteral(_)
            | Expr::EllipsisLiteral(_)
            | Expr::BytesLiteral(_)
            | Expr::IpyEscapeCommand(_)
    )
}
