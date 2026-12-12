// SPDX-License-Identifier: MIT OR Apache-2.0
//! Goes through a module's statements once, at any depth, for its scopes,
//! the way each binds each name, and the computed strings to fold, which
//! `gather/expressions.rs` finds in every expression, with the names that
//! `gather/binders.rs` binds.
//!
//! What a statement evaluates where it stands, its decorators, its
//! defaults, its annotations and a class's bases, is read in the scope
//! around it; its body in its own. A definition's type parameters have a
//! scope of their own around it.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use facts::ImportText;
use ruff_python_ast::{
    Alias, ExceptHandler, Expr, ExprCall, Identifier, MatchCase, Stmt, StmtAnnAssign, StmtAssign,
    StmtClassDef, StmtFunctionDef, StmtImportFrom, StmtTry, StmtWith,
};

use super::called::Called;
use super::scopes::{
    Declared, Each, Found, How, Imports, Kind, Name, Private, Scope, Scopes, Unseen,
};
use super::unseen::Writes;
use crate::walk::written_as;

mod binders;
mod expressions;
mod objects;

use expressions::Step;

/// A computed string to fold: where it starts, the expression, and the
/// scope that it is read in.
pub(super) type Candidate<'a> = (u32, &'a Expr, usize);

/// A call that names modules, to read: where it starts, the call, which
/// one it is, and the scope that it is read in.
pub(super) type Argument<'a> = (u32, &'a ExprCall, Called<'a>, usize);

/// What may be a program's arguments, to read: where it starts, the
/// expression, a list, a tuple, lists and tuples joined by `+` or a call
/// that runs a program, its items, none where they are not worked out, and
/// the scope that it is read in.
pub(super) type Argv<'a> = (u32, &'a Expr, Option<Vec<&'a Expr>>, usize);

/// How a scope declares a name that it does not bind itself.
#[derive(Clone, Copy)]
enum Declaration {
    /// `global`.
    Global,
    /// `nonlocal`.
    Nonlocal,
}

/// What going through a module's statements finds.
pub(super) struct Gather<'a> {
    /// The scopes so far, the module's first.
    pub(super) scopes: Vec<Scope<'a>>,
    /// Each binding so far: the scope, the name and how.
    pub(super) bindings: Vec<(usize, Name<'a>, How<'a>)>,
    /// Each binding of a name that its scope declares `nonlocal`: the
    /// scope, the name and how, bound where the name lands once every
    /// binding is known.
    nonlocal: Vec<(usize, Name<'a>, How<'a>)>,
    /// The computed strings to fold, in the order met.
    pub(super) candidates: Vec<Candidate<'a>>,
    /// The calls that name modules, in the order met.
    pub(super) arguments: Vec<Argument<'a>>,
    /// The lists and the tuples that may be a program's arguments, in the
    /// order met.
    pub(super) argvs: Vec<Argv<'a>>,
    /// How many times each name, as written in the scope at its index, is
    /// read, and how many of those reads go through what it holds, read an
    /// item of it or ask whether it holds one.
    pub(super) reads: HashMap<(usize, &'a str), (u32, u32)>,
    /// The names, as written in the scope at their index, whose items or
    /// attributes are set or deleted.
    pub(super) changed: HashSet<(usize, &'a str)>,
    /// What lets the file bind names where the text does not say.
    pub(super) writes: Writes<'a>,
    /// What each call of `vars` given one argument is given, with the scope
    /// that it is read in, read once the bindings are known
    /// (`gather/objects.rs`).
    objects: Vec<(&'a Expr, usize)>,
    /// Each name that a `class` statement binds, in the scope at its index.
    classes: Vec<(usize, &'a str)>,
    /// The steps that wait, of the expressions being gone through.
    steps: Vec<Step<'a>>,
}

impl<'a> Gather<'a> {
    /// Returns what `statements`, a module's, hold.
    pub(super) fn module(statements: &'a [Stmt]) -> Self {
        let mut gather = Self {
            scopes: vec![Scope::new(Kind::Module, None, Private::Kept)],
            bindings: Vec::new(),
            nonlocal: Vec::new(),
            candidates: Vec::new(),
            arguments: Vec::new(),
            argvs: Vec::new(),
            reads: HashMap::new(),
            changed: HashSet::new(),
            writes: Writes::default(),
            objects: Vec::new(),
            classes: Vec::new(),
            steps: Vec::new(),
        };
        gather.body(statements, 0);
        gather
    }

    /// Returns the scopes and the bindings, indexed.
    pub(super) fn scopes(self) -> Scopes<'a> {
        let unseen = self.writes.settled();
        let mut bindings: HashMap<(usize, Name<'a>), Vec<How<'a>>> = HashMap::new();
        for (scope, name, how) in self.bindings {
            bindings.entry((scope, name)).or_default().push(how);
        }
        let mut scopes = Scopes {
            each: self.scopes,
            bindings,
            unseen,
            touched: HashSet::new(),
            changed: HashSet::new(),
            classes: HashSet::new(),
        };
        // A name declared `nonlocal` lands in the nearest function around
        // that binds it itself, as Python finds it once every binding is
        // read, and is bound there alone.
        for (scope, name, how) in self.nonlocal {
            let around = scopes.each.get(scope).and_then(|here| here.parent);
            if let Found::In(landing) = scopes.enclosing(around, &name) {
                scopes
                    .bindings
                    .entry((landing, name))
                    .or_default()
                    .push(how);
            }
        }
        scopes.unseen = objects::with_objects(&scopes, &self.objects, scopes.unseen);
        let otherwise = self
            .reads
            .into_iter()
            .filter(|(_, (all, kept))| all > kept)
            .map(|(read, _)| read);
        let binders = |(scope, name): (usize, &'a str)| scopes.binders(scope, name);
        let changed: HashSet<_> = self.changed.into_iter().flat_map(binders).collect();
        let touched = changed
            .iter()
            .cloned()
            .chain(otherwise.flat_map(binders))
            .collect();
        let classes = self.classes.into_iter().flat_map(binders).collect();
        (scopes.touched, scopes.changed, scopes.classes) = (touched, changed, classes);
        scopes
    }

    /// Keeps that `expression`, where it is a name, read in the scope at
    /// `scope`, is read by going through what it holds, reading an item of
    /// it or asking whether it holds one, which leaves it as it is.
    pub(super) fn leaves(&mut self, expression: &'a Expr, scope: usize) {
        if let Expr::Name(name) = expression {
            self.reads.entry((scope, name.id.as_str())).or_default().1 += 1;
        }
    }

    /// Opens a scope of `kind` inside the scope at `parent`, which renames a
    /// private name as the scope around it does, and returns its index.
    pub(super) fn open(&mut self, kind: Kind, parent: usize) -> usize {
        let private = self
            .scopes
            .get(parent)
            .map_or(Private::Kept, |around| around.private);
        self.scopes.push(Scope::new(kind, Some(parent), private));
        self.scopes.len() - 1
    }

    /// Returns `name` as the scope at `scope` binds it: a private name
    /// renamed as the scope renames it, and kept as written where the
    /// scope does not follow it.
    pub(super) fn named(&self, scope: usize, name: &'a str) -> Name<'a> {
        self.scopes
            .get(scope)
            .and_then(|here| here.private.rename(name))
            .unwrap_or(Cow::Borrowed(name))
    }

    /// Keeps that the scope at `scope` binds `name` so, a private name
    /// renamed as the scope renames it.
    pub(super) fn bind(&mut self, scope: usize, name: &'a str, how: How<'a>) {
        let name = self.named(scope, name);
        self.bind_named(scope, name, how);
    }

    /// Keeps that the scope at `scope` binds `name`, as it reads it, so. A
    /// name that the scope declares `global` is bound in the module's, and
    /// one that it declares `nonlocal` in the function around where it
    /// lands, once every binding is known (`scopes`); there, neither is a
    /// plain assignment or a loop's, whose value is read in another scope,
    /// but an import stays one, so that a function that it binds is the
    /// library's (2.83).
    pub(super) fn bind_named(&mut self, scope: usize, name: Name<'a>, how: How<'a>) {
        let Some(here) = self.scopes.get(scope) else {
            return;
        };
        let declared = Declared(name.clone());
        let elsewhere = if matches!(how, How::Import(..)) {
            how
        } else {
            How::Other
        };
        if scope != 0 && here.globals.contains(&declared) {
            self.bindings.push((0, name, elsewhere));
        } else if here.nonlocals.contains(&declared) {
            self.nonlocal.push((scope, name, elsewhere));
        } else {
            self.bindings.push((scope, name, how));
        }
    }

    /// Goes through each of `statements`, in the scope at `scope`.
    fn body(&mut self, statements: &'a [Stmt], scope: usize) {
        for statement in statements {
            self.statement(statement, scope);
        }
    }

    /// Goes through one statement, in the scope at `scope`. Every kind of
    /// statement is named, so that a kind that another version of the
    /// parser adds stops the build here.
    fn statement(&mut self, statement: &'a Stmt, scope: usize) {
        match statement {
            Stmt::FunctionDef(function) => self.function(function, scope),
            Stmt::ClassDef(class) => self.class(class, scope),
            Stmt::Return(returned) => self.maybe(returned.value.as_deref(), scope),
            // `del` binds a name as Python's scopes count bindings: a name of
            // the module's that is deleted is then the builtin's, if any.
            Stmt::Delete(deleted) => {
                for target in &deleted.targets {
                    self.target(target, scope);
                }
            }
            Stmt::TypeAlias(alias) => {
                self.target(&alias.name, scope);
                let inner = self.parameters_of(alias.type_params.as_deref(), scope, None);
                self.expression(&alias.value, inner);
            }
            Stmt::Assign(assign) => self.assigned(assign, scope),
            Stmt::AugAssign(assign) => {
                self.target(&assign.target, scope);
                self.expression(&assign.value, scope);
            }
            Stmt::AnnAssign(assign) => self.annotated(assign, scope),
            Stmt::For(each) => {
                self.expression(&each.iter, scope);
                self.leaves(&each.iter, scope);
                let over = Each {
                    over: &each.iter,
                    scope,
                    at: None,
                };
                self.steps.push(Step::Each(&each.target, over, scope));
                self.run();
                self.body(&each.body, scope);
                self.body(&each.orelse, scope);
            }
            Stmt::While(during) => {
                self.expression(&during.test, scope);
                self.body(&during.body, scope);
                self.body(&during.orelse, scope);
            }
            Stmt::If(branches) => {
                self.expression(&branches.test, scope);
                self.body(&branches.body, scope);
                for clause in &branches.elif_else_clauses {
                    self.maybe(clause.test.as_ref(), scope);
                    self.body(&clause.body, scope);
                }
            }
            Stmt::With(with) => self.with(with, scope),
            Stmt::Match(matched) => {
                self.expression(&matched.subject, scope);
                for case in &matched.cases {
                    self.case(case, scope);
                }
            }
            Stmt::Raise(raised) => {
                self.each(
                    [&raised.exc, &raised.cause]
                        .into_iter()
                        .filter_map(|part| part.as_deref()),
                    scope,
                );
            }
            Stmt::Try(attempt) => self.attempt(attempt, scope),
            Stmt::Assert(asserted) => {
                self.expression(&asserted.test, scope);
                self.maybe(asserted.msg.as_deref(), scope);
            }
            Stmt::Import(import) => {
                for alias in &import.names {
                    self.import(alias, scope);
                }
            }
            Stmt::ImportFrom(import) => self.import_from(import, scope),
            Stmt::Global(global) => self.declare(scope, &global.names, Declaration::Global),
            Stmt::Nonlocal(nonlocal) => {
                self.declare(scope, &nonlocal.names, Declaration::Nonlocal);
            }
            Stmt::Expr(expression) => self.expression(&expression.value, scope),
            Stmt::Pass(_) | Stmt::Break(_) | Stmt::Continue(_) | Stmt::IpyEscapeCommand(_) => {}
        }
    }

    /// Keeps that the scope at `scope` declares each of `names` as `how`
    /// says, a private name renamed as the scope renames it.
    fn declare(&mut self, scope: usize, names: &'a [Identifier], how: Declaration) {
        let names: Vec<Declared<'a>> = names
            .iter()
            .map(|name| Declared(self.named(scope, name.id.as_str())))
            .collect();
        if let Some(here) = self.scopes.get_mut(scope) {
            match how {
                Declaration::Global => here.globals.extend(names),
                Declaration::Nonlocal => here.nonlocals.extend(names),
            }
        }
    }

    /// Goes through an assignment: each name that it assigns is a plain
    /// assignment of its value.
    fn assigned(&mut self, assign: &'a StmtAssign, scope: usize) {
        self.expression(&assign.value, scope);
        for target in &assign.targets {
            if let Expr::Name(name) = target {
                self.bind(scope, name.id.as_str(), How::Plain(&assign.value));
            } else {
                self.target(target, scope);
            }
        }
    }

    /// Goes through a `with` statement: each name after `as` binds.
    fn with(&mut self, with: &'a StmtWith, scope: usize) {
        for item in &with.items {
            self.expression(&item.context_expr, scope);
            if let Some(target) = &item.optional_vars {
                self.target(target, scope);
            }
        }
        self.body(&with.body, scope);
    }

    /// Goes through an annotated assignment: a name given a value is a plain
    /// assignment, and a name with none binds it in a function, where it
    /// is then the function's own, and nowhere else.
    fn annotated(&mut self, assign: &'a StmtAnnAssign, scope: usize) {
        self.expression(&assign.annotation, scope);
        self.maybe(assign.value.as_deref(), scope);
        let Expr::Name(name) = &*assign.target else {
            self.expression(&assign.target, scope);
            return;
        };
        if let Some(value) = assign.value.as_deref() {
            self.bind(scope, name.id.as_str(), How::Plain(value));
        } else if self
            .scopes
            .get(scope)
            .is_some_and(|here| matches!(here.kind, Kind::Function | Kind::Comprehension))
        {
            self.bind(scope, name.id.as_str(), How::Other);
        }
    }

    /// Goes through a `try` statement: each name of an `except` binds.
    fn attempt(&mut self, attempt: &'a StmtTry, scope: usize) {
        self.body(&attempt.body, scope);
        for handler in &attempt.handlers {
            let ExceptHandler::ExceptHandler(handler) = handler;
            self.maybe(handler.type_.as_deref(), scope);
            if let Some(name) = &handler.name {
                self.bind(scope, name.id.as_str(), How::Other);
            }
            self.body(&handler.body, scope);
        }
        self.body(&attempt.orelse, scope);
        self.body(&attempt.finalbody, scope);
    }

    /// Goes through one name of `import a.b as c, d`: the name that it binds
    /// is an import, as `walk/imports.rs` keeps one.
    fn import(&mut self, alias: &'a Alias, scope: usize) {
        let module = alias.name.id.as_str();
        let binds = ImportText::Module {
            module,
            alias: written_as(alias),
        };
        if let Some(name) = binds.binds().filter(|_| !module.is_empty()) {
            self.writes.import(module, name);
            let imports = match written_as(alias) {
                Some(_) => Imports::Other,
                None => Imports::Module(module),
            };
            let at = alias.range.start().to_u32();
            self.bind(scope, name, How::Import(at, imports));
        }
    }

    /// Goes through a `case` block: the names that its pattern captures
    /// bind.
    fn case(&mut self, case: &'a MatchCase, scope: usize) {
        self.steps.push(Step::Pattern(&case.pattern, scope));
        self.run();
        self.maybe(case.guard.as_deref(), scope);
        self.body(&case.body, scope);
    }

    /// Goes through `from a import b`: each name that it binds is an
    /// import, as `walk/imports.rs` keeps one; a star may bind any name of
    /// the module, and so may a writer of `unseen.rs`. A statement that
    /// writes no origin, which the grammar refuses, binds nothing.
    fn import_from(&mut self, import: &'a StmtImportFrom, scope: usize) {
        let module = import
            .module
            .as_ref()
            .map_or("", |module| module.id.as_str());
        if import.level == 0 && module.is_empty() {
            return;
        }
        for alias in &import.names {
            let name = alias.name.id.as_str();
            if name == "*" {
                self.writes.may(Unseen::Namespaces);
            } else if !name.is_empty() {
                let binds = ImportText::Name {
                    name,
                    alias: written_as(alias),
                }
                .binds();
                if let Some(bound) = binds {
                    let imports = if import.level == 0 {
                        self.writes.import_from(module, name, bound);
                        Imports::Name { module }
                    } else {
                        Imports::Other
                    };
                    let at = alias.range.start().to_u32();
                    self.bind(scope, bound, How::Import(at, imports));
                }
            }
        }
    }

    /// Goes through a `def`: what it evaluates where it stands, and then
    /// its body in a scope of its own, where each parameter is bound.
    fn function(&mut self, function: &'a StmtFunctionDef, scope: usize) {
        for decorator in &function.decorator_list {
            self.expression(&decorator.expression, scope);
        }
        let around = self.parameters_of(function.type_params.as_deref(), scope, None);
        self.signature(&function.parameters, scope, around);
        self.maybe(function.returns.as_deref(), around);
        self.bind(scope, function.name.id.as_str(), How::Other);
        let inner = self.open(Kind::Function, around);
        self.parameters(&function.parameters, inner);
        self.body(&function.body, inner);
    }

    /// Goes through a `class`: what it evaluates where it stands, and then
    /// its body in a scope of its own, which renames a private name for the
    /// class, as its type parameters are.
    fn class(&mut self, class: &'a StmtClassDef, scope: usize) {
        for decorator in &class.decorator_list {
            self.expression(&decorator.expression, scope);
        }
        let private = Private::of(class.name.id.as_str());
        let around = self.parameters_of(class.type_params.as_deref(), scope, Some(private));
        if let Some(arguments) = &class.arguments {
            self.each(arguments.args.iter(), around);
            self.each(
                arguments.keywords.iter().map(|keyword| &keyword.value),
                around,
            );
        }
        self.bind(scope, class.name.id.as_str(), How::Other);
        self.classes.push((scope, class.name.id.as_str()));
        let inner = self.open(Kind::Class, around);
        if let Some(body) = self.scopes.get_mut(inner) {
            body.private = private;
        }
        self.body(&class.body, inner);
    }
}
