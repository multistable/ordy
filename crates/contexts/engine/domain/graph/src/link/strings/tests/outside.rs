// SPDX-License-Identifier: MIT OR Apache-2.0
//! The external packages that a file's calls and declarations name, by hand: by the name of each call that loads a module, by none of a call that only looks one up or lists them, nor by a text that no call takes, nor by one that Python refuses for what follows its `:`, which names no file either; by the closed parts of an open value and of a name that is no identifier; the package that a namespace package lacks a part of; none through a basedir that decides; and a declaration's, certain (2.70, 2.71, 2.74, 2.82 and 2.85 of `docs/spec/graph.md`).

use std::num::NonZeroU32;

use facts::{Body, Callee, Enclosure, Facts, Within};

use super::called::{call, possible};
use super::{FILES, built, built_of, edges_of, known, literal, nothing, open, pragma};
use crate::Certainty::{Certain, Possible};
use crate::{Graph, Head, Loads, Means};

/// An edge into an external package as these tests read it: the package's
/// name, its hop word, its means and the line that it keeps, 0 for none.
type Out = (String, Loads, Means, u32);

/// Returns the edges into external packages that go from the file at `path`
/// in the codebase of `paths` and of `app.py`, `path` saying `says` and
/// every other file nothing.
fn outside(paths: &[&str], path: &str, says: &Facts) -> Vec<Out> {
    let empty = nothing();
    let app = if path == "app.py" { says } else { &empty };
    let snapshot = built_of(paths, app, &[(path, says)]).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let file = graph.file(path).unwrap();
    graph
        .externals_from(file)
        .map(|edge| {
            let package = graph.external_name(edge.package).unwrap().to_owned();
            let line = graph.external_line(edge).map_or(0, NonZeroU32::get);
            (package, edge.loads, edge.means, line)
        })
        .collect()
}

/// Returns the edge into `package` at import, by a call on `line`.
fn by_a_call(package: &str, line: u32) -> Out {
    (package.to_owned(), Loads::AtImport, Means::Call, line)
}

/// A call that loads a module by a name whose first part the codebase does not hold gives a possible edge into the external package of that part, and a call that only looks a module up or lists modules, a program and a text that no call takes give none.
///
/// Scenario: beside `pkg/__init__.py`, `app.py` calls on line 2 `import_module("httpx")`, on line 3 `__import__("yaml.reader")`, on line 4 `importorskip("numpy")`, on line 5 `resolve_name("rich.table:Table")`, on line 6 `patch("requests.get")` and on line 7 `import_module("pkg")`; on line 8 `find_spec("ujson")`, on line 9 `iter_modules` and on line 10 `walk_packages` of `attrs.`; it runs on line 11 a program that loads `click`; and it holds on line 12 the text `flask.app`.
///
/// Expected behavior:
/// - by a call, at import and each on its line, an edge goes into `httpx`, `numpy`, `requests`, `rich` and `yaml`, each named by the first part of its name;
/// - none goes into `pkg`, `ujson`, `attrs`, `click` or `flask`.
#[test]
fn a_call_that_loads_a_module_gives_an_edge_into_the_package_that_its_name_names() {
    let mut app = nothing();
    let of = |callee, written: &str, name: &str, line| {
        call(callee, written, None, known(&[name]), (line, line))
    };
    app.calls = vec![
        of(Callee::ImportModule, "import_module", "httpx", 2),
        of(Callee::Import, "__import__", "yaml.reader", 3),
        of(Callee::ImportOrSkip, "importorskip", "numpy", 4),
        of(Callee::ResolveName, "resolve_name", "rich.table:Table", 5),
        of(Callee::Patch, "patch", "requests.get", 6),
        of(Callee::ImportModule, "import_module", "pkg", 7),
        of(Callee::FindSpec, "find_spec", "ujson", 8),
        of(Callee::IterModules, "iter_modules", "attrs.", 9),
        of(Callee::WalkPackages, "walk_packages", "attrs.", 10),
        of(Callee::Program, "sys.executable", "click", 11),
    ];
    app.strings = vec![literal("flask.app", 12, None)];

    let out = outside(&["pkg/__init__.py"], "app.py", &app);

    let expected = [
        ("httpx", 2),
        ("numpy", 4),
        ("requests", 6),
        ("rich", 5),
        ("yaml", 3),
    ];
    assert_eq!(out, expected.map(|(name, line)| by_a_call(name, line)));
}

/// A text whose part after its `:` is neither empty nor a dotted name, given to `resolve_name` or as `patch`'s target less its last part, gives no edge, to a file or into an external package, and leaves its call with nothing to work out, since Python refuses it and imports nothing.
///
/// Scenario: `app.py` calls `resolve_name` on line 2 of `https://api.example.com/v1/x`, on line 3 of `localhost:8000/a.b`, on line 4 of `redis://cache.local:6379/0`, on line 5 of `pkg.models:8000/x`, whose part before the `:` is a file's name, and on line 6 of `pkg.models:a:b`; `patch` on line 7 of `C:\\work\\cfg.ini` and on line 8 of `https://example.com/u`; then `resolve_name` on line 9 of `pkg.models:`, on line 10 of `httpx:class`, and `patch` on line 11 of `rich:Table.x-y`.
///
/// Expected behavior:
/// - no edge comes from lines 2 to 8, and no call is unresolved;
/// - from line 9, whose part after the `:` is empty, an edge goes to `pkg/models.py`, and one to its package;
/// - from line 10, where a keyword is a name of an object, an edge goes into `httpx`, and from line 11, whose last part `patch` cuts off, one into `rich`.
#[test]
fn a_text_that_is_no_name_after_its_colon_names_nothing_as_python_refuses_it() {
    let texts = [
        (Callee::ResolveName, "https://api.example.com/v1/x"),
        (Callee::ResolveName, "localhost:8000/a.b"),
        (Callee::ResolveName, "redis://cache.local:6379/0"),
        (Callee::ResolveName, "pkg.models:8000/x"),
        (Callee::ResolveName, "pkg.models:a:b"),
        (Callee::Patch, "C:\\work\\cfg.ini"),
        (Callee::Patch, "https://example.com/u"),
        (Callee::ResolveName, "pkg.models:"),
        (Callee::ResolveName, "httpx:class"),
        (Callee::Patch, "rich:Table.x-y"),
    ];
    let mut app = nothing();
    let calls = (2..).zip(texts);
    app.calls = calls
        .map(|(line, (callee, text))| call(callee, "f", None, known(&[text]), (line, line)))
        .collect();

    let edges = edges_of(&app, &[], "app.py");
    let packages = outside(&FILES, "app.py", &app);
    let found = built(&app, &[]).unresolved_calls();

    let to = |file| possible(file, "string", 9);
    assert_eq!(edges, [to("pkg/__init__.py"), to("pkg/models.py")]);
    assert_eq!(packages, [by_a_call("httpx", 10), by_a_call("rich", 11)]);
    assert_eq!(found, []);
}

/// A call whose name is not whole gives the package that its closed parts name, and none where they name none.
///
/// Scenario: beside `pkg/__init__.py`, `app.py` calls `import_module` on line 2 of an open value that starts with `httpx.plugins.`, on line 3 of one that starts with `rich.`, on line 4 of one that starts with `req`, on line 5 of any string, on line 6 of `yaml.0001-x`, whose last part is no identifier, on line 7 of `0002-y.attrs`, whose first part is none, and on line 8 of `.sub`.
///
/// Expected behavior:
/// - by a call, an edge goes into `httpx`, `rich` and `yaml`, each on its line;
/// - none goes into `req`, which a longer name may start with, into `0002-y` or into `sub`.
#[test]
fn a_call_of_a_name_that_is_not_whole_gives_the_package_that_its_closed_parts_name() {
    let mut app = nothing();
    let values = [
        open("httpx.plugins."),
        open("rich."),
        open("req"),
        open(""),
        known(&["yaml.0001-x"]),
        known(&["0002-y.attrs"]),
        known(&[".sub"]),
    ];
    let calls = (2..).zip(values).map(|(line, value)| {
        let callee = Callee::ImportModule;
        call(callee, "import_module", None, value, (line, line))
    });
    app.calls = calls.collect();

    let out = outside(&["pkg/__init__.py"], "app.py", &app);

    let expected = [("httpx", 2), ("rich", 3), ("yaml", 6)];
    assert_eq!(out, expected.map(|(name, line)| by_a_call(name, line)));
}

/// Two calls of one package's names at one hop word give one edge, of the least line, and a call at another hop word gives another.
///
/// Scenario: `app.py` calls `import_module` of `httpx` on line 9, of `httpx.client` on line 4 and of `httpx` on line 6 in a function's body, and holds the text `httpx.client` on line 2.
///
/// Expected behavior:
/// - by a call, two edges go into `httpx`: at import, on line 4, the lesser of the two calls there and not the text's line; and later, on line 6.
#[test]
fn the_calls_of_one_package_at_one_hop_word_give_one_edge_of_the_least_line() {
    let mut app = nothing();
    app.enclosures = vec![Enclosure {
        within: Within::Body(Body::Function {
            name: "load".to_owned(),
        }),
        inside: None,
    }];
    let of = |name: &str, line| {
        let callee = Callee::ImportModule;
        call(callee, "import_module", None, known(&[name]), (line, line))
    };
    let mut later = of("httpx", 6);
    later.within = Some(0);
    app.calls = vec![of("httpx", 9), of("httpx.client", 4), later];
    app.strings = vec![literal("httpx.client", 2, None)];

    let out = outside(&["pkg/__init__.py"], "app.py", &app);

    let later = ("httpx".to_owned(), Loads::Later, Means::Call, 6);
    assert_eq!(out, [by_a_call("httpx", 4), later]);
}

/// A call names an external package as an import statement of its name does: by the dotted name down to the part that a namespace package lacks, a package of the standard library as any other, and none where a regular package lacks the part.
///
/// Scenario: beside `spread/inner/a.py`, whose folders hold no `__init__.py`, and the package `pkg`, `app.py` calls `import_module` on line 2 of `spread.inner.gone.x`, on line 3 of `json.decoder` and on line 4 of `pkg.gone`.
///
/// Expected behavior:
/// - by a call, an edge goes into `json` and into `spread.inner.gone`, and none into `pkg.gone`.
#[test]
fn a_call_names_an_external_package_as_an_import_statement_of_its_name_does() {
    let mut app = nothing();
    let names = ["spread.inner.gone.x", "json.decoder", "pkg.gone"];
    let calls = (2..).zip(names).map(|(line, name)| {
        let callee = Callee::ImportModule;
        call(callee, "import_module", None, known(&[name]), (line, line))
    });
    app.calls = calls.collect();

    let out = outside(&["pkg/__init__.py", "spread/inner/a.py"], "app.py", &app);

    let expected = [("json", 3), ("spread.inner.gone", 2)];
    assert_eq!(out, expected.map(|(name, line)| by_a_call(name, line)));
}

/// A name that a test's basedir decides names no external package, by a call or by a declaration.
///
/// Scenario: `tests`, with no `__init__.py`, holds `helpers.py` and `test_a.py`, which calls `import_module` on line 2 of `helpers.gone` and on line 3 of `httpx`, and holds on line 4 `# ordy: loads(helpers.lost, rich)`.
///
/// Expected behavior:
/// - by a call an edge goes into `httpx`, and by a declaration one into `rich`; none goes into `helpers`.
#[test]
fn a_name_that_a_basedir_decides_names_no_external_package() {
    let mut test = nothing();
    let of = |name: &str, line| {
        let callee = Callee::ImportModule;
        call(callee, "import_module", None, known(&[name]), (line, line))
    };
    test.calls = vec![of("helpers.gone", 2), of("httpx", 3)];
    test.pragmas = vec![pragma("ordy", "loads", &["helpers.lost", "rich"], 4)];
    test.pragmas_within = vec![None];

    let paths = ["tests/helpers.py", "tests/test_a.py"];
    let out = outside(&paths, "tests/test_a.py", &test);

    let declared = ("rich".to_owned(), Loads::AtImport, Means::Declaration, 4);
    assert_eq!(out, [by_a_call("httpx", 3), declared]);
}

/// A declaration of loads gives a certain edge into the external package of a name whose first part the codebase does not hold, beside the possible one of the call that it stands by.
///
/// Scenario: in a function's body on line 7, `app.py` calls `import_module("httpx")` and declares `# ordy: loads(httpx, yaml.reader, pkg.gone, 1x)`; and on line 9, at the top level, another tool declares `loads(rich)`.
///
/// Expected behavior:
/// - by a declaration, certain, later and on line 7, an edge goes into `httpx` and into `yaml`;
/// - the edge into `httpx` by the call stands beside it, possible;
/// - none goes into `pkg.gone`, which the package `pkg` lacks, into `1x`, which is no name, or into `rich`.
#[test]
fn a_declaration_gives_a_certain_edge_into_the_package_that_it_names() {
    let mut app = nothing();
    app.enclosures = vec![Enclosure {
        within: Within::Body(Body::Function {
            name: "load".to_owned(),
        }),
        inside: None,
    }];
    let (callee, value) = (Callee::ImportModule, known(&["httpx"]));
    let mut loading = call(callee, "import_module", None, value, (7, 7));
    loading.within = Some(0);
    app.calls = vec![loading];
    let names = ["httpx", "yaml.reader", "pkg.gone", "1x"];
    app.pragmas = vec![
        pragma("ordy", "loads", &names, 7),
        pragma("other", "loads", &["rich"], 9),
    ];
    app.pragmas_within = vec![Some(0), None];

    let out = outside(&["pkg/__init__.py"], "app.py", &app);

    let later = |package: &str, means| (package.to_owned(), Loads::Later, means, 7);
    let expected = [
        later("httpx", Means::Declaration),
        later("httpx", Means::Call),
        later("yaml", Means::Declaration),
    ];
    assert_eq!(out, expected);
    let sure = expected.map(|(_, _, means, _)| means.certainty());
    assert_eq!(sure, [Certain, Possible, Certain]);
}
