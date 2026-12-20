// SPDX-License-Identifier: MIT OR Apache-2.0
//! Goes through a module's statements, at any depth, in the order written,
//! with the bodies and the guards that each stands in; and through every
//! expression of each where it is written (`every.rs`).

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use facts::{
    Body, Chain, Clause, Defined, Definition, Enclosure, Fixture, Folded, Guard, Import, Literal,
    Names, Place, Pragma, Request, Within,
};
use ruff_python_ast::{
    ExceptHandler, Expr, Stmt, StmtAugAssign, StmtClassDef, StmtFor, StmtFunctionDef, StmtIf,
    StmtMatch, StmtTry, StmtWhile, StmtWith,
};

use super::caught::{Handler, handlers};
use super::every::Look;
use super::imports::bound;
use super::own::Own;
use super::shape::{Shape, shape, start};
use super::spelled::{Scope, Spelled};
use super::strings::Once;
use super::uses::Step;
use super::within::main_test;
use crate::folded::Folds;
use crate::text::Lines;

/// Holds what a module's statements say: what `facts::Facts` holds after
/// its header.
#[derive(Default)]
pub(crate) struct Read {
    /// Each body and guard that something of the facts stands in, once.
    pub(crate) enclosures: Vec<Enclosure>,
    /// Each definition, in the order written.
    pub(crate) definitions: Vec<Definition>,
    /// Each import, in the order written.
    pub(crate) imports: Vec<Import>,
    /// Each statement that changes `__lazy_modules__`, in the order written.
    pub(crate) lazy_modules: Vec<Names>,
    /// Each statement that changes `__all__`, in the order written.
    pub(crate) all: Vec<Names>,
    /// Each string literal that reads as a dotted name, once in each
    /// innermost enclosure.
    pub(crate) strings: Vec<Literal>,
    /// Each chain on a name that an import binds, once in each innermost
    /// enclosure.
    pub(crate) chains: Vec<Chain>,
    /// Each fixture, in the order written.
    pub(crate) fixtures: Vec<Fixture>,
    /// Each request of a fixture, in the order written.
    pub(crate) requests: Vec<Request>,
    /// Each statement that changes `pytest_plugins`, in the order written.
    pub(crate) pytest_plugins: Vec<Names>,
    /// Each directive in a comment, in the order written: read from the
    /// comments, and not from the statements (`syntax/pragmas.rs`).
    pub(crate) pragmas: Vec<Pragma>,
    /// Where each of `pragmas` stands, in their order: the innermost body
    /// or guard around the innermost statement whose lines hold its line,
    /// and none at the top level (`within.rs`).
    pub(crate) pragmas_within: Vec<Option<u32>>,
    /// Each computed string's kept value, once for each anchor and value
    /// in each innermost enclosure: folded before the walk (`folded/`).
    pub(crate) folded: Vec<Folded>,
    /// Each `try` clause kept as an enclosure that catches an import's
    /// failure, in the order of their indices, with which failures it
    /// catches (`caught.rs`).
    pub(crate) catching: Vec<facts::Catching>,
    /// Whether the module installs names at load (`installs.rs`).
    pub(crate) installs: bool,
    /// Each main guard kept as an enclosure, in the order of their indices
    /// (`within.rs`).
    pub(crate) main_guards: Vec<u32>,
    /// Each call that imports, lists or runs modules by their names, at
    /// each place, in the order of where they start (`strings.rs`).
    pub(crate) calls: Vec<facts::Call>,
}

/// The reading of one module: where it stands, and what it has found.
pub(super) struct Walk<'a> {
    /// The lines of the module's text.
    pub(super) lines: &'a Lines<'a>,
    /// The bodies and the guards around the statement being read, from the
    /// outside in, each with its index among the enclosures once something
    /// stood in it.
    pub(super) within: Vec<(Within, Option<u32>)>,
    /// How many of them are bodies.
    pub(super) bodies: usize,
    /// How many of them are bodies of functions or methods.
    pub(super) functions: usize,
    /// How many of them do not run while the module loads, as the text
    /// reads: the bodies of functions and methods, and the body of an `if`
    /// on `TYPE_CHECKING`.
    pub(super) idle: usize,
    /// How many `for` and `while` loops that run while the module loads
    /// stand around the statement being read.
    pub(super) loops: usize,
    /// Where the statement being read starts.
    pub(super) statement: usize,
    /// The line of each pragma of the module, in their order, which is the
    /// order of the text.
    pub(super) pragma_lines: Vec<NonZeroU32>,
    /// The imports that wait for the first use of the name that they bind,
    /// by that name: their places in the list of imports.
    pub(super) waiting: BTreeMap<&'a str, Vec<usize>>,
    /// The first use of each name in the outermost loop being read: a loop
    /// runs its body again, so a use there counts for an import that the
    /// body writes after it.
    pub(super) early: BTreeMap<&'a str, Place>,
    /// The names that the comprehensions being read bind for themselves.
    pub(super) own: Own<'a>,
    /// The spellings of `TYPE_CHECKING` that the imports read so far give,
    /// scope by scope.
    pub(super) spelled: Spelled,
    /// The steps that wait, of the expression being read.
    pub(super) steps: Vec<Step<'a>>,
    /// The names that the imports of the module bind, at any depth, sorted.
    pub(super) imported: Vec<&'a str>,
    /// Those of them that bind pytest's `fixture`, sorted.
    pub(super) fixtures: Vec<&'a str>,
    /// A list that the expressions being looked at are gathered in, in
    /// the order written, before their steps are added in the other order:
    /// kept from one use to the next, so that gathering allocates nothing.
    pub(super) gathered: Vec<&'a Expr>,
    /// The names of a chain's attributes, from the outermost in, and its
    /// text: kept from one chain to the next, so that reading a chain
    /// allocates nothing but the text that is kept.
    pub(super) parts: Vec<&'a str>,
    /// See `parts`.
    pub(super) spelling: String,
    /// The steps that wait, of the expressions being looked at.
    pub(super) looks: Vec<Look<'a>>,
    /// The strings kept so far, each in the enclosures that it is kept in.
    pub(super) kept_strings: Once,
    /// The chains kept so far, each in the enclosures that it is kept in.
    pub(super) kept_chains: Once,
    /// The kept values of the module's computed strings, folded before.
    pub(super) folds: Folds,
    /// The folded strings kept so far, each in the enclosures that it is
    /// kept in.
    pub(super) kept_folded: Once,
    /// Where the name of each import kept so far starts, in the order of
    /// the imports: an anchor of an import is found by it.
    pub(super) aliases: Vec<u32>,
    /// Each `try` clause kept as an enclosure whose statement has a handler
    /// that may catch an import's failure, by its index, with its
    /// statement's handlers and the byte at which the statement starts, in
    /// the order that the clauses are left.
    pub(super) attempts: Vec<(u32, Vec<Handler>, usize)>,
    /// What the statements read so far say.
    pub(super) found: Read,
}

/// Returns what `statements`, a module's, say, with each place read from
/// `lines`, and with `folds`, the kept values of its computed strings, and
/// `pragmas`, the directives of its comments, each where it stands. A
/// statement at the top that is not read stood at each of `left_out`, in
/// the order of the text: what follows it is read as after a statement that
/// may bind any name.
pub(crate) fn read<'a>(
    statements: &'a [Stmt],
    lines: &'a Lines<'a>,
    left_out: &[usize],
    folds: Folds,
    pragmas: Vec<Pragma>,
) -> Read {
    let bound = bound(statements);
    let mut walk = Walk {
        lines,
        within: Vec::new(),
        bodies: 0,
        functions: 0,
        idle: 0,
        loops: 0,
        statement: 0,
        pragma_lines: pragmas.iter().map(|pragma| pragma.place.line).collect(),
        waiting: BTreeMap::new(),
        early: BTreeMap::new(),
        own: Own::default(),
        spelled: Spelled::default(),
        steps: Vec::new(),
        imported: bound.names,
        fixtures: bound.fixtures,
        looks: Vec::new(),
        gathered: Vec::new(),
        parts: Vec::new(),
        spelling: String::new(),
        kept_strings: Once::default(),
        kept_chains: Once::default(),
        folds,
        kept_folded: Once::default(),
        aliases: Vec::new(),
        attempts: Vec::new(),
        found: Read {
            pragmas_within: vec![None; pragmas.len()],
            pragmas,
            ..Read::default()
        },
    };
    let mut pending = left_out.iter().copied().peekable();
    for statement in statements {
        let begins = start(statement);
        while let Some(offset) = pending.next_if(|offset| *offset < begins) {
            walk.left_out(offset);
        }
        walk.statement(statement);
    }
    for offset in pending {
        walk.left_out(offset);
    }
    walk.anchor_imports();
    walk.anchor_calls();
    walk.found.catching = walk.catching(statements);
    walk.found
}

impl<'a> Walk<'a> {
    /// Reads each of `statements`, in the order written.
    fn body(&mut self, statements: &'a [Stmt]) {
        for statement in statements {
            self.statement(statement);
        }
    }

    /// Reads `statements` as standing in `guard`. The body of an `if` on
    /// `TYPE_CHECKING` does not run while the module loads.
    fn guarded(&mut self, guard: Guard, statements: &'a [Stmt]) -> Option<u32> {
        let idle = usize::from(guard == Guard::TypeChecking);
        self.within.push((Within::Guard(guard), None));
        self.idle += idle;
        self.body(statements);
        self.idle -= idle;
        self.within.pop().and_then(|(_, kept)| kept)
    }

    /// Reads one statement, and those that it holds.
    fn statement(&mut self, statement: &'a Stmt) {
        self.statement = start(statement);
        self.places(statement);
        match statement {
            Stmt::FunctionDef(function) => self.function(function),
            Stmt::ClassDef(class) => self.class(class),
            Stmt::If(branches) => self.branches(branches),
            Stmt::Try(attempt) => self.attempt(attempt),
            Stmt::With(with) => self.with(with),
            Stmt::For(each) => self.each_of(each),
            Stmt::While(during) => self.during(during),
            Stmt::Match(matched) => self.cases(matched),
            Stmt::Import(import) => self.import(import),
            Stmt::ImportFrom(import) => self.import_from(import),
            Stmt::Assign(assign) => {
                for target in &assign.targets {
                    self.binds(target);
                    self.loaded(target);
                }
                self.loaded(&assign.value);
                self.assigned(assign);
                self.every_of(assign.targets.iter().chain([&*assign.value]));
            }
            Stmt::AugAssign(assign) => {
                self.augmented(assign);
                self.every_of([&*assign.target, &*assign.value].into_iter());
            }
            Stmt::AnnAssign(assign) => {
                if assign.value.is_some() {
                    self.binds(&assign.target);
                }
                self.loaded(&assign.target);
                self.loaded_if(assign.value.as_deref());
                self.annotated(assign);
                self.every_of([&*assign.target, &*assign.annotation].into_iter());
                self.every_if(assign.value.as_deref());
            }
            Stmt::Delete(delete) => {
                for target in &delete.targets {
                    self.loaded(target);
                }
                self.deleted(delete);
                self.every_of(delete.targets.iter());
            }
            Stmt::Expr(expression) => {
                self.loaded(&expression.value);
                self.called(expression);
                self.every(&expression.value);
            }
            Stmt::Return(returned) => {
                self.loaded_if(returned.value.as_deref());
                self.every_if(returned.value.as_deref());
            }
            Stmt::Raise(raised) => {
                self.loaded_if(raised.exc.as_deref());
                self.loaded_if(raised.cause.as_deref());
                self.every_if(raised.exc.as_deref());
                self.every_if(raised.cause.as_deref());
            }
            Stmt::Assert(asserted) => {
                self.loaded(&asserted.test);
                self.loaded_if(asserted.msg.as_deref());
                self.every(&asserted.test);
                self.every_if(asserted.msg.as_deref());
            }
            // The value of a `type` alias is read when it is asked for, and
            // not while the module loads; its name is bound where it stands.
            Stmt::TypeAlias(alias) => {
                self.rebound(&alias.name);
                self.every(&alias.name);
                self.every_type_parameter(alias.type_params.as_deref());
                self.every(&alias.value);
            }
            Stmt::Global(global) => {
                for name in &global.names {
                    self.spelled.global(name.id.as_str());
                }
            }
            // A name declared `nonlocal` is bound in an enclosing function,
            // which a lookup reaches from here as it is.
            Stmt::Nonlocal(_)
            | Stmt::Pass(_)
            | Stmt::Break(_)
            | Stmt::Continue(_)
            | Stmt::IpyEscapeCommand(_) => {}
        }
    }

    /// Reads a `def`: its name, what runs where it stands (its decorators
    /// and its defaults, and neither its annotations nor its type
    /// parameters), then its body, which runs when it is called.
    fn function(&mut self, function: &'a StmtFunctionDef) {
        self.rebinds(function.name.id.as_str());
        self.defines(Defined::Function, &function.name);
        for decorator in &function.decorator_list {
            self.loaded(&decorator.expression);
        }
        self.defaults(&function.parameters);
        let body = Within::Body(self.body_of(&function.name));
        let kept = self.signature(function, &body);
        self.within.push((body, kept));
        self.spelled.enter(Scope::Function);
        // A parameter binds its name in the function's own scope.
        for parameter in &function.parameters {
            self.spelled.ends(parameter.name().as_str());
        }
        self.bodies += 1;
        self.functions += 1;
        self.idle += 1;
        self.body(&function.body);
        self.idle -= 1;
        self.functions -= 1;
        self.bodies -= 1;
        self.spelled.leave();
        self.within.pop();
    }

    /// Reads a `class`: its name, its decorators and its bases, and then
    /// its body, which runs where the statement stands.
    fn class(&mut self, class: &'a StmtClassDef) {
        self.rebinds(class.name.id.as_str());
        self.defines(Defined::Class, &class.name);
        for decorator in &class.decorator_list {
            self.loaded(&decorator.expression);
        }
        if let Some(arguments) = &class.arguments {
            self.arguments(arguments);
        }
        for decorator in &class.decorator_list {
            self.every(&decorator.expression);
        }
        self.every_type_parameter(class.type_params.as_deref());
        if let Some(arguments) = &class.arguments {
            self.every_argument(arguments);
        }
        let name = class.name.id.to_string();
        self.within.push((Within::Body(Body::Class { name }), None));
        self.spelled.enter(Scope::Class);
        self.bodies += 1;
        self.body(&class.body);
        self.bodies -= 1;
        self.spelled.leave();
        self.within.pop();
    }

    /// Reads an `if` statement: each branch in its own guard, and each
    /// `elif` from its own start, which is the place of what its test binds.
    /// The first branch is kept as a main guard where `within.rs` says.
    fn branches(&mut self, branches: &'a StmtIf) {
        self.loaded(&branches.test);
        self.every(&branches.test);
        // Whether the module's scope still holds its own `__name__` is read
        // before the body, which may bind it.
        let main =
            self.within.is_empty() && self.spelled.names_the_module() && main_test(&branches.test);
        let guard = self.tested(&branches.test);
        let kept = self.guarded(guard, &branches.body);
        if let Some(index) = kept.filter(|_| main) {
            self.found.main_guards.push(index);
        }
        for clause in &branches.elif_else_clauses {
            self.statement = clause.range.start().to_usize();
            let guard = match &clause.test {
                Some(test) => {
                    self.loaded(test);
                    self.every(test);
                    self.tested(test)
                }
                None => Guard::If,
            };
            self.guarded(guard, &clause.body);
        }
    }

    /// Reads a `try` statement: each clause in its own guard, with whether
    /// the statement has a `finally`, and its `try` clause, where something
    /// stands in it, with what makes it catch an import's failure.
    fn attempt(&mut self, attempt: &'a StmtTry) {
        let finally = !attempt.finalbody.is_empty();
        let kept = self.guarded(Guard::Try(Clause::Try { finally }), &attempt.body);
        if let (Some(index), Some(handlers)) = (kept, handlers(&attempt.handlers)) {
            let start = attempt.range.start().to_usize();
            self.attempts.push((index, handlers, start));
        }
        for handler in &attempt.handlers {
            let ExceptHandler::ExceptHandler(handler) = handler;
            self.statement = handler.range.start().to_usize();
            self.loaded_if(handler.type_.as_deref());
            self.every_if(handler.type_.as_deref());
            if let Some(name) = &handler.name {
                self.rebinds(name.id.as_str());
            }
            self.guarded(Guard::Try(Clause::Except { finally }), &handler.body);
        }
        self.guarded(Guard::Try(Clause::Else { finally }), &attempt.orelse);
        self.guarded(Guard::Try(Clause::Finally), &attempt.finalbody);
    }

    /// Reads a `with` statement.
    fn with(&mut self, with: &'a StmtWith) {
        for item in &with.items {
            self.loaded(&item.context_expr);
            self.every(&item.context_expr);
            if let Some(target) = &item.optional_vars {
                self.rebound(target);
                self.loaded(target);
                self.every(target);
            }
        }
        self.guarded(Guard::With, &with.body);
    }

    /// Opens a loop that runs while the module loads: a use in it counts
    /// for an import that its body writes later.
    fn open_loop(&mut self) -> bool {
        let runs = self.idle == 0;
        if runs {
            if self.loops == 0 {
                self.early.clear();
            }
            self.loops += 1;
        }
        runs
    }

    /// Reads a `for` statement: its body and its `else` in one guard. Its
    /// iterable runs once, before the loop; its body runs again.
    fn each_of(&mut self, each: &'a StmtFor) {
        self.rebound(&each.target);
        self.loaded(&each.target);
        self.loaded(&each.iter);
        self.every_of([&*each.target, &*each.iter].into_iter());
        let runs = self.open_loop();
        self.guarded(Guard::For, &each.body);
        self.loops -= usize::from(runs);
        self.guarded(Guard::For, &each.orelse);
    }

    /// Reads a `while` statement: its body and its `else` in one guard. Its
    /// test runs again with its body.
    fn during(&mut self, during: &'a StmtWhile) {
        let runs = self.open_loop();
        self.loaded(&during.test);
        self.every(&during.test);
        self.guarded(Guard::While, &during.body);
        self.loops -= usize::from(runs);
        self.guarded(Guard::While, &during.orelse);
    }

    /// Reads a `match` statement: each `case` block in its own guard, and
    /// from its own start, which is the place of what its pattern binds.
    fn cases(&mut self, matched: &'a StmtMatch) {
        self.loaded(&matched.subject);
        self.every(&matched.subject);
        for case in &matched.cases {
            self.statement = case.range.start().to_usize();
            self.patterned(&case.pattern);
            self.loaded_if(case.guard.as_deref());
            self.every_pattern(&case.pattern);
            self.every_if(case.guard.as_deref());
            self.guarded(Guard::Match, &case.body);
        }
    }

    /// Reads an augmented assignment, which reads its target before it
    /// binds it: a name that it augments is used there.
    fn augmented(&mut self, assign: &'a StmtAugAssign) {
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
}
