// SPDX-License-Identifier: MIT OR Apache-2.0
//! The dotted names that a file asks for by its strings, its calls that name modules and its declarations, and the calls whose names it does not work out, read from its facts and its module name alone (2.69 to 2.75 and 2.83 to 2.86 of `docs/spec/graph.md`).

use std::num::NonZeroU32;
use std::ops::RangeInclusive;

use facts::{Anchor, Call, Callee, Facts, Imported, Origin, Values, identifier};

use super::super::hop::{MainGuard, standing};
use super::super::names::{Named, writable};
use super::super::statement::{asked, from_the_top};
use crate::edge::{Loads, Means};
use crate::name::first_part;

/// The word of ordy's own declarations: `ordy` of `# ordy: loads(a.b)`.
pub(super) const TOOL: &str = "ordy";

/// The verb of a declaration of loads.
pub(super) const LOADS: &str = "loads";

/// How a file asks for a dotted name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum By {
    /// A string literal, or a known value of a folded string (2.70).
    String,
    /// The start of a folded string whose value is open: the name, and
    /// every file under the package that it names (2.71).
    Open,
    /// A declaration of loads, which lists the name (2.73).
    Declared,
    /// The start of the names that a call listing modules gives: the
    /// package, and every file under it (2.84).
    Discovery,
    /// A name that a call imports by the import system, one of whose parts
    /// is no identifier, as `0143_initial` or `my-module` is: each part the
    /// file or the folder of exactly that name (2.85).
    Exact,
    /// A module that a program the file runs imports, or that it runs by
    /// `-m` (2.87).
    Program,
    /// A module that a program the file runs by `-m` names, one of whose
    /// parts is no identifier, a keyword or empty, as `my-tool` or
    /// `not slow` is: each part the file or the folder of exactly that
    /// name, as far as one bears it (2.87).
    ProgramExact,
}

/// One dotted name that a file asks for: how, by what it names an external
/// package, at which hop word, and on which line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Ask {
    /// The name, as the file gives it.
    pub(super) name: String,
    /// How the file asks for it.
    pub(super) by: By,
    /// By what the name names an external package, where its first part
    /// gives nothing: a declaration, or a call that loads a module by it;
    /// none for a text that no such call takes, which names none (2.70, 2.74
    /// and 2.85).
    pub(super) means: Option<Means>,
    /// The hop word of where it is written.
    pub(super) loads: Loads,
    /// The line on which it is written.
    pub(super) line: Option<NonZeroU32>,
}

/// A call that loads a module whose name the file does not work out, unless
/// a declaration on its lines settles it (2.86).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Open {
    /// The lines that the call is written on.
    pub(super) lines: RangeInclusive<NonZeroU32>,
    /// What is called.
    pub(super) called: String,
}

impl Open {
    /// Returns whether a declaration says what the call loads: one of loads
    /// stands on its lines, `declared` holding the line of each, and none
    /// there lists a name that the codebase holds a part of and not the
    /// whole, or that is no dotted name, `short` holding the line of each
    /// that does.
    pub(super) fn is_settled(&self, declared: &[NonZeroU32], short: &[NonZeroU32]) -> bool {
        let here = |lines: &[NonZeroU32]| lines.iter().any(|line| self.lines.contains(line));
        here(declared) && !here(short)
    }
}

/// What a file asks for: the names, the line of each declaration of loads,
/// each declaration of ordy's own of another verb, by that verb and its
/// line (2.75), each call that loads a module whose name the file does not
/// work out (2.86), each call that is so unless a file bears each name
/// that it asks for exactly (2.85), and each child pytest's paths (2.88).
#[derive(Debug, Default)]
pub(super) struct Asks {
    /// The names.
    pub(super) names: Vec<Ask>,
    /// The line of each declaration of loads, one that lists no name among
    /// them.
    pub(super) declared: Vec<NonZeroU32>,
    /// The declarations of another verb.
    pub(super) other: Vec<(String, Option<NonZeroU32>)>,
    /// The calls whose names the file does not work out.
    pub(super) open: Vec<Open>,
    /// The calls whose names are worked out only where a file bears each
    /// name exactly, each after its names.
    pub(super) exact: Vec<(Vec<String>, Open)>,
    /// The paths that each child pytest is given, with its hop word and the
    /// call, which is not worked out where a path names nothing.
    pub(super) pytest: Vec<(Vec<String>, Loads, Open)>,
}

/// Returns whether `name` is a dotted name that an import statement can
/// write: one part or more, joined by dots, each an identifier and no
/// keyword (1.9).
pub(super) fn dotted(name: &str) -> bool {
    name.split('.').all(writable)
}

/// Returns whether `name` is one that the import system looks up part by
/// part, though no import statement can write it: its parts, joined by
/// dots, are none empty, and some part is no identifier or a keyword.
fn exact(name: &str) -> bool {
    !dotted(name) && name.split('.').all(|part| !part.is_empty())
}

/// Returns the name that `anchor` gives a string of the file of `facts`,
/// whose module name is `named`: its module name; its package, none for a
/// module at the top, whose package is the empty text; or the name of the
/// module that an import binds, as it writes it (2.69). None where the
/// file has no module name, or the import binds no module.
fn anchored(anchor: Anchor, facts: &Facts, named: Option<&Named<'_>>) -> Option<String> {
    match anchor {
        Anchor::Module => named.map(Named::module),
        Anchor::Package => named.and_then(Named::package).map(|parts| parts.join(".")),
        Anchor::Imported(at) => {
            let import = facts.imports.get(usize::try_from(at).ok()?)?;
            match &import.imported {
                Imported::Module {
                    module,
                    alias: Some(_),
                } => Some(module.clone()),
                Imported::Module {
                    module,
                    alias: None,
                } => Some(first_part(module).to_owned()),
                Imported::Name { .. } => asked(&import.imported, named).ok().map(|it| it.name),
                Imported::Star { .. } => None,
            }
        }
    }
}

/// Returns `text`, a name of `__import__` or the start of one, written from
/// the top: as it is, where it has no dot first; and else read at the level
/// of its dots from the package of the file whose module name is `named`,
/// as a `from` statement's relative name is (2.23), the dots alone naming
/// that package. None where the file has no package or the level leaves no
/// part of it.
fn from_the_package(text: &str, named: Option<&Named<'_>>) -> Option<String> {
    let rest = text.trim_start_matches('.');
    let Some(level) = u32::try_from(text.len() - rest.len())
        .ok()
        .and_then(NonZeroU32::new)
    else {
        return Some(text.to_owned());
    };
    let module = (!rest.is_empty()).then(|| rest.to_owned());
    from_the_top(&Origin::Relative { level, module }, named).ok()
}

/// Returns the module that `pkgutil.resolve_name` imports, given `text`: the
/// whole of it, or the part before its first `:`; none where what follows
/// that `:` is neither empty nor identifiers joined by dots, as in
/// `https://a.b`, which `resolve_name` refuses, importing nothing (2.85).
fn resolving(text: &str) -> Option<&str> {
    let Some((module, object)) = text.split_once(':') else {
        return Some(text);
    };
    (object.is_empty() || object.split('.').all(identifier)).then_some(module)
}

/// Returns the names that `call` asks for, its value read after `start`,
/// the name that its anchor gives, or the empty text, in a file whose
/// module name is `named` (2.83 to 2.85), and whether it asks for every
/// name that it may load. A call that lists modules asks for the package
/// that each name that it gives starts with, the part of its start before
/// the last dot, and every file under it; one that imports a module asks
/// for each known name, the module of `patch`'s target, its target but for
/// its last part, and of `resolve_name`'s the part before a `:`, and nothing
/// where `resolve_name` refuses what follows it (`resolving`); and for an
/// open value the package that its start names, as an open folded string
/// does; a relative name of `__import__` is read from the file's package
/// first. A name that gives no dotted name to read, as a relative one of
/// another callee does or an open start with no dot, leaves the call
/// asking for less than it may load; a known name of a callee that imports
/// by the import system, one of whose parts is no identifier, is asked for
/// as the file that bears it exactly, and a known module of a program's
/// `-m` that is no dotted name as far as a file bears it.
fn called(call: &Call, start: &str, named: Option<&Named<'_>>) -> (Vec<(String, By)>, bool) {
    let lists = matches!(call.callee, Callee::WalkPackages | Callee::IterModules);
    let package = |name: &str| name.rsplit_once('.').map(|(parts, _)| parts.to_owned());
    let imports = call.callee == Callee::Import;
    let whole = |text: &str| {
        let text = format!("{start}{text}");
        if imports {
            from_the_package(&text, named)
        } else {
            Some(text)
        }
    };
    // `pkgutil.resolve_name`, which `patch` calls on its target less its
    // last part, reads the module before a `:` and checks that each part is
    // an identifier; the import system reads any part.
    let by_the_system = matches!(
        call.callee,
        Callee::ImportModule | Callee::Import | Callee::ImportOrSkip | Callee::FindSpec
    );
    let by_resolve_name = matches!(call.callee, Callee::Patch | Callee::ResolveName);
    let read: Vec<(Option<String>, By)> = match &call.value {
        Values::Known(strings) if lists => strings
            .iter()
            .map(|string| (package(&format!("{start}{string}")), By::Discovery))
            .collect(),
        Values::Known(strings) => strings
            .iter()
            .filter_map(|string| {
                let patches = call.callee == Callee::Patch;
                let given = |text: String| if patches { package(&text) } else { Some(text) };
                let name = match whole(string).and_then(given) {
                    // A text that `resolve_name` refuses loads nothing.
                    Some(text) if by_resolve_name => Some(resolving(&text)?.to_owned()),
                    name => name,
                };
                let exactly = by_the_system && name.as_deref().is_some_and(exact);
                let by = if exactly {
                    By::Exact
                } else if call.callee != Callee::Program {
                    By::String
                } else if name.as_deref().is_some_and(dotted) {
                    By::Program
                } else {
                    // `-m` finds its module by the import system, which
                    // reads any part, after refusing a relative name.
                    By::ProgramExact
                };
                Some((name, by))
            })
            .collect(),
        Values::Open { prefix, .. } => {
            let by = if lists { By::Discovery } else { By::Open };
            // An open start of `__import__` that is the dots alone, after
            // no anchor, is any name under the package that they name.
            let dots = imports
                && start.is_empty()
                && !prefix.is_empty()
                && prefix.bytes().all(|byte| byte == b'.');
            let name = if dots {
                whole(prefix)
            } else {
                whole(prefix).and_then(|text| package(&text))
            };
            vec![(name, by)]
        }
    };
    let every = read.iter().all(|(name, by)| {
        matches!(by, By::Exact | By::ProgramExact) || name.as_deref().is_some_and(dotted)
    });
    let found = read
        .into_iter()
        .filter_map(|(name, by)| name.map(|name| (name, by)))
        .collect();
    (found, every)
}

/// Returns the name of `callee`'s function, as `CPython` 3.15, `unittest.mock`
/// and pytest name it.
const fn function(callee: Callee) -> &'static str {
    match callee {
        Callee::WalkPackages => "walk_packages",
        Callee::IterModules => "iter_modules",
        Callee::ImportModule => "import_module",
        Callee::Import => "__import__",
        Callee::ImportOrSkip => "importorskip",
        Callee::FindSpec => "find_spec",
        Callee::ResolveName => "resolve_name",
        Callee::Patch => "patch",
        Callee::Program => "python",
        Callee::Pytest => "pytest",
    }
}

/// Returns by what a name that a call of `callee` gives names an external
/// package: the call, where it loads the module of that name; none for one
/// that only looks a module up or lists modules, and for a program, whose
/// modules another process loads (2.85).
const fn loading(callee: Callee) -> Option<Means> {
    match callee {
        Callee::ImportModule
        | Callee::Import
        | Callee::ImportOrSkip
        | Callee::ResolveName
        | Callee::Patch => Some(Means::Call),
        Callee::FindSpec
        | Callee::WalkPackages
        | Callee::IterModules
        | Callee::Program
        | Callee::Pytest => None,
    }
}

/// Gives `asks` what each call of the file of `facts`, whose module name is
/// `named`, asks for (`called`), each at the hop word that `loads` gives
/// where it stands and on its line; and each call that asks for less than
/// it may load, or whose anchor gives no name, as not worked out (2.86),
/// unless it is `iter_modules`'s, which imports nothing; one that imports
/// a name as the file that bears it exactly is so where no file does
/// (2.85), which its edges decide, and a program never is so (2.87).
/// Whether a declaration settles such a call is decided once its names are
/// read.
fn calls(
    facts: &Facts,
    named: Option<&Named<'_>>,
    loads: &dyn Fn(Option<u32>) -> Loads,
    asks: &mut Asks,
) {
    for call in &facts.calls {
        let start = match call.start {
            None => Some(String::new()),
            Some(anchor) => anchored(anchor, facts, named),
        };
        let (found, every) = start.map_or((Vec::new(), false), |start| called(call, &start, named));
        let exactly: Vec<String> = found
            .iter()
            .filter(|(_, by)| *by == By::Exact)
            .map(|(name, _)| name.clone())
            .collect();
        let (loads, line) = (loads(call.within), Some(call.place.line));
        let written = call.called.as_deref().unwrap_or(function(call.callee));
        let open = Open {
            lines: call.place.line..=call.last,
            called: written.to_owned(),
        };
        // A child pytest is given paths, which no lookup of a name reads.
        if call.callee == Callee::Pytest {
            // pytest's own `__main__`, where the codebase holds pytest.
            asks.names.push(Ask {
                name: "pytest.__main__".to_owned(),
                by: By::Program,
                means: loading(call.callee),
                loads,
                line,
            });
            match &call.value {
                Values::Known(paths) => asks.pytest.push((paths.clone(), loads, open)),
                Values::Open { .. } => asks.open.push(open),
            }
            continue;
        }
        asks.names.extend(found.into_iter().map(|(name, by)| Ask {
            name,
            by,
            means: loading(call.callee),
            loads,
            line,
        }));
        if call.callee == Callee::IterModules {
            continue;
        }
        if !every {
            asks.open.push(open);
        } else if !exactly.is_empty() {
            asks.exact.push((exactly, open));
        }
    }
}

/// Returns what the file of `facts`, whose module name is `named`, asks
/// for: each string literal; each known value of a folded string, after
/// the name that its anchor gives; for a folded string whose value is
/// open, the parts of its start, anchor and prefix, before the last dot;
/// what each call that names modules asks for (`called`);
/// each at the hop word of where it stands, read as a statement's is,
/// with no lazy import (2.6), and on its line; and each name that a
/// declaration of loads lists, at the hop word of where the declaration
/// stands, read so, and on the line of its `#`; and the calls that are not
/// worked out (`calls`), with the lines of the declarations of loads.
pub(super) fn asks(facts: &Facts, named: Option<&Named<'_>>) -> Asks {
    let mut asks = Asks::default();
    let loads = |within: Option<u32>| {
        let main = if facts.in_main_guard(within) {
            MainGuard::Within
        } else {
            MainGuard::Outside
        };
        standing(&facts.within(within), main)
    };
    for literal in &facts.strings {
        asks.names.push(Ask {
            name: literal.text.clone(),
            by: By::String,
            means: None,
            loads: loads(literal.within),
            line: Some(literal.place.line),
        });
    }
    for folded in &facts.folded {
        let start = match folded.start {
            None => Some(String::new()),
            Some(anchor) => anchored(anchor, facts, named),
        };
        let Some(start) = start else {
            continue;
        };
        let (loads, line) = (loads(folded.within), Some(folded.place.line));
        let mut ask = |name: String, by| {
            asks.names.push(Ask {
                name,
                by,
                means: None,
                loads,
                line,
            });
        };
        match &folded.value {
            Values::Known(strings) => {
                for string in strings {
                    ask(format!("{start}{string}"), By::String);
                }
            }
            Values::Open { prefix, .. } => {
                let open = format!("{start}{prefix}");
                if let Some((parts, _)) = open.rsplit_once('.') {
                    ask(parts.to_owned(), By::Open);
                }
            }
        }
    }
    calls(facts, named, &loads, &mut asks);
    let ordy = facts.pragmas.iter().zip(&facts.pragmas_within);
    for (pragma, within) in ordy.filter(|(pragma, _)| pragma.tool == TOOL) {
        let line = Some(pragma.place.line);
        if pragma.verb == LOADS {
            let loads = loads(*within);
            let declared = pragma.arguments.iter().map(|argument| Ask {
                name: argument.clone(),
                by: By::Declared,
                means: Some(Means::Declaration),
                loads,
                line,
            });
            asks.names.extend(declared);
            asks.declared.push(pragma.place.line);
        } else {
            asks.other.push((pragma.verb.clone(), line));
        }
    }
    asks
}
