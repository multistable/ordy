// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a spelling of `TYPE_CHECKING` holds, scope by scope, as Python
//! binds and looks up a name, and whether the module's scope still holds
//! the name that Python gives the module, `__name__`.
//!
//! The two spellings are the name `TYPE_CHECKING`, which
//! `from typing import TYPE_CHECKING` or the same from `typing_extensions`
//! gives where it is written with no `as` or with `as TYPE_CHECKING`, and an
//! assignment of the literal `False` to the name itself, annotated or not,
//! too, under which the branch never runs; and the attribute
//! `TYPE_CHECKING` of a name that an import binds to `typing` or
//! `typing_extensions`, the module's own: `import typing`, and
//! `import typing.re` too, binds `typing`, and `import typing as t` binds
//! `t`. A name `TYPE_CHECKING` that the file takes from elsewhere, and the
//! attribute of a name bound to another module, may be true while the
//! module loads, and are no spelling.
//!
//! A statement binds a name in the scope that it stands in, the module, a
//! function's body or a class's body, save where that scope declares the
//! name `global`, which binds it in the module's. A parameter of a `def`
//! binds its name in the function's body. The import that gives a spelling
//! gives it there, and any other binding ends it there for the rest of that
//! scope, whatever binding follows, since a run may take either of two
//! bindings and the walk does not follow which: an assignment, save one
//! that gives the name `TYPE_CHECKING` the literal `False`, which gives it;
//! `del`; another import; a `def` or a `class`; the target of a `for` or of
//! a `with`; `:=`; an `except`, a `case` or a `type` statement.
//!
//! A test reads a name where Python looks it up from where the test
//! stands: in its own scope, then in each function's body around it, from
//! the inside out, then in the module's, a scope that declares the name
//! `global` sending the lookup to the module's at once; a class's body is
//! read only by a test that stands directly in it. So a binding in a
//! function's or a class's own scope leaves the module's spelling as it
//! was, and holds from where it is written in that function, or in that
//! class's own body.
//!
//! A statement at the top that is not read, past the bound on
//! nesting, may bind any name: every spelling ends there, for the rest of
//! the module's scope.
//!
//! `__name__` is kept as the others are and is never a spelling: any
//! statement that binds it, as any above binds a name, binds it in the
//! scope where it stands, the module's where that scope declares it
//! `global`; and an assignment to, or `del` of, an item of `globals()` keyed
//! by the text `"__name__"`, or a method called on `globals()`, such as
//! `update`, binds it in the module's scope wherever it stands; so does a
//! `:=` or a `case` capture of it in a function that declares it `global`.
//! A main guard is read only where the module's scope has bound it nowhere
//! before the guard's `if` (`within.rs`).
//!
//! Each scope is read in the order written, as one pass of the file. What
//! is not seen: a star import that brings the name; `:=` and a `case` of
//! another name in code that does not run while the module loads; a
//! binding in a function written after the test, which Python makes the
//! function's for the whole body, so that the test raises before its
//! branch runs; and the module's namespace reached otherwise than by
//! `globals()`.

use std::collections::{BTreeMap, BTreeSet};

use facts::{ImportText, Imported, Origin};
use ruff_python_ast::Expr;

/// The name whose `if` guards what is read for types only.
pub(super) const TYPE_CHECKING: &str = "TYPE_CHECKING";

/// The name that a main guard tests, which Python binds to the module's own
/// name, or to `"__main__"` in the file that runs as the program.
pub(super) const NAME: &str = "__name__";

/// The two modules that give the name `TYPE_CHECKING`.
const MODULES: [&str; 2] = ["typing", "typing_extensions"];

/// What a name is bound to in one scope.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Bound {
    /// `TYPE_CHECKING` as one of the two modules gives it, or the literal
    /// `False`: false while the module loads.
    Checking,
    /// One of the two modules.
    Module,
    /// Anything else.
    Other,
}

/// A kind of scope.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Scope {
    /// The module's own.
    Module,
    /// A function's body, a `lambda`'s among them.
    Function,
    /// A class's body.
    Class,
}

/// What one scope binds the kept names to, so far as read, and which of
/// them it declares `global`, each name by its place among them.
struct Bindings {
    /// The kind of scope.
    scope: Scope,
    /// What each kept name is bound to, where a statement read so far binds
    /// it here.
    bound: BTreeMap<usize, Bound>,
    /// The kept names that the scope declares `global`.
    global: BTreeSet<usize>,
}

impl Bindings {
    /// Returns a scope of `scope` that binds nothing yet.
    const fn of(scope: Scope) -> Self {
        Self {
            scope,
            bound: BTreeMap::new(),
            global: BTreeSet::new(),
        }
    }
}

/// The scopes around the statement being read, the module's first, with
/// what each binds the kept names to: `TYPE_CHECKING`, [`NAME`], then each
/// name that an import of the file binds to one of the two modules, found
/// before the file is read, so that every binding of each is seen.
pub(super) struct Spelled<'a> {
    /// The scopes, from the outside in: the module's, and each body
    /// entered and not yet left.
    scopes: Vec<Bindings>,
    /// The names that an import binds to one of the two modules, sorted,
    /// each once, but the first two kept names: kept after them.
    modules: Vec<&'a str>,
    /// Whether a statement at the top that is not read stands before the
    /// statement being read: it may bind any name, so that the module's
    /// scope binds each kept name to anything else from there on.
    left: bool,
}

impl<'a> Spelled<'a> {
    /// Returns the module's scope, binding nothing yet, of a file whose
    /// imports bind `modules` to one of the two modules, sorted, each once.
    pub(super) fn new(mut modules: Vec<&'a str>) -> Self {
        modules.retain(|name| *name != TYPE_CHECKING && *name != NAME);
        Self {
            scopes: vec![Bindings::of(Scope::Module)],
            modules,
            left: false,
        }
    }

    /// Returns whether an import that writes `text` binds its name to one
    /// of the two modules: `import module as name`, where `module` is one
    /// of them, and `import module`, where its first part is.
    pub(super) fn binds_module(text: ImportText<'_>) -> bool {
        let named = match text {
            ImportText::Module {
                module,
                alias: Some(_),
            } => Some(module),
            ImportText::Module {
                module,
                alias: None,
            } => module.split('.').next(),
            ImportText::Name { .. } | ImportText::Star => None,
        };
        named.is_some_and(|named| MODULES.contains(&named))
    }

    /// Returns whether a `from` statement that names `module` from the top
    /// and writes `text` gives the name `TYPE_CHECKING` as one of the two
    /// modules gives it: with no `as`, or with `as TYPE_CHECKING`.
    fn gives(module: &str, text: ImportText<'_>) -> bool {
        matches!(
            text,
            ImportText::Name {
                name: TYPE_CHECKING,
                alias: None | Some(TYPE_CHECKING),
            }
        ) && MODULES.contains(&module)
    }

    /// Returns the place of `name` among the kept names, if it is one.
    fn index(&self, name: &str) -> Option<usize> {
        match name {
            TYPE_CHECKING => Some(0),
            NAME => Some(1),
            _ => self.modules.binary_search(&name).ok().map(|at| at + 2),
        }
    }

    /// Enters the body of a function, a `lambda`'s among them, or of a
    /// class.
    pub(super) fn enter(&mut self, scope: Scope) {
        self.scopes.push(Bindings::of(scope));
    }

    /// Leaves the body that was entered last.
    pub(super) fn leave(&mut self) {
        self.scopes.pop();
    }

    /// Binds `name`, where it is kept, to `bound`, in the scope that the
    /// statement being read stands in, or in the module's where that scope
    /// declares the name `global`. A name that the scope has bound to
    /// another is bound to anything else, for the rest of the scope.
    fn bind(&mut self, name: &str, bound: Bound) {
        let Some(at) = self.index(name) else {
            return;
        };
        let global = self
            .scopes
            .last()
            .is_some_and(|scope| scope.global.contains(&at));
        let scope = if global {
            self.scopes.first_mut()
        } else {
            self.scopes.last_mut()
        };
        if let Some(scope) = scope {
            let held = scope.bound.entry(at).or_insert(bound);
            if *held != bound {
                *held = Bound::Other;
            }
        }
    }

    /// Takes `imported`, an import that binds `name`: to one of the two
    /// modules, as [`Spelled::binds_module`] says; to the name
    /// `TYPE_CHECKING` as they give it, as [`Spelled::gives`] says; or to
    /// anything else.
    pub(super) fn imports(&mut self, name: &str, imported: &Imported) {
        let text = imported.text();
        let gives = match imported {
            Imported::Name {
                origin: Origin::Absolute { module },
                ..
            } => Self::gives(module, text),
            Imported::Module { .. } | Imported::Name { .. } | Imported::Star { .. } => false,
        };
        let bound = if Self::binds_module(text) {
            Bound::Module
        } else if gives {
            Bound::Checking
        } else {
            Bound::Other
        };
        self.bind(name, bound);
    }

    /// Takes a statement that binds `name` otherwise than by an import or
    /// an assignment: the spelling that the name is ends where the
    /// statement binds it.
    pub(super) fn ends(&mut self, name: &str) {
        self.bind(name, Bound::Other);
    }

    /// Takes a statement at the top that is not read, which may bind any
    /// name: the module's scope binds each kept name to anything else, for
    /// the rest of it, the module's `__name__` among them.
    pub(super) fn left_out(&mut self) {
        self.left = true;
        self.rebinds_module_name();
    }

    /// Takes an assignment of `value` to `name`. The spelling that the name
    /// is ends, save where the name is `TYPE_CHECKING` and the value the
    /// literal `False`, under which the branch never runs: that gives it.
    pub(super) fn assigned(&mut self, name: &str, value: &Expr) {
        let checking = name == TYPE_CHECKING
            && matches!(value, Expr::BooleanLiteral(literal) if !literal.value);
        let bound = if checking {
            Bound::Checking
        } else {
            Bound::Other
        };
        self.bind(name, bound);
    }

    /// Takes `global name`, in the scope that the statement stands in; at
    /// the module's own, a binding goes where it went before.
    pub(super) fn global(&mut self, name: &str) {
        if let (Some(at), Some(scope)) = (self.index(name), self.scopes.last_mut()) {
            scope.global.insert(at);
        }
    }

    /// Returns what `name`, read where the statement being read stands, is
    /// bound to, where Python looks it up, as this file's first lines say:
    /// nothing where no statement read so far binds it there, or it is not
    /// kept.
    fn holds(&self, name: &str) -> Option<Bound> {
        let at = self.index(name)?;
        let innermost = self.scopes.len().saturating_sub(1);
        // Each body around the statement, from the inside out, and then the
        // module's scope.
        for (depth, scope) in self.scopes.iter().enumerate().skip(1).rev() {
            // A class's body is read only by a test that stands in it.
            if scope.scope == Scope::Class && depth != innermost {
                continue;
            }
            if scope.global.contains(&at) {
                break;
            }
            if let Some(bound) = scope.bound.get(&at) {
                return Some(*bound);
            }
        }
        if self.left {
            return Some(Bound::Other);
        }
        self.scopes
            .first()
            .and_then(|module| module.bound.get(&at).copied())
    }

    /// Takes a `:=` or a `case` capture of `name` in code that the walk may
    /// read as running nowhere while the module loads, a function's body
    /// among it: where the scope that it stands in declares the name
    /// `global`, it binds the name in the module's scope, as a plain
    /// assignment there does; elsewhere what reads it while the module
    /// loads binds it.
    pub(super) fn binds_global(&mut self, name: &str) {
        let global = self
            .index(name)
            .zip(self.scopes.last())
            .is_some_and(|(at, scope)| scope.global.contains(&at));
        if global {
            self.bind(name, Bound::Other);
        }
    }

    /// Takes a statement that binds [`NAME`] in the module's scope wherever
    /// it stands: an assignment to, or `del` of, an item of `globals()`
    /// keyed by the text, and a method called on `globals()`.
    pub(super) fn rebinds_module_name(&mut self) {
        if let (Some(at), Some(module)) = (self.index(NAME), self.scopes.first_mut()) {
            module.bound.insert(at, Bound::Other);
        }
    }

    /// Returns whether the module's scope still holds the name that Python
    /// gives the module: no statement read so far binds [`NAME`] there.
    pub(super) fn names_the_module(&self) -> bool {
        self.index(NAME)
            .zip(self.scopes.first())
            .is_some_and(|(at, module)| !module.bound.contains_key(&at))
    }

    /// Returns whether the name `TYPE_CHECKING`, read here, is the spelling.
    pub(super) fn spells_name(&self) -> bool {
        self.holds(TYPE_CHECKING) == Some(Bound::Checking)
    }

    /// Returns whether `name`, read here, is bound to one of the two
    /// modules, so that its attribute is the spelling.
    pub(super) fn spells_module(&self, name: &str) -> bool {
        self.holds(name) == Some(Bound::Module)
    }
}
