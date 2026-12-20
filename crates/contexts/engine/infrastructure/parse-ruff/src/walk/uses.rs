// SPDX-License-Identifier: MIT OR Apache-2.0
//! Finds where a name that an import binds is used by code that runs while
//! its module loads, as Python 3.15 runs it, read wide where the text does
//! not decide.
//!
//! The statements say which of their expressions run where they stand
//! (`statements.rs`); this file goes through one such expression, by a list
//! of steps and no call of itself, so that no depth of the expression is
//! spent on the stack, and in the order that the text is written, so that
//! the first use met is the first written. Every part of the expression
//! counts, a comprehension, a generator expression, an f-string and a
//! t-string among them, and the defaults of a `lambda`; the body of a
//! `lambda` does not, and neither does an annotation, which no step reads.
//! A name is used where it is read: where it is bound again or deleted, it
//! is not, and a name that a comprehension binds for itself is its own
//! inside it, save in its first iterable, which is read where the
//! comprehension stands.

use ruff_python_ast::{
    ArgOrKeyword, Arguments, Comprehension, Expr, ExprContext, FStringPartRef,
    InterpolatedStringElement, InterpolatedStringElements, Parameters, Pattern, StmtAugAssign,
};

use super::shape::{Shape, bound, shape};
use super::statements::Walk;

/// One step of reading the uses of an expression.
pub(super) enum Step<'a> {
    /// Read an expression.
    Read(&'a Expr),
    /// Read the fields of an f-string or a t-string, or of a format.
    Fields(&'a InterpolatedStringElements),
    /// Read a pattern of a `case`.
    Pattern(&'a Pattern),
    /// Make a comprehension's own names not seen, from one up to another.
    Hide(usize, usize),
    /// Make them seen again.
    Show(usize, usize),
    /// Forget a comprehension's own names, from one on.
    Leave(usize),
}

impl<'a> Walk<'a> {
    /// Takes a reading of `name` at `offset`, by code that runs while the
    /// module loads: each import that binds the name and waits for its
    /// first use takes this place, and waits no longer. Inside a loop the
    /// place is kept for an import that the loop's body writes later. A
    /// name that a comprehension around the reading binds is that
    /// comprehension's own.
    pub(super) fn used(&mut self, name: &'a str, offset: usize) {
        if self.own.holds(name) {
            return;
        }
        let waits = self.waiting.contains_key(name);
        if !waits && self.loops == 0 {
            return;
        }
        let place = self.lines.place(offset);
        if self.loops > 0 {
            self.early.entry(name).or_insert(place);
        }
        for at in self.waiting.remove(name).unwrap_or_default() {
            if let Some(import) = self.found.imports.get_mut(at) {
                import.used_while_loading = Some(place);
            }
        }
    }

    /// Reads the uses in `expression`, where it runs while the module
    /// loads.
    pub(super) fn loaded(&mut self, expression: &'a Expr) {
        if self.idle == 0 {
            self.steps.push(Step::Read(expression));
            self.run();
        }
    }

    /// Reads the uses in `expression`, if there is one.
    pub(super) fn loaded_if(&mut self, expression: Option<&'a Expr>) {
        if let Some(expression) = expression {
            self.loaded(expression);
        }
    }

    /// Reads an augmented assignment, which reads its target before it
    /// binds it: a name that it augments is used there.
    pub(super) fn augmented(&mut self, assign: &'a StmtAugAssign) {
        self.binds(&assign.target);
        if self.idle == 0 {
            if let Shape::Name(name) = shape(&assign.target) {
                self.used(name.id.as_str(), name.range.start().to_usize());
            } else {
                self.loaded(&assign.target);
            }
            self.loaded(&assign.value);
        }
        self.augments(assign);
    }

    /// Reads the uses in the default values of `parameters`, which run
    /// where their `def` or their `lambda` stands.
    pub(super) fn defaults(&mut self, parameters: &'a Parameters) {
        if self.idle == 0 {
            self.parameters(parameters);
            self.run();
        }
    }

    /// Reads the uses in `arguments`, a call's or a class's.
    pub(super) fn arguments(&mut self, arguments: &'a Arguments) {
        if self.idle == 0 {
            self.given(arguments);
            self.run();
        }
    }

    /// Reads the uses in `pattern`, and the names that it binds.
    pub(super) fn patterned(&mut self, pattern: &'a Pattern) {
        if self.idle == 0 {
            self.steps.push(Step::Pattern(pattern));
            self.run();
        }
    }

    /// Takes each step that waits, the last added first, until none waits.
    fn run(&mut self) {
        while let Some(step) = self.steps.pop() {
            match step {
                Step::Read(expression) => self.read(expression),
                Step::Fields(fields) => self.fields(fields),
                Step::Pattern(pattern) => self.pattern(pattern),
                Step::Hide(from, to) => self.own.hide(from, to),
                Step::Show(from, to) => self.own.show(from, to),
                Step::Leave(from) => self.own.leave(from),
            }
        }
    }

    /// Adds a step for each of `expressions`, so that they are read in the
    /// order written.
    fn each(&mut self, expressions: impl DoubleEndedIterator<Item = &'a Expr>) {
        self.steps.extend(expressions.rev().map(Step::Read));
    }

    /// Adds a step for each default value of `parameters`.
    fn parameters(&mut self, parameters: &'a Parameters) {
        let defaults: Vec<&Expr> = parameters
            .iter_non_variadic_params()
            .filter_map(|parameter| parameter.default.as_deref())
            .collect();
        self.each(defaults.into_iter());
    }

    /// Adds a step for each argument of `arguments`, in the order written.
    fn given(&mut self, arguments: &'a Arguments) {
        let values: Vec<&Expr> = arguments
            .iter_source_order()
            .map(|argument| match argument {
                ArgOrKeyword::Arg(value) => value,
                ArgOrKeyword::Keyword(keyword) => &keyword.value,
            })
            .collect();
        self.each(values.into_iter());
    }

    /// Adds the steps of a comprehension or a generator expression: its
    /// `elements`, then each `for` clause's target, iterable and conditions,
    /// with the names that the clauses bind as its own throughout, save in
    /// the first iterable.
    fn comprehension(&mut self, generators: &'a [Comprehension], elements: [Option<&'a Expr>; 2]) {
        let from = self.own.len();
        let mut names = Vec::new();
        for generator in generators {
            bound(&generator.target, &mut names);
        }
        for name in names {
            self.own.add(name.id.as_str());
        }
        let to = self.own.len();
        self.steps.push(Step::Leave(from));
        for (at, generator) in generators.iter().enumerate().rev() {
            self.each(generator.ifs.iter());
            if at == 0 {
                self.steps.push(Step::Show(from, to));
                self.steps.push(Step::Read(&generator.iter));
                self.steps.push(Step::Hide(from, to));
            } else {
                self.steps.push(Step::Read(&generator.iter));
            }
            self.steps.push(Step::Read(&generator.target));
        }
        self.each(elements.into_iter().flatten());
    }

    /// Adds a step for each field of `fields`: its expression, and then the
    /// fields of its format.
    fn fields(&mut self, fields: &'a InterpolatedStringElements) {
        for field in fields.iter().rev() {
            match field {
                InterpolatedStringElement::Interpolation(field) => {
                    if let Some(format) = &field.format_spec {
                        self.steps.push(Step::Fields(&format.elements));
                    }
                    self.steps.push(Step::Read(&field.expression));
                }
                InterpolatedStringElement::Literal(_) => {}
            }
        }
    }

    /// Reads one pattern: the expressions that it compares with are read,
    /// each pattern inside it waits its turn, and a name that it binds is a
    /// binding of a name list where it names one.
    fn pattern(&mut self, pattern: &'a Pattern) {
        match pattern {
            Pattern::MatchValue(value) => self.steps.push(Step::Read(&value.value)),
            Pattern::MatchSingleton(_) => {}
            Pattern::MatchSequence(sequence) => {
                self.steps
                    .extend(sequence.patterns.iter().rev().map(Step::Pattern));
            }
            Pattern::MatchMapping(mapping) => {
                if let Some(rest) = &mapping.rest {
                    self.rebinds(rest.id.as_str());
                }
                self.steps
                    .extend(mapping.patterns.iter().rev().map(Step::Pattern));
                self.each(mapping.keys.iter());
            }
            Pattern::MatchClass(class) => {
                let keywords = class.arguments.keywords.iter().rev();
                self.steps
                    .extend(keywords.map(|keyword| Step::Pattern(&keyword.pattern)));
                let patterns = class.arguments.patterns.iter().rev();
                self.steps.extend(patterns.map(Step::Pattern));
                self.steps.push(Step::Read(&class.cls));
            }
            Pattern::MatchStar(star) => {
                if let Some(name) = &star.name {
                    self.rebinds(name.id.as_str());
                }
            }
            Pattern::MatchAs(named) => {
                if let Some(name) = &named.name {
                    self.rebinds(name.id.as_str());
                }
                if let Some(pattern) = &named.pattern {
                    self.steps.push(Step::Pattern(pattern));
                }
            }
            Pattern::MatchOr(either) => {
                self.steps
                    .extend(either.patterns.iter().rev().map(Step::Pattern));
            }
        }
    }

    /// Reads one expression: a name that is read is a use, and each part of
    /// any other kind waits its turn, in the order written. Every kind of
    /// expression is named, so that a kind that another version of the
    /// parser adds stops the build here.
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each of the parser's kinds of expression, matched in full: the list is as long as the kinds are many"
    )]
    fn read(&mut self, expression: &'a Expr) {
        match expression {
            Expr::Name(name) => {
                if matches!(name.ctx, ExprContext::Load) {
                    self.used(name.id.as_str(), name.range.start().to_usize());
                }
            }
            Expr::BoolOp(joined) => self.each(joined.values.iter()),
            Expr::Named(named) => {
                // The name that `:=` binds is no use, and a binding of a
                // name list where it names one.
                let mut targets = Vec::new();
                bound(&named.target, &mut targets);
                for target in targets {
                    self.rebinds(target.id.as_str());
                }
                self.steps.push(Step::Read(&named.value));
            }
            Expr::BinOp(joined) => self.each([&*joined.left, &*joined.right].into_iter()),
            Expr::UnaryOp(unary) => self.steps.push(Step::Read(&unary.operand)),
            Expr::Lambda(lambda) => {
                // The body runs when the lambda is called; its defaults run
                // where it stands.
                if let Some(parameters) = &lambda.parameters {
                    self.parameters(parameters);
                }
            }
            Expr::If(either) => {
                self.each([&*either.body, &*either.test, &*either.orelse].into_iter());
            }
            Expr::Dict(dict) => {
                for item in dict.items.iter().rev() {
                    self.steps.push(Step::Read(&item.value));
                    if let Some(key) = &item.key {
                        self.steps.push(Step::Read(key));
                    }
                }
            }
            Expr::Set(set) => self.each(set.elts.iter()),
            Expr::List(list) => self.each(list.elts.iter()),
            Expr::Tuple(tuple) => self.each(tuple.elts.iter()),
            Expr::ListComp(list) => self.comprehension(&list.generators, [Some(&list.elt), None]),
            Expr::SetComp(set) => self.comprehension(&set.generators, [Some(&set.elt), None]),
            Expr::DictComp(dict) => {
                self.comprehension(&dict.generators, [dict.key.as_deref(), Some(&dict.value)]);
            }
            // Whether a generator expression is consumed where it stands is
            // not in the text, so it is read as a comprehension is.
            Expr::Generator(generator) => {
                self.comprehension(&generator.generators, [Some(&generator.elt), None]);
            }
            Expr::Await(awaited) => self.steps.push(Step::Read(&awaited.value)),
            Expr::Yield(yielded) => {
                if let Some(value) = &yielded.value {
                    self.steps.push(Step::Read(value));
                }
            }
            Expr::YieldFrom(yielded) => self.steps.push(Step::Read(&yielded.value)),
            Expr::Compare(compared) => self.each(compared.operands.iter()),
            Expr::Call(call) => {
                self.given(&call.arguments);
                self.steps.push(Step::Read(&call.func));
            }
            Expr::FString(text) => {
                for part in text.value.iter().collect::<Vec<_>>().into_iter().rev() {
                    match part {
                        FStringPartRef::FString(text) => {
                            self.steps.push(Step::Fields(&text.elements));
                        }
                        FStringPartRef::Literal(_) => {}
                    }
                }
            }
            Expr::TString(text) => {
                let texts: Vec<_> = text.value.iter().collect();
                self.steps.extend(
                    texts
                        .into_iter()
                        .rev()
                        .map(|text| Step::Fields(&text.elements)),
                );
            }
            Expr::Attribute(attribute) => self.steps.push(Step::Read(&attribute.value)),
            Expr::Subscript(item) => self.each([&*item.value, &*item.slice].into_iter()),
            Expr::Starred(starred) => self.steps.push(Step::Read(&starred.value)),
            Expr::Slice(slice) => {
                let parts = [&slice.lower, &slice.upper, &slice.step];
                let parts: Vec<&Expr> = parts
                    .into_iter()
                    .filter_map(|part| part.as_deref())
                    .collect();
                self.each(parts.into_iter());
            }
            Expr::StringLiteral(_)
            | Expr::BytesLiteral(_)
            | Expr::NumberLiteral(_)
            | Expr::BooleanLiteral(_)
            | Expr::NoneLiteral(_)
            | Expr::EllipsisLiteral(_)
            | Expr::IpyEscapeCommand(_) => {}
        }
    }
}
