// SPDX-License-Identifier: MIT OR Apache-2.0
//! Python's scopes, as the text sets them: where a name is looked up from
//! where it is read, and how each scope binds it.
//!
//! A name read in a function, a `lambda` or a comprehension is the one
//! that it binds, where it binds it, and else the nearest enclosing
//! function's that binds it, the bodies of classes passed over, and else
//! the module's. A name read in a class's body that the body binds is the
//! body's or, read before the body binds it, the module's. `global` and
//! `nonlocal` send a name on as Python sends it, and a binding through
//! either is no plain assignment where it lands (`gather.rs`).
//!
//! A private name, `__x` and no dunder, read or bound in a class's body or
//! a scope inside it, is the class's own, `_Class__x`, as Python renames
//! it, the class's name without its leading underscores; in the scope of a
//! class's type parameters, where Python renames only those parameters, a
//! private name read is any string.
//!
//! A file that may bind its module's names where the text does not say
//! ([`Unseen`]) reads every name of its module's scope and of a class's
//! body as any string, and no anchor and no `str` as the builtin; a
//! function's own names are read as before, unless a frame's `f_locals`
//! may write them too. So is a name of the module's scope that Python
//! finds among the builtins or sets itself, such as `id` or `__file__`,
//! where the file binds it.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

use ruff_python_ast::Expr;

/// A name as a scope binds it: the text's own, or a private name renamed
/// for its class.
pub(super) type Name<'a> = Cow<'a, str>;

/// A name that a scope declares `global` or `nonlocal`, kept in a set so
/// that it is looked up and never looked through: a test counts each
/// comparison of two such names ([`COMPARED`]).
#[derive(Clone)]
pub(super) struct Declared<'a>(pub(super) Name<'a>);

impl PartialEq for Declared<'_> {
    fn eq(&self, other: &Self) -> bool {
        #[cfg(test)]
        COMPARED.with(|compared| compared.set(compared.get() + 1));
        self.0 == other.0
    }
}

impl Eq for Declared<'_> {}

impl Hash for Declared<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

#[cfg(test)]
thread_local! {
    /// How many times two declared names were compared on this thread.
    pub(super) static COMPARED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// What kind of scope a scope is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// The module's own.
    Module,
    /// A function's or a `lambda`'s.
    Function,
    /// A class's body.
    Class,
    /// A comprehension's or a generator expression's.
    Comprehension,
    /// The scope of a definition's type parameters, which sees the names
    /// of a class's body that it stands in, and which is read here as
    /// knowing none of them.
    Annotation,
}

/// How a scope renames a private name, `__x` and no dunder.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Private<'a> {
    /// It does not: no class stands around it, or the class's name is all
    /// underscores.
    Kept,
    /// As `_<class>__x`, the class's name being this, without its leading
    /// underscores.
    Class(&'a str),
    /// As Python renames a class's type parameters alone: a private name
    /// read here is not followed.
    Unsure,
}

impl<'a> Private<'a> {
    /// Returns how the body of a class of the name `class` renames a
    /// private name.
    pub(super) fn of(class: &'a str) -> Self {
        match class.trim_start_matches('_') {
            "" => Self::Kept,
            stripped => Self::Class(stripped),
        }
    }

    /// Returns `name` as a scope that renames so binds it and reads it; none
    /// where a private name is not followed.
    pub(super) fn rename(self, name: &'a str) -> Option<Name<'a>> {
        let private = name.starts_with("__") && !name.ends_with("__") && !name.contains('.');
        match self {
            Self::Class(class) if private => Some(Cow::Owned(format!("_{class}{name}"))),
            Self::Unsure if private => None,
            Self::Kept | Self::Class(_) | Self::Unsure => Some(Cow::Borrowed(name)),
        }
    }
}

/// One scope: its kind, the scope that it stands in, how it renames a
/// private name, and the names that it declares `global` and `nonlocal`.
pub(super) struct Scope<'a> {
    /// What kind of scope it is.
    pub(super) kind: Kind,
    /// The scope that it stands in, by its index; none for the module's.
    pub(super) parent: Option<usize>,
    /// How it renames a private name.
    pub(super) private: Private<'a>,
    /// The names that it declares `global`.
    pub(super) globals: HashSet<Declared<'a>>,
    /// The names that it declares `nonlocal`.
    pub(super) nonlocals: HashSet<Declared<'a>>,
}

impl<'a> Scope<'a> {
    /// Returns a scope of `kind` inside the scope at `parent`, which renames
    /// a private name as `private` says, and declares no name `global` or
    /// `nonlocal`.
    pub(super) fn new(kind: Kind, parent: Option<usize>, private: Private<'a>) -> Self {
        Self {
            kind,
            parent,
            private,
            globals: HashSet::new(),
            nonlocals: HashSet::new(),
        }
    }
}

/// How a scope binds a name once.
#[derive(Clone, Copy)]
pub(super) enum How<'a> {
    /// `name = value` or `name: T = value`: the value's expression.
    Plain(&'a Expr),
    /// An import, by where its name in the statement starts, and what it
    /// binds the name to.
    Import(u32, Imports<'a>),
    /// A target of a `for` or of a comprehension that is a name, or a name
    /// among the names of a tuple or a list with no starred one: each item
    /// of what it goes through, or the item's element at a place.
    Each(Each<'a>),
    /// Any other way: a parameter, another target of `for` or of a
    /// comprehension, a target of `with` or `except`, an unpacking, `+=`,
    /// `:=`, `del`, `def`, `class`, a pattern, a type parameter, or a
    /// binding but an import's through `global` or `nonlocal`, whose value
    /// is read in another scope than the one that it lands in.
    Other,
}

/// What an import binds a name to, as far as the reading of a call needs
/// it.
#[derive(Clone, Copy)]
pub(super) enum Imports<'a> {
    /// `import a.b`, with no alias: the module, whose first part it binds.
    Module(&'a str),
    /// `from a.b import c`, from the top: the module that it imports from.
    Name {
        /// The module, as written.
        module: &'a str,
    },
    /// `import a.b as c`, or a relative `from` import.
    Other,
}

/// What a target of a `for` or of a comprehension takes from each item.
#[derive(Clone, Copy)]
pub(super) struct Each<'a> {
    /// What the loop goes through.
    pub(super) over: &'a Expr,
    /// The scope that it is read in.
    pub(super) scope: usize,
    /// The place of the element of each item that the name takes, where the
    /// target is a tuple or a list of names; none where it takes the item.
    pub(super) at: Option<usize>,
}

/// Which names a file may bind where its text does not say, the fewest
/// first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Unseen {
    /// None: every binding is written.
    Nothing,
    /// Those of its module's scope and of a class's body: by a star import,
    /// `globals()`, `locals()`, `vars()`, `exec` or `eval` given no
    /// namespace built in place, a write through a module that `sys.modules`
    /// gives, a function's `__globals__`, a frame's `f_globals`, or a
    /// statement that is not read.
    Namespaces,
    /// Those of every scope: a frame's `f_locals`, which writes through to
    /// a function's names.
    Every,
}

/// Where a name read in a scope is looked up.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Found {
    /// No scope of the file binds it there: a builtin, a name that the
    /// module holds before its first statement, or none.
    Unbound,
    /// The scope at this index binds it.
    In(usize),
    /// A class's body at this index binds it, read there: the body's
    /// value, or the module's at the second index, or a builtin's where
    /// the module binds none.
    Class(usize, Option<usize>),
    /// A scope binds it that this reading does not follow.
    Unknown,
}

/// The scopes of one file and every binding in each.
pub(super) struct Scopes<'a> {
    /// The scopes, the module's first.
    pub(super) each: Vec<Scope<'a>>,
    /// Each name that a scope binds, with every way it binds it there.
    pub(super) bindings: HashMap<(usize, Name<'a>), Vec<How<'a>>>,
    /// Which names the file may bind where the text does not say.
    pub(super) unseen: Unseen,
    /// The names, each with the scope that binds it, that the file reads
    /// otherwise than by going through what they hold, reading an item of it
    /// or its `__module__`, or asking whether it holds one, or whose items
    /// or attributes it sets or deletes: a collection that such a name holds
    /// may change after it is made, and a class may be changed.
    pub(super) touched: HashSet<(usize, Name<'a>)>,
    /// The names, each with the scope that binds it, that a `class`
    /// statement binds, each with whether the class is plain: no
    /// decorator, no keyword and no base but `object`.
    pub(super) classes: HashMap<(usize, Name<'a>), bool>,
    /// The names, each with the scope that binds it, with how many `+=`
    /// statements bind it there.
    pub(super) grown: HashMap<(usize, Name<'a>), usize>,
    /// The first parameter of each function defined directly in a class's
    /// body, `self` or `cls`, each with the function's scope.
    pub(super) firsts: HashSet<(usize, Name<'a>)>,
}

impl<'a> Scopes<'a> {
    /// Returns the kind of the scope at `scope`.
    pub(super) fn kind(&self, scope: usize) -> Kind {
        self.each
            .get(scope)
            .map_or(Kind::Module, |found| found.kind)
    }

    /// Returns `name`, read in the scope at `scope`, as the scope reads it:
    /// a private name renamed for its class; none where it is not followed.
    pub(super) fn named(&self, scope: usize, name: &'a str) -> Option<Name<'a>> {
        self.each.get(scope)?.private.rename(name)
    }

    /// Returns each scope that may bind `name`, as written and read in the
    /// scope at `scope`, with the name as it binds it.
    pub(super) fn binders(&self, scope: usize, name: &'a str) -> Vec<(usize, Name<'a>)> {
        let Some(named) = self.named(scope, name) else {
            return Vec::new();
        };
        let binders = match self.lookup(scope, &named) {
            Found::In(binder) => [Some(binder), None],
            Found::Class(body, module) => [Some(body), module],
            Found::Unbound | Found::Unknown => return Vec::new(),
        };
        binders
            .into_iter()
            .flatten()
            .map(|binder| (binder, named.clone()))
            .collect()
    }

    /// Returns whether the names of the scope at `scope` may be bound where
    /// the text does not say.
    pub(super) fn unseen(&self, scope: usize) -> bool {
        match (self.unseen, self.kind(scope)) {
            (Unseen::Nothing, _)
            | (Unseen::Namespaces, Kind::Function | Kind::Comprehension | Kind::Annotation) => {
                false
            }
            (Unseen::Namespaces, Kind::Module | Kind::Class) | (Unseen::Every, _) => true,
        }
    }

    /// Returns every way that the scope at `scope` binds `name`.
    pub(super) fn ways(&self, scope: usize, name: &Name<'a>) -> &[How<'a>] {
        self.bindings
            .get(&(scope, name.clone()))
            .map_or(&[], Vec::as_slice)
    }

    /// Returns whether the scope at `scope` binds `name`.
    fn binds(&self, scope: usize, name: &Name<'a>) -> bool {
        self.bindings.contains_key(&(scope, name.clone()))
    }

    /// Returns where `name`, as the scope at `scope` reads it, is looked up.
    pub(super) fn lookup(&self, scope: usize, name: &Name<'a>) -> Found {
        let Some(here) = self.each.get(scope) else {
            return Found::Unknown;
        };
        let declared = Declared(name.clone());
        if scope != 0 && here.globals.contains(&declared) {
            return self.global(name);
        }
        if here.nonlocals.contains(&declared) {
            return self.enclosing(here.parent, name);
        }
        match here.kind {
            Kind::Module => self.global(name),
            Kind::Class if self.binds(scope, name) => match self.global(name) {
                Found::In(module) => Found::Class(scope, Some(module)),
                Found::Unbound | Found::Class(..) | Found::Unknown => Found::Class(scope, None),
            },
            Kind::Function | Kind::Comprehension | Kind::Annotation if self.binds(scope, name) => {
                Found::In(scope)
            }
            Kind::Annotation
                if here.parent.is_some_and(|parent| {
                    self.kind(parent) == Kind::Class && self.binds(parent, name)
                }) =>
            {
                Found::Unknown
            }
            Kind::Class | Kind::Function | Kind::Comprehension | Kind::Annotation => {
                self.enclosing(here.parent, name)
            }
        }
    }

    /// Returns where `name` is looked up from the scopes around a scope,
    /// the nearest first at `from`: the bodies of classes are passed over.
    pub(super) fn enclosing(&self, mut from: Option<usize>, name: &Name<'a>) -> Found {
        while let Some(scope) = from {
            let Some(here) = self.each.get(scope) else {
                return Found::Unknown;
            };
            match here.kind {
                Kind::Module => return self.global(name),
                Kind::Class => {}
                Kind::Function | Kind::Comprehension | Kind::Annotation => {
                    let declared = Declared(name.clone());
                    if here.globals.contains(&declared) {
                        return self.global(name);
                    }
                    if !here.nonlocals.contains(&declared) && self.binds(scope, name) {
                        return Found::In(scope);
                    }
                }
            }
            from = here.parent;
        }
        Found::Unknown
    }

    /// Returns where `name` is looked up among the module's names.
    fn global(&self, name: &Name<'a>) -> Found {
        if self.binds(0, name) {
            Found::In(0)
        } else {
            Found::Unbound
        }
    }

    /// Returns whether `name`, read in the scope at `scope`, is the one
    /// that Python gives before the file binds it: a builtin, or a name of
    /// the module's place such as `__name__`.
    pub(super) fn given(&self, scope: usize, name: &'a str) -> bool {
        self.unseen == Unseen::Nothing
            && self
                .named(scope, name)
                .is_some_and(|name| self.lookup(scope, &name) == Found::Unbound)
    }
}
