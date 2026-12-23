// SPDX-License-Identifier: MIT OR Apache-2.0
//! The census of the pin: what linking reads of a codebase and what it gives of it, each as a line, so that the pin's inputs are held to reach every line.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use facts::{
    Anchor, Body, Callee, Change, Clause, Defined, Extent, Facts, Guard, Imported, Origin, Pragma,
    Values, Within,
};
use ordy_graph::{
    Builder, Certainty, Codebase, Found, Given, Graph, Head, Kind, LazyMode, Loads, Means, Rooted,
    Way, Why,
};

/// Every line of the census: what linking reads, then what it gives.
pub(crate) const CENSUS: [&str; 103] = [
    "a package's file",
    "a module",
    "a source file",
    "a test file",
    "import a module",
    "import a module as a name",
    "import a name from a module from the top",
    "import a name from a module relative to the file",
    "import a name from a package relative to the file",
    "import a name as a name",
    "import every name from a module from the top",
    "import every name from a module relative to the file",
    "import every name from a package relative to the file",
    "an import that binds `__getattr__`",
    "an import written lazy",
    "an import used while its module loads",
    "an import in a class",
    "an import in a function",
    "an import in a method",
    "an import under `if TYPE_CHECKING:`",
    "an import in a `try` clause",
    "an import in a `try` clause of a `try` with `finally`",
    "an import in an `except` clause",
    "an import in an `except` clause of a `try` with `finally`",
    "an import in an `else` clause",
    "an import in an `else` clause of a `try` with `finally`",
    "an import in a `finally` clause",
    "an import in an `if`",
    "an import in a `with`",
    "an import in a `for`",
    "an import in a `while`",
    "an import in a `match`",
    "a list of lazy modules set",
    "a list of lazy modules extended",
    "a list of lazy modules removed from",
    "a list of lazy modules deleted",
    "a list of lazy modules set in part",
    "a package's file defines a class",
    "a package's file defines a function",
    "a package's file assigns a name",
    "a package's file assigns `__path__`",
    "a package's file defines `__getattr__`",
    "a package's file defines a name in a body or a guard",
    "roots given",
    "a project rooted at the roots that it states",
    "a project rooted at several roots that it states",
    "a project rooted at the roots that it states, some dropped",
    "a project rooted at the root inferred",
    "a project rooted at the root inferred, each stated dropped",
    "a project passed over, its file of a form not read",
    "a project passed over, its file invalid",
    "the lazy mode normal",
    "the lazy mode all",
    "a string literal",
    "a folded string of known values",
    "a folded string whose value is open",
    "a folded string after `__name__`",
    "a folded string after `__package__` in a module",
    "a folded string after a name that `import` binds",
    "a folded string after a name that `import ... as` binds",
    "a folded string after a name that `from` binds",
    "a declaration of loads",
    "a declaration of loads in a body or a guard",
    "a call that lists modules by a known name",
    "a call that lists modules by an open name",
    "a call that imports by a known name",
    "a call that imports by an open name",
    "a call after an anchor",
    "a call of `patch`",
    "a call of `resolve_name`",
    "a call beside a declaration of loads",
    "an edge certain at import",
    "an edge certain later",
    "an edge certain for types",
    "an edge possible at import",
    "an edge possible later",
    "an edge possible for types",
    "an edge to a parent package",
    "an edge to a parent package that no statement gives",
    "an edge to a conftest",
    "an edge through a basedir",
    "an edge through a basedir, possible",
    "an edge by a string",
    "an edge by discovery",
    "an edge by a declaration",
    "an edge by a child program",
    "a declared name that names nothing",
    "a declaration of another verb",
    "an unresolved call",
    "an edge into an external package",
    "an edge into an external package by a declaration",
    "an edge into an external package by a call",
    "a missing import",
    "a missing import caught",
    "a missing import looked up in a module",
    "a missing import installed",
    "a missing import at an ignored path",
    "a statement that names the standard library",
    "a name that gives one file",
    "a name that gives several files",
    "a name that gives a package with no file",
    "a name that a namespace package's files bear",
    "a name that several projects' files bear",
];

/// Returns the lines of what linking reads of each import of `codebase`.
fn imports(codebase: &Codebase<'_>, lines: &mut BTreeSet<&'static str>) {
    for file in &codebase.files {
        for import in &file.facts.imports {
            if matches!(&import.imported, Imported::Name { alias: Some(_), .. }) {
                lines.insert("import a name as a name");
            }
            lines.insert(match &import.imported {
                Imported::Module { alias: None, .. } => "import a module",
                Imported::Module { alias: Some(_), .. } => "import a module as a name",
                Imported::Name { origin, .. } => match origin {
                    Origin::Absolute { .. } => "import a name from a module from the top",
                    Origin::Relative {
                        module: Some(_), ..
                    } => "import a name from a module relative to the file",
                    Origin::Relative { module: None, .. } => {
                        "import a name from a package relative to the file"
                    }
                },
                Imported::Star { origin } => match origin {
                    Origin::Absolute { .. } => "import every name from a module from the top",
                    Origin::Relative {
                        module: Some(_), ..
                    } => "import every name from a module relative to the file",
                    Origin::Relative { module: None, .. } => {
                        "import every name from a package relative to the file"
                    }
                },
            });
            if import.binds() == Some("__getattr__") {
                lines.insert("an import that binds `__getattr__`");
            }
            if import.lazy {
                lines.insert("an import written lazy");
            }
            if import.used_while_loading.is_some() {
                lines.insert("an import used while its module loads");
            }
            for within in file.facts.within(import.within) {
                lines.insert(stands(within));
            }
        }
    }
}

/// Returns the line of an import that stands in `within`.
const fn stands(within: &Within) -> &'static str {
    match within {
        Within::Body(Body::Class { .. }) => "an import in a class",
        Within::Body(Body::Function { .. }) => "an import in a function",
        Within::Body(Body::Method { .. }) => "an import in a method",
        Within::Guard(Guard::TypeChecking) => "an import under `if TYPE_CHECKING:`",
        Within::Guard(Guard::Try(Clause::Try { finally: false })) => "an import in a `try` clause",
        Within::Guard(Guard::Try(Clause::Try { finally: true })) => {
            "an import in a `try` clause of a `try` with `finally`"
        }
        Within::Guard(Guard::Try(Clause::Except { finally: false })) => {
            "an import in an `except` clause"
        }
        Within::Guard(Guard::Try(Clause::Except { finally: true })) => {
            "an import in an `except` clause of a `try` with `finally`"
        }
        Within::Guard(Guard::Try(Clause::Else { finally: false })) => {
            "an import in an `else` clause"
        }
        Within::Guard(Guard::Try(Clause::Else { finally: true })) => {
            "an import in an `else` clause of a `try` with `finally`"
        }
        Within::Guard(Guard::Try(Clause::Finally)) => "an import in a `finally` clause",
        Within::Guard(Guard::If) => "an import in an `if`",
        Within::Guard(Guard::With) => "an import in a `with`",
        Within::Guard(Guard::For) => "an import in a `for`",
        Within::Guard(Guard::While) => "an import in a `while`",
        Within::Guard(Guard::Match) => "an import in a `match`",
    }
}

/// Returns the lines of what linking reads of the strings and the
/// declarations of the file at `path`, whose facts are `facts`: a literal, a
/// folded string of each value and after each anchor, and a declaration of
/// loads, at the top level and in a body or a guard.
fn strings(path: &str, facts: &Facts, lines: &mut BTreeSet<&'static str>) {
    let package = path.rsplit('/').next() == Some("__init__.py");
    if !facts.strings.is_empty() {
        lines.insert("a string literal");
    }
    for folded in &facts.folded {
        lines.insert(match folded.value {
            Values::Known(_) => "a folded string of known values",
            Values::Open { .. } => "a folded string whose value is open",
        });
        let imported = |at: u32| {
            usize::try_from(at)
                .ok()
                .and_then(|at| facts.imports.get(at))
        };
        let after = match folded.start {
            Some(Anchor::Module) => Some("a folded string after `__name__`"),
            Some(Anchor::Package) if !package => {
                Some("a folded string after `__package__` in a module")
            }
            Some(Anchor::Imported(at)) => imported(at).and_then(|import| match &import.imported {
                Imported::Module { alias: None, .. } => {
                    Some("a folded string after a name that `import` binds")
                }
                Imported::Module { alias: Some(_), .. } => {
                    Some("a folded string after a name that `import ... as` binds")
                }
                Imported::Name { .. } => Some("a folded string after a name that `from` binds"),
                Imported::Star { .. } => None,
            }),
            Some(Anchor::Package) | None => None,
        };
        lines.extend(after);
    }
    for (pragma, within) in facts.pragmas.iter().zip(&facts.pragmas_within) {
        if pragma.tool == "ordy" && pragma.verb == "loads" {
            lines.insert(match within {
                None => "a declaration of loads",
                Some(_) => "a declaration of loads in a body or a guard",
            });
        }
    }
}

/// Returns the lines of what linking reads of the calls that name modules
/// in `facts`: one that lists modules and one that imports one, each by a
/// known name and by an open one, one after an anchor, `patch`'s and
/// `resolve_name`'s, and one on whose lines a declaration of loads stands.
fn calls(facts: &Facts, lines: &mut BTreeSet<&'static str>) {
    for call in &facts.calls {
        let lists = matches!(call.callee, Callee::WalkPackages | Callee::IterModules);
        lines.insert(match (lists, &call.value) {
            (true, Values::Known(_)) => "a call that lists modules by a known name",
            (true, Values::Open { .. }) => "a call that lists modules by an open name",
            (false, Values::Known(_)) => "a call that imports by a known name",
            (false, Values::Open { .. }) => "a call that imports by an open name",
        });
        if call.start.is_some() {
            lines.insert("a call after an anchor");
        }
        if call.callee == Callee::Patch {
            lines.insert("a call of `patch`");
        }
        if call.callee == Callee::ResolveName {
            lines.insert("a call of `resolve_name`");
        }
        let its = call.place.line..=call.last;
        let beside = |pragma: &&Pragma| pragma.verb == "loads" && its.contains(&pragma.place.line);
        if facts.pragmas.iter().find(beside).is_some() {
            lines.insert("a call beside a declaration of loads");
        }
    }
}

/// Returns the lines of what linking reads of each file of `codebase`
/// beside its imports: whether it is a package's file, its kind, its
/// strings and declarations, its lists of lazy modules and, of a package's
/// file, its definitions.
fn files(codebase: &Codebase<'_>, lines: &mut BTreeSet<&'static str>) {
    for file in &codebase.files {
        let name = file.path.rsplit('/').next().unwrap_or(file.path);
        let package = name == "__init__.py";
        lines.insert(if package {
            "a package's file"
        } else {
            "a module"
        });
        lines.insert(match file.kind {
            Kind::Source => "a source file",
            Kind::Test => "a test file",
        });
        strings(file.path, file.facts, lines);
        calls(file.facts, lines);
        for list in &file.facts.lazy_modules {
            lines.insert(match list.change {
                Change::Sets => "a list of lazy modules set",
                Change::Extends => "a list of lazy modules extended",
                Change::Removes => "a list of lazy modules removed from",
                Change::Deletes => "a list of lazy modules deleted",
            });
            if list.extent == Extent::Partial {
                lines.insert("a list of lazy modules set in part");
            }
        }
        for definition in file.facts.definitions.iter().filter(|_| package) {
            lines.insert(match definition.defined {
                Defined::Class => "a package's file defines a class",
                Defined::Function => "a package's file defines a function",
                Defined::Assignment => "a package's file assigns a name",
            });
            if definition.name == "__path__" && definition.defined == Defined::Assignment {
                lines.insert("a package's file assigns `__path__`");
            }
            if definition.name == "__getattr__" {
                lines.insert("a package's file defines `__getattr__`");
            }
            if definition.within.is_some() {
                lines.insert("a package's file defines a name in a body or a guard");
            }
        }
    }
}

/// Returns the lines of how the roots of `codebase` were found, and of its
/// lazy mode.
fn found(codebase: &Codebase<'_>, lines: &mut BTreeSet<&'static str>) {
    lines.insert(match codebase.lazy {
        LazyMode::Normal => "the lazy mode normal",
        LazyMode::All => "the lazy mode all",
    });
    let projects = match codebase.found {
        Found::Given(_) => {
            lines.insert("roots given");
            return;
        }
        Found::Projects(projects) => projects,
    };
    for (_, rooted) in projects {
        match rooted {
            Rooted::Stated { more, dropped, .. } => {
                lines.insert("a project rooted at the roots that it states");
                if !more.is_empty() {
                    lines.insert("a project rooted at several roots that it states");
                }
                if !dropped.is_empty() {
                    lines.insert("a project rooted at the roots that it states, some dropped");
                }
            }
            Rooted::Inferred { dropped, .. } => {
                lines.insert(if dropped.is_empty() {
                    "a project rooted at the root inferred"
                } else {
                    "a project rooted at the root inferred, each stated dropped"
                });
            }
            Rooted::PassedOver { why, .. } => {
                lines.insert(match why {
                    Why::NotRead => "a project passed over, its file of a form not read",
                    Why::Invalid => "a project passed over, its file invalid",
                });
            }
        }
    }
}

/// Returns the line of an edge's mechanism, where its mechanism has one:
/// by its `label`, of `certainty`, keeping `line`.
fn by_mechanism(
    label: &str,
    certainty: Certainty,
    line: Option<NonZeroU32>,
) -> Option<&'static str> {
    Some(match label {
        ordy_graph::PARENT_PACKAGE if line.is_none() => {
            "an edge to a parent package that no statement gives"
        }
        ordy_graph::PARENT_PACKAGE => "an edge to a parent package",
        ordy_graph::CONFTEST => "an edge to a conftest",
        ordy_graph::BASEDIR if certainty == Certainty::Certain => "an edge through a basedir",
        ordy_graph::BASEDIR => "an edge through a basedir, possible",
        ordy_graph::STRING => "an edge by a string",
        ordy_graph::DISCOVERY => "an edge by discovery",
        ordy_graph::DECLARED => "an edge by a declaration",
        ordy_graph::PROGRAM => "an edge by a child program",
        _ => return None,
    })
}

/// Returns the lines of what linking gives: each edge's manner and its
/// mechanism, what a statement names outside the codebase, what each
/// dotted name gives and the names that several files bear. Linking gives
/// every edge but those of pytest's loading with its statement's line, so
/// an edge with no line is a line of an edge to a parent package alone;
/// and a frozen graph lists only the names that give something, so a name
/// that gives nothing is no line.
fn given(builder: &Builder, graph: &Graph<'_, Head>, lines: &mut BTreeSet<&'static str>) {
    for file in graph.files() {
        for edge in graph.edges_from(file) {
            let label = graph.label(edge.mechanism).unwrap_or_default();
            lines.extend(by_mechanism(label, edge.certainty, graph.line(edge)));
            lines.insert(match (edge.certainty, edge.loads) {
                (Certainty::Certain, Loads::AtImport) => "an edge certain at import",
                (Certainty::Certain, Loads::Later) => "an edge certain later",
                (Certainty::Certain, Loads::ForTypes) => "an edge certain for types",
                (Certainty::Possible, Loads::AtImport) => "an edge possible at import",
                (Certainty::Possible, Loads::Later) => "an edge possible later",
                (Certainty::Possible, Loads::ForTypes) => "an edge possible for types",
            });
        }
    }
    let statements = builder.statements();
    let declarations = builder.declarations();
    if !declarations.missing.is_empty() {
        lines.insert("a declared name that names nothing");
    }
    if !declarations.other.is_empty() {
        lines.insert("a declaration of another verb");
    }
    if !builder.unresolved_calls().is_empty() {
        lines.insert("an unresolved call");
    }
    for (counted, line) in [
        (statements.external, "an edge into an external package"),
        (statements.missing, "a missing import"),
        (
            statements.standard_library,
            "a statement that names the standard library",
        ),
    ] {
        if counted > 0 {
            lines.insert(line);
        }
    }
    for edge in graph.files().flat_map(|file| graph.externals_from(file)) {
        lines.extend(match edge.means {
            Means::Statement => None,
            Means::Declaration => Some("an edge into an external package by a declaration"),
            Means::Call => Some("an edge into an external package by a call"),
        });
    }
    for file in graph.files() {
        for missing in graph.missing_from(file) {
            let fails = graph.missing_fails(missing).unwrap_or_default();
            if fails.caught {
                lines.insert("a missing import caught");
            }
            if fails.in_a_module {
                lines.insert("a missing import looked up in a module");
            }
            if fails.installed {
                lines.insert("a missing import installed");
            }
            if fails.certainty == Certainty::Possible {
                lines.insert("a missing import at an ignored path");
            }
        }
    }
    for (_, gives) in graph.given() {
        lines.insert(match gives {
            Given::File(_) => "a name that gives one file",
            Given::Several(_) => "a name that gives several files",
            Given::Package => "a name that gives a package with no file",
            Given::Nothing => continue,
        });
    }
    for borne in builder.borne().values() {
        lines.insert(match borne.way {
            Way::NamespacePackage => "a name that a namespace package's files bear",
            Way::SeveralProjects => "a name that several projects' files bear",
        });
    }
}

/// Returns the lines of the census that linking `codebase` into `builder`,
/// frozen as `graph`, reaches.
pub(crate) fn census(
    codebase: &Codebase<'_>,
    builder: &Builder,
    graph: &Graph<'_, Head>,
) -> BTreeSet<&'static str> {
    let mut lines = BTreeSet::new();
    files(codebase, &mut lines);
    imports(codebase, &mut lines);
    found(codebase, &mut lines);
    given(builder, graph, &mut lines);
    lines
}
