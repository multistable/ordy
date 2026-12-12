// SPDX-License-Identifier: MIT OR Apache-2.0
//! The calls that import, list or run modules by their names: which call
//! one is, by what is called as written, and which of its arguments names
//! the modules; and that argument's value, folded as a computed string is,
//! of which every value is kept.
//!
//! A call is one of them where what is called is the callee's name alone,
//! or written after the last name of the module that holds it:
//! `import_module` or `importlib.import_module`, `__import__` or
//! `importlib.__import__`, `find_spec` or `util.find_spec`, `patch`,
//! `mock.patch` or pytest's `mocker.patch` and `module_mocker.patch`, and
//! the builtin `exec`, which runs code (`programs.rs`), the code that
//! `compile` is given where `exec` runs what it compiles. A method of the
//! same name on anything else, `client.patch(url)` or a finder's
//! `find_spec`, is another function. A name alone is the function unless
//! the file defines it itself, and `exec` unless the file binds it but
//! from `builtins` (`the_library_s`). Two
//! calls read their argument as `resolve_name` reads its name where it is
//! a string: `patch.dict` and `patch.multiple`. pytest's
//! `monkeypatch.setattr` given two arguments reads its target as
//! `import_module` reads its name, but for its last part, whatever it is.

use std::collections::BTreeSet;

use facts::{Callee, Values};
use fold::Shape;
use ruff_python_ast::{Expr, ExprCall, Number};

use super::anchor::{Folding, Start};
use super::programs;
use super::scopes::{Found, How, Imports, Scopes};

/// One call that names modules, as what is called is written.
#[derive(Clone, Copy)]
pub(crate) struct Called<'a> {
    /// Which call it is.
    pub(crate) callee: Callee,
    /// How it is written.
    form: Form,
    /// The name that what is called starts with, where it is a function
    /// called by its name alone, or `patch` by its own before `.dict` or
    /// `.multiple`: a binding of the file may make it another function.
    pub(crate) bare: Option<&'a str>,
}

/// How a call that names modules is written.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
    /// Its callee's own function.
    Function,
    /// `patch.dict(in_dict, …)`, `unittest.mock`'s, which imports a string
    /// `in_dict` by `resolve_name`.
    Dict,
    /// `patch.multiple(target, …)`, `unittest.mock`'s, which imports a
    /// string `target` by `resolve_name`.
    Multiple,
    /// `monkeypatch.setattr(target, value)`, pytest's, which imports a
    /// string `target` but for its last part by the import system, part by
    /// part, as `import_module` does, and reads no `:`.
    SetAttr,
}

impl Called<'_> {
    /// Returns whether the call names modules only where its argument is a
    /// string: other values are objects that it patches in place. pytest's
    /// two-argument `monkeypatch.setattr` raises unless its target is a
    /// string, so every target is read, as `patch`'s is.
    pub(crate) fn of_a_string(self) -> bool {
        matches!(self.form, Form::Dict | Form::Multiple)
    }
}

/// The argument of a call that names its modules, as the call is given it.
#[derive(Clone, Copy)]
pub(crate) enum Given<'a> {
    /// An expression whose value is the name, or the names' prefix.
    Name(&'a Expr),
    /// The name of `__import__`, read at its level, and whether the call is
    /// given a list of names that may be other than empty, which it imports
    /// beneath its module too.
    Imported {
        /// The expression whose value is the name.
        name: &'a Expr,
        /// Whether a list of names is given.
        listed: bool,
        /// Where the name is read from.
        level: Level,
    },
    /// The path of a call that lists modules, read as the prefix of the
    /// names that it gives where it is a package's `__path__`.
    Path(&'a Expr),
    /// The code that `exec` runs, or that `compile` compiles where `exec`
    /// runs what it compiles, which runs
    /// in its caller's module.
    Code(&'a Expr),
    /// The target of `monkeypatch.setattr`, whose module is all of it but
    /// its last part.
    Target(&'a Expr),
    /// Not given: any string.
    Absent,
}

impl<'a> Given<'a> {
    /// Returns the expression given, where one is.
    pub(crate) const fn expression(self) -> Option<&'a Expr> {
        match self {
            Self::Name(expression)
            | Self::Imported {
                name: expression, ..
            }
            | Self::Path(expression)
            | Self::Code(expression)
            | Self::Target(expression) => Some(expression),
            Self::Absent => None,
        }
    }
}

/// Where `__import__` reads its name from, as its `level` argument says.
#[derive(Clone, Copy)]
pub(crate) enum Level {
    /// From the top: no level given, or the literal 0.
    Top,
    /// From the file's package, as a relative name with this many dots is,
    /// a literal level of 1 or more.
    Up(u8),
    /// A level that is no literal integer, which the text does not work out.
    Unknown,
}

/// Returns the names of what `call` calls, the last first, where it is a
/// chain of names.
fn chain(call: &ExprCall) -> Option<Vec<&str>> {
    let mut names = Vec::new();
    let mut at = &*call.func;
    while let Expr::Attribute(attribute) = at {
        names.push(attribute.attr.id.as_str());
        at = &attribute.value;
    }
    let Expr::Name(name) = at else {
        return None;
    };
    names.push(name.id.as_str());
    Some(names)
}

/// Returns what is called by `call`, as written, where it is a chain of
/// names: `importlib.import_module`.
pub(crate) fn written(call: &ExprCall) -> Option<String> {
    let mut names = chain(call)?;
    names.reverse();
    Some(names.join("."))
}

/// Returns whether `name` is the last name of a module or a fixture that
/// holds `patch`: `mock`, pytest's `mocker` or one of its wider fixtures,
/// such as `module_mocker`.
fn patches(name: &str) -> bool {
    matches!(name, "mock" | "mocker") || name.ends_with("_mocker")
}

/// Returns which call `call` is; none where it is none of [`Callee`]'s,
/// such as a method of the same name on what is no chain of names,
/// `load().patch(...)`, or `monkeypatch.setattr` given other than two
/// arguments.
pub(crate) fn callee(call: &ExprCall) -> Option<Called<'_>> {
    let names = chain(call)?;
    let function = |callee| Called {
        callee,
        form: Form::Function,
        bare: None,
    };
    let called = match names.as_slice() {
        [last] => {
            let callee = match *last {
                "walk_packages" => Callee::WalkPackages,
                "iter_modules" => Callee::IterModules,
                "resolve_name" => Callee::ResolveName,
                "import_module" => Callee::ImportModule,
                "__import__" => Callee::Import,
                "importorskip" => Callee::ImportOrSkip,
                "find_spec" => Callee::FindSpec,
                "patch" => Callee::Patch,
                "exec" => Callee::Program,
                _ => return None,
            };
            Called {
                bare: Some(*last),
                ..function(callee)
            }
        }
        [method @ ("dict" | "multiple"), "patch", rest @ ..] => {
            let form = if *method == "dict" {
                Form::Dict
            } else {
                Form::Multiple
            };
            let bare = match rest {
                [] => Some("patch"),
                [owner, ..] if patches(owner) => None,
                [_, ..] => return None,
            };
            Called {
                callee: Callee::ResolveName,
                form,
                bare,
            }
        }
        ["setattr", "monkeypatch", ..] if two_arguments(call) => Called {
            callee: Callee::ImportModule,
            form: Form::SetAttr,
            bare: None,
        },
        [last, before, ..] => function(match (*last, *before) {
            ("walk_packages", "pkgutil") => Callee::WalkPackages,
            ("iter_modules", "pkgutil") => Callee::IterModules,
            ("resolve_name", "pkgutil") => Callee::ResolveName,
            ("import_module", "importlib") => Callee::ImportModule,
            ("__import__", "builtins" | "importlib") => Callee::Import,
            ("importorskip", "pytest") => Callee::ImportOrSkip,
            ("find_spec", "util") => Callee::FindSpec,
            ("patch", owner) if patches(owner) => Callee::Patch,
            ("exec", "builtins") => Callee::Program,
            _ => return None,
        }),
        [] => return None,
    };
    Some(called)
}

/// Returns the code that `exec` runs of `source`, what it is given: the
/// code that a call of `compile` given it is given, by its place or as
/// `source`, and `source` itself otherwise.
fn compiled(source: &Expr) -> &Expr {
    if let Expr::Call(inner) = source
        && matches!(&*inner.func, Expr::Name(name) if name.id.as_str() == "compile")
        && let Some(code) = inner.arguments.args.first().or_else(|| {
            inner
                .arguments
                .keywords
                .iter()
                .find(|keyword| {
                    keyword
                        .arg
                        .as_ref()
                        .is_some_and(|arg| arg.id.as_str() == "source")
                })
                .map(|keyword| &keyword.value)
        })
    {
        return code;
    }
    source
}

/// Returns whether `call` passes a program's arguments one by one, each a
/// positional argument: `asyncio`'s `create_subprocess_exec`, `os`'s
/// `spawnl`, `spawnle`, `spawnlp`, `spawnlpe`, `execl`, `execle`, `execlp`
/// and `execlpe`, and pytest's `pytester.run` and `testdir.run`.
pub(crate) fn runs_one_by_one(call: &ExprCall) -> bool {
    let Some(names) = chain(call) else {
        return false;
    };
    matches!(
        names.as_slice(),
        ["create_subprocess_exec", ..]
            | [
                "spawnl"
                    | "spawnle"
                    | "spawnlp"
                    | "spawnlpe"
                    | "execl"
                    | "execle"
                    | "execlp"
                    | "execlpe",
                "os",
                ..,
            ]
            | ["run", "pytester" | "testdir", ..]
    )
}

/// Returns whether `call` is given two arguments by their places, neither
/// starred, and no keyword but `raising`: `monkeypatch.setattr` so given
/// imports its first.
fn two_arguments(call: &ExprCall) -> bool {
    let arguments = &call.arguments;
    let keywords = arguments.keywords.iter().all(|keyword| {
        keyword
            .arg
            .as_ref()
            .is_some_and(|arg| arg.id.as_str() == "raising")
    });
    arguments.args.len() == 2 && !arguments.args.iter().any(Expr::is_starred_expr) && keywords
}

/// Returns whether `name`, read in the scope at `scope`, is the function
/// of a library that a call by `name` alone names: where no scope of the
/// file binds it there, as a builtin's name is, or the scope that binds it
/// may bind names where the text does not say, as after a star import; or
/// where one of its bindings is an import, from whatever module, as a
/// module that re-exports the function is. A name that the file defines
/// itself alone, by a `def`, a class, an assignment, a parameter or a loop,
/// is another function. `exec`, a builtin, is so only where no binding is
/// but an import from `builtins`: `exec` imported from elsewhere is
/// another function.
pub(super) fn the_library_s(scopes: &Scopes<'_>, name: &str, scope: usize) -> bool {
    let Some(named) = scopes
        .each
        .get(scope)
        .and_then(|here| here.private.rename(name))
    else {
        return true;
    };
    let binders = match scopes.lookup(scope, &named) {
        Found::Unbound | Found::Unknown => return true,
        Found::In(binder) => [Some(binder), None],
        Found::Class(body, module) => [Some(body), module],
    };
    if name == "exec" {
        return binders.into_iter().flatten().all(|binder| {
            scopes
                .ways(binder, &named)
                .iter()
                .all(|way| matches!(way, How::Import(_, Imports::Name { module: "builtins" })))
        });
    }
    binders.into_iter().flatten().any(|binder| {
        scopes.unseen(binder)
            || scopes
                .ways(binder, &named)
                .iter()
                .any(|way| matches!(way, How::Import(..)))
    })
}

/// Returns the argument of `call`, a call that `called` says, that names
/// its modules, by its place among the positional arguments or by its
/// keyword.
pub(crate) fn given<'a>(call: &'a ExprCall, called: Called<'_>) -> Given<'a> {
    let arguments = &call.arguments;
    let at = |place: usize, keyword: &str| {
        arguments.args.get(place).or_else(|| {
            arguments
                .keywords
                .iter()
                .find(|each| {
                    each.arg
                        .as_ref()
                        .is_some_and(|arg| arg.id.as_str() == keyword)
                })
                .map(|each| &each.value)
        })
    };
    let named = |place: usize, keyword: &str| at(place, keyword).map_or(Given::Absent, Given::Name);
    match called.callee {
        Callee::WalkPackages | Callee::IterModules => {
            let prefix = at(1, "prefix").filter(|prefix| !empty(prefix));
            // Given no prefix, `walk_packages` names and imports each package
            // that it finds by its name alone, from the top.
            let lists = called.callee == Callee::IterModules;
            match (prefix, at(0, "path")) {
                (Some(prefix), _) => Given::Name(prefix),
                (None, Some(path)) if lists => Given::Path(path),
                (None, Some(_) | None) => Given::Absent,
            }
        }
        Callee::Import => {
            let listed = at(3, "fromlist").is_some_and(|names| !empty(names));
            let level = at(4, "level").map_or(Level::Top, level);
            at(0, "name").map_or(Given::Absent, |name| Given::Imported {
                name,
                listed,
                level,
            })
        }
        Callee::ResolveName if called.form == Form::Dict => named(0, "in_dict"),
        Callee::ResolveName if called.form == Form::Multiple => named(0, "target"),
        Callee::ImportModule if called.form == Form::SetAttr => {
            at(0, "target").map_or(Given::Absent, Given::Target)
        }
        Callee::ImportModule | Callee::FindSpec | Callee::ResolveName => named(0, "name"),
        Callee::ImportOrSkip => named(0, "modname"),
        Callee::Patch => named(0, "target"),
        Callee::Program => {
            at(0, "source").map_or(Given::Absent, |source| Given::Code(compiled(source)))
        }
        Callee::Pytest => Given::Absent,
    }
}

/// Returns the level that `expression` gives `__import__`: a literal
/// integer, 0 from the top and else the dots of a relative name; any other
/// expression, and a level above 255, which this reading does not keep, is not
/// worked out.
fn level(expression: &Expr) -> Level {
    let Expr::NumberLiteral(literal) = expression else {
        return Level::Unknown;
    };
    let Number::Int(level) = &literal.value else {
        return Level::Unknown;
    };
    match level.as_u8() {
        Some(0) => Level::Top,
        Some(dots) => Level::Up(dots),
        None => Level::Unknown,
    }
}

/// Returns whether `expression` is written as nothing: `None`, an empty
/// text, or an empty list or tuple.
fn empty(expression: &Expr) -> bool {
    if let Expr::StringLiteral(text) = expression {
        return text.value.to_str().is_empty();
    }
    if let Expr::List(items) = expression {
        return items.elts.is_empty();
    }
    if let Expr::Tuple(items) = expression {
        return items.elts.is_empty();
    }
    matches!(expression, Expr::NoneLiteral(_))
}

/// Returns the value that the facts keep of `folding`, a call's argument,
/// whatever it is: its anchor, and its known strings in order and each
/// once, or its open value; any string where it is not worked out; no
/// string where it is none. The name of `__import__` given a level of 1 or
/// more is kept after that many dots, as the relative name that a `from`
/// statement writes for it, and any string where it follows an anchor;
/// any string where its level is not worked out, or where, after no
/// anchor, a name of its starts with a dot, or is empty at level 0, which
/// it does not import as written; after an anchor, the name is the
/// anchor's followed by what is written, as a folded string's is.
/// Where it is given a list of names, they are imported beneath its module
/// too: one known name is read as its prefix, followed by the dot that
/// joins a name to it, none after dots alone, and any other value as any
/// string after its prefix.
pub(super) fn value(folding: &Folding, given: Given<'_>) -> (Option<Start>, Values) {
    let any = || Values::Open {
        prefix: String::new(),
        suffix: String::new(),
    };
    let values = match folding.rest.shape() {
        Shape::Exact(text) => Values::Known(vec![text.to_owned()]),
        Shape::Several(strings) => Values::Known(strings.iter().cloned().collect()),
        Shape::Open { prefix, suffix } => Values::Open {
            prefix: prefix.to_owned(),
            suffix: suffix.to_owned(),
        },
        Shape::Anything => any(),
        Shape::Nothing => Values::Known(Vec::new()),
    };
    if let Given::Target(_) = given {
        return owner(folding.start, values);
    }
    if let Given::Code(_) = given {
        let code = (folding.text && folding.start.is_none()).then_some(values);
        return (None, programs::code(code, programs::Ran::Within));
    }
    let Given::Imported { listed, level, .. } = given else {
        return (folding.start, values);
    };
    let (start, values) = match level {
        Level::Top if folding.start.is_some() || !dot_first(&values) && !empty_name(&values) => {
            (folding.start, values)
        }
        Level::Up(dots) if folding.start.is_none() && !dot_first(&values) => {
            (None, below(dots, values))
        }
        Level::Top | Level::Up(_) | Level::Unknown => return (None, any()),
    };
    if !listed {
        return (start, values);
    }
    let values = match values {
        Values::Known(strings) => match strings.as_slice() {
            [one] => {
                let dot = if one.ends_with('.') { "" } else { "." };
                Values::Open {
                    prefix: format!("{one}{dot}"),
                    suffix: String::new(),
                }
            }
            _ => any(),
        },
        Values::Open { prefix, .. } => Values::Open {
            prefix,
            suffix: String::new(),
        },
    };
    (start, values)
}

/// Returns the module that pytest's `monkeypatch.setattr` imports of a
/// target that `values` may be, after `start` where there is one: each
/// known target but for its last part, and none of a target with no dot,
/// which it refuses; any string after the anchor where such a target
/// follows one, whose name then holds the last dot. An open value is kept
/// as it is: the package that its start names, as linking reads it (2.71),
/// holds every module that it may be cut to.
fn owner(start: Option<Start>, values: Values) -> (Option<Start>, Values) {
    let Values::Known(strings) = values else {
        return (start, values);
    };
    if start.is_some() && strings.iter().any(|string| !string.contains('.')) {
        let any = Values::Open {
            prefix: String::new(),
            suffix: String::new(),
        };
        return (start, any);
    }
    let modules: BTreeSet<String> = strings
        .iter()
        .filter_map(|string| string.rsplit_once('.'))
        .map(|(module, _)| module.to_owned())
        .collect();
    (start, Values::Known(modules.into_iter().collect()))
}

/// Returns whether a name that `values` may be starts with a dot, which
/// `__import__` does not import as it is written: a known name, or the start
/// of an open value.
fn dot_first(values: &Values) -> bool {
    match values {
        Values::Known(strings) => strings.iter().any(|string| string.starts_with('.')),
        Values::Open { prefix, .. } => prefix.starts_with('.'),
    }
}

/// Returns whether `values` knows the empty name, which `__import__` imports
/// only at a level of 1 or more, as the package itself.
fn empty_name(values: &Values) -> bool {
    matches!(values, Values::Known(strings) if strings.iter().any(String::is_empty))
}

/// Returns `values`, the names of `__import__` at a level of `dots`, each
/// after that many dots, as a relative name is written.
fn below(dots: u8, values: Values) -> Values {
    let dots = ".".repeat(usize::from(dots));
    match values {
        Values::Known(strings) => Values::Known(
            strings
                .into_iter()
                .map(|string| format!("{dots}{string}"))
                .collect(),
        ),
        Values::Open { prefix, suffix } => Values::Open {
            prefix: format!("{dots}{prefix}"),
            suffix,
        },
    }
}
