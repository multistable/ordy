// SPDX-License-Identifier: MIT OR Apache-2.0
//! The names that a target, a parameter, a comprehension, a pattern, `:=`
//! and a `lambda` bind, each in its scope, with how each binds it.

use std::borrow::Cow;

use ruff_python_ast::{
    Comprehension, Expr, ExprLambda, Parameters, Pattern, TypeParam, TypeParams,
};

use super::Gather;
use super::expressions::{FREE, Step};
use crate::folded::scopes::{Each, How, Kind, Private};

impl<'a> Gather<'a> {
    /// Binds `name`, which `:=` binds in the scope at `scope`: in the
    /// nearest scope around that is no comprehension's.
    pub(super) fn walrus(&mut self, name: &'a str, scope: usize) {
        let mut binder = scope;
        while let Some(here) = self.scopes.get(binder)
            && here.kind == Kind::Comprehension
        {
            binder = here.parent.unwrap_or(0);
        }
        self.bind(binder, name, How::Other);
    }

    /// Adds the steps of a `lambda`: its defaults are read in the scope at
    /// `scope`, and its body in a scope of its own, where each parameter
    /// binds.
    pub(super) fn lambda(&mut self, lambda: &'a ExprLambda, scope: usize) {
        let inner = self.open(Kind::Function, scope);
        if let Some(parameters) = &lambda.parameters {
            for parameter in &**parameters {
                self.push(parameter.default(), scope, FREE);
                self.bind(inner, parameter.name().id.as_str(), How::Other);
            }
        }
        self.push([&*lambda.body], inner, FREE);
    }

    /// Adds the steps of a comprehension: its first iterable is read in the
    /// scope at `scope`; its targets bind, and the rest is read, in a scope
    /// of its own.
    pub(super) fn comprehension(
        &mut self,
        generators: &'a [Comprehension],
        elements: [Option<&'a Expr>; 2],
        scope: usize,
    ) {
        let inner = self.open(Kind::Comprehension, scope);
        self.push(elements.into_iter().flatten(), inner, FREE);
        for (at, generator) in generators.iter().enumerate() {
            let reads = if at == 0 { scope } else { inner };
            self.push([&generator.iter], reads, FREE);
            self.leaves(&generator.iter, reads);
            let over = Each {
                over: &generator.iter,
                scope: reads,
                at: None,
            };
            self.steps.push(Step::Each(&generator.target, over, inner));
            self.push(&generator.ifs, inner, FREE);
        }
    }

    /// Binds each name of `target`, and adds a step for what it reads.
    pub(super) fn bound(&mut self, target: &'a Expr, scope: usize) {
        if let Expr::Name(name) = target {
            self.bind(scope, name.id.as_str(), How::Other);
        } else if let Expr::Tuple(items) = target {
            self.steps
                .extend(items.elts.iter().map(|item| Step::Target(item, scope)));
        } else if let Expr::List(items) = target {
            self.steps
                .extend(items.elts.iter().map(|item| Step::Target(item, scope)));
        } else if let Expr::Starred(starred) = target {
            self.steps.push(Step::Target(&starred.value, scope));
        } else {
            self.steps.push(Step::Look(target, scope, FREE));
        }
    }

    /// Binds each name of `target`, a target of a `for` or of a
    /// comprehension, to what each item of what `over` goes through gives
    /// it: a name the item, and a name among the names of a tuple or a list
    /// with no starred one the item's element at its place; any other the
    /// way that `bound` binds it.
    pub(super) fn each_bound(&mut self, target: &'a Expr, over: Each<'a>, scope: usize) {
        if let Expr::Name(name) = target {
            self.bind(scope, name.id.as_str(), How::Each(over));
            return;
        }
        let items = if let Expr::Tuple(items) = target {
            Some(&items.elts)
        } else if let Expr::List(items) = target {
            Some(&items.elts)
        } else {
            None
        };
        let Some(items) =
            items.filter(|items| over.at.is_none() && !items.iter().any(Expr::is_starred_expr))
        else {
            self.bound(target, scope);
            return;
        };
        for (at, item) in items.iter().enumerate() {
            if let Expr::Name(name) = item {
                let element = Each {
                    at: Some(at),
                    ..over
                };
                self.bind(scope, name.id.as_str(), How::Each(element));
            } else {
                self.steps.push(Step::Target(item, scope));
            }
        }
    }

    /// Binds each name that `pattern` captures, and adds a step for each
    /// expression that it compares with and each pattern inside it.
    pub(super) fn pattern(&mut self, pattern: &'a Pattern, scope: usize) {
        let mut captures = None;
        match pattern {
            Pattern::MatchValue(value) => self.push([&*value.value], scope, FREE),
            Pattern::MatchSingleton(_) => {}
            Pattern::MatchSequence(sequence) => {
                self.steps.extend(
                    sequence
                        .patterns
                        .iter()
                        .map(|inner| Step::Pattern(inner, scope)),
                );
            }
            Pattern::MatchMapping(mapping) => {
                self.push(&mapping.keys, scope, FREE);
                self.steps.extend(
                    mapping
                        .patterns
                        .iter()
                        .map(|inner| Step::Pattern(inner, scope)),
                );
                captures = mapping.rest.as_ref();
            }
            Pattern::MatchClass(class) => {
                self.push([&*class.cls], scope, FREE);
                let arguments = &class.arguments;
                self.steps.extend(
                    arguments
                        .patterns
                        .iter()
                        .map(|inner| Step::Pattern(inner, scope)),
                );
                self.steps.extend(
                    arguments
                        .keywords
                        .iter()
                        .map(|keyword| Step::Pattern(&keyword.pattern, scope)),
                );
            }
            Pattern::MatchStar(star) => captures = star.name.as_ref(),
            Pattern::MatchAs(named) => {
                if let Some(inner) = &named.pattern {
                    self.steps.push(Step::Pattern(inner, scope));
                }
                captures = named.name.as_ref();
            }
            Pattern::MatchOr(either) => {
                self.steps.extend(
                    either
                        .patterns
                        .iter()
                        .map(|inner| Step::Pattern(inner, scope)),
                );
            }
        }
        if let Some(name) = captures {
            self.bind(scope, name.id.as_str(), How::Other);
        }
    }

    /// Goes through the defaults of `parameters`, in the scope at `scope`,
    /// and their annotations, in the scope at `annotated`.
    pub(super) fn signature(&mut self, parameters: &'a Parameters, scope: usize, annotated: usize) {
        for parameter in parameters {
            self.maybe(parameter.default(), scope);
            self.maybe(parameter.annotation(), annotated);
        }
    }

    /// Binds each parameter of `parameters` in the scope at `scope`.
    pub(super) fn parameters(&mut self, parameters: &'a Parameters, scope: usize) {
        for parameter in parameters {
            self.bind(scope, parameter.name().id.as_str(), How::Other);
        }
    }

    /// Returns the scope of a definition's type parameters, opened inside
    /// the scope at `scope` where it has some, each bound there with its
    /// bound and its default gone through; and `scope` where it has none.
    /// A class's, `class_private` being how its body renames a private
    /// name, renames its type parameters alone so, and follows no other
    /// private name read there.
    pub(super) fn parameters_of(
        &mut self,
        parameters: Option<&'a TypeParams>,
        scope: usize,
        class_private: Option<Private<'a>>,
    ) -> usize {
        let Some(parameters) = parameters else {
            return scope;
        };
        let inner = self.open(Kind::Annotation, scope);
        if let (Some(_), Some(here)) = (class_private, self.scopes.get_mut(inner)) {
            here.private = Private::Unsure;
        }
        for parameter in &parameters.type_params {
            let (name, bound, default) = match parameter {
                TypeParam::TypeVar(variable) => (
                    &variable.name,
                    variable.bound.as_deref(),
                    variable.default.as_deref(),
                ),
                TypeParam::TypeVarTuple(variables) => {
                    (&variables.name, None, variables.default.as_deref())
                }
                TypeParam::ParamSpec(specification) => {
                    (&specification.name, None, specification.default.as_deref())
                }
            };
            let name = name.id.as_str();
            let named = match class_private {
                Some(private) => private.rename(name).unwrap_or(Cow::Borrowed(name)),
                None => self.named(inner, name),
            };
            self.bind_named(inner, named, How::Other);
            self.maybe(bound, inner);
            self.maybe(default, inner);
        }
        inner
    }

    /// Goes through `expression`, if there is one.
    pub(super) fn maybe(&mut self, expression: Option<&'a Expr>, scope: usize) {
        if let Some(expression) = expression {
            self.expression(expression, scope);
        }
    }

    /// Goes through each of `expressions`.
    pub(super) fn each(&mut self, expressions: impl Iterator<Item = &'a Expr>, scope: usize) {
        for expression in expressions {
            self.expression(expression, scope);
        }
    }

    /// Binds each name that `target`, a target of an assignment other than
    /// a plain one, binds, and goes through what it reads.
    pub(super) fn target(&mut self, target: &'a Expr, scope: usize) {
        self.steps.push(Step::Target(target, scope));
        self.run();
    }
}
