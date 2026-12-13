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

use facts::Callee;
use ruff_python_ast::{Expr, ExprCall, ExprDict, Number};

use super::scopes::{Found, How, Imports, Scopes};

mod value;

pub(super) use value::value;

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
    /// The code that `exec` runs given globals whose `__builtins__` is an
    /// empty dict, built in place, as [`Given::Code`] holds it, with the
    /// globals: with no `__import__` to call, its own import statements
    /// raise, where it never names `__builtins__`, and no other key of the
    /// globals may be `__builtins__` too, which gives them again.
    Sealed {
        /// The globals.
        globals: &'a ExprDict,
        /// The code, where it is given.
        code: Option<&'a Expr>,
    },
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
            Self::Sealed { code, .. } => code,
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

/// How a call that runs a program passes the program's arguments.
#[derive(Clone, Copy)]
pub(crate) enum Passes {
    /// One by one, the program first: `asyncio`'s
    /// `create_subprocess_exec`, and pytest's `pytester.run` and
    /// `testdir.run`.
    Each,
    /// One by one, after the program's path, at the place given, and its
    /// own name, which Python never reads as an option: `os`'s `execl`,
    /// `execle`, `execlp` and `execlpe` (0), and `spawnl`, `spawnle`,
    /// `spawnlp` and `spawnlpe` (1).
    Named(usize),
    /// As a list after the program's path, at the place given, the list's
    /// first item the program's own name: `os`'s `execv`, `execve`,
    /// `execvp` and `execvpe` (0), and `spawnv`, `spawnve`, `spawnvp` and
    /// `spawnvpe` (1).
    Listed(usize),
}

/// Returns how `call` passes a program's arguments, where it is a call
/// that runs a program given them as positional arguments or a list of
/// them.
pub(crate) fn passes(call: &ExprCall) -> Option<Passes> {
    let names = chain(call)?;
    match names.as_slice() {
        ["create_subprocess_exec", ..] | ["run", "pytester" | "testdir", ..] => Some(Passes::Each),
        ["execl" | "execle" | "execlp" | "execlpe", "os", ..] => Some(Passes::Named(0)),
        ["spawnl" | "spawnle" | "spawnlp" | "spawnlpe", "os", ..] => Some(Passes::Named(1)),
        ["execv" | "execve" | "execvp" | "execvpe", "os", ..] => Some(Passes::Listed(0)),
        ["spawnv" | "spawnve" | "spawnvp" | "spawnvpe", "os", ..] => Some(Passes::Listed(1)),
        _ => None,
    }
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
        Callee::Program if let Some(globals) = sealed(call) => Given::Sealed {
            globals,
            code: at(0, "source").map(compiled),
        },
        Callee::Program => {
            at(0, "source").map_or(Given::Absent, |source| Given::Code(compiled(source)))
        }
        Callee::Pytest => Given::Absent,
    }
}

/// Returns the globals that `call`, a call of `exec` or `eval`, gives the
/// code: its second argument or `globals=`; none where an argument is
/// starred, which may hold them.
pub(crate) fn globals_given(call: &ExprCall) -> Option<&Expr> {
    let arguments = &call.arguments;
    if arguments.args.iter().any(Expr::is_starred_expr) {
        return None;
    }
    arguments.args.get(1).or_else(|| {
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
    })
}

/// Returns the globals that `call`, a call of `exec`, gives the code, where
/// they are a dict built in place with no `**`, whose last `__builtins__`
/// written as a string is an empty dict: whether another key may be
/// `__builtins__` too is for the folding (`folds.rs`).
fn sealed(call: &ExprCall) -> Option<&ExprDict> {
    let Some(Expr::Dict(globals)) = globals_given(call) else {
        return None;
    };
    let mut builtins = None;
    for item in &globals.items {
        match &item.key {
            None => return None,
            Some(Expr::StringLiteral(key)) if key.value.to_str() == "__builtins__" => {
                builtins = Some(&item.value);
            }
            Some(_) => {}
        }
    }
    matches!(builtins, Some(Expr::Dict(empty)) if empty.items.is_empty()).then_some(globals)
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
