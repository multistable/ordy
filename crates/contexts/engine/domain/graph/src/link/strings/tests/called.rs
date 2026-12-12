// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a file's calls that name modules load, by hand: a call that lists the modules of a package, one that imports a module whose name is of one part, the module of `patch`'s target and of `resolve_name`'s name, an open value, a relative name of `__import__`, a name that is no identifier; and the calls whose names a file does not work out (2.83 to 2.86 of `docs/spec/graph.md`).

use std::num::NonZeroU32;

use facts::{Anchor, Call, Callee, Defined, Definition, Facts, Import, Imported, Origin, Values};

use super::{
    Owned, at, built, built_of, edge, edges_in, edges_of, known, nothing, open, pragma, read,
};
use crate::{Certainty, Graph, Head, Loads, UnresolvedCall};

/// Returns the call of the file at `file`, on `line`, of `called`, that
/// loads a module whose name its file does not work out.
fn unresolved(file: &str, line: u32, called: &str) -> UnresolvedCall {
    UnresolvedCall {
        file: file.to_owned(),
        line: NonZeroU32::new(line).unwrap(),
        called: called.to_owned(),
    }
}

/// Returns a possible edge at import by `label` to `to`, on `line`.
fn possible(to: &str, label: &str, line: u32) -> Owned {
    edge(to, label, Certainty::Possible, Loads::AtImport, line)
}

/// Returns a call of `callee`, written `written`, at the top level from
/// the first of `lines` to the last, of `value` after `start`.
fn call(
    callee: Callee,
    written: &str,
    start: Option<Anchor>,
    value: Values,
    lines: (u32, u32),
) -> Call {
    Call {
        callee,
        called: Some(written.to_owned()),
        start,
        value,
        place: at(lines.0),
        last: NonZeroU32::new(lines.1).unwrap(),
        within: None,
    }
}

/// A call that lists the modules of a package gives a possible edge, by `discovery`, to the package and to every file under it, from its prefix or from the anchor that its path gives.
///
/// Scenario: `app.py` imports `pkg.plugins` as `plugins` and calls on line 3 `walk_packages(plugins.__path__)`, read as the import's anchor followed by `.`, and on line 4 `iter_modules(path, "pkg.models.")`, beside the files of `FILES`; the edges from `app.py` are read.
///
/// Expected behavior:
/// - from line 3: an edge by `discovery` to `pkg/plugins/__init__.py` and to each of the three files under it, and to `pkg/__init__.py` on the way;
/// - from line 4: an edge by `discovery` to `pkg/models.py`, the module that the prefix names, under which no file stands;
/// - beside the edges of the import statement on line 1.
#[test]
fn a_listing_call_gives_edges_to_every_file_under_the_package_that_its_names_start_with() {
    let mut app = nothing();
    app.imports = vec![Import {
        imported: Imported::Module {
            module: "pkg.plugins".to_owned(),
            alias: Some("plugins".to_owned()),
        },
        place: at(1),
        within: None,
        lazy: false,
        used_while_loading: None,
    }];
    app.calls = vec![
        call(
            Callee::WalkPackages,
            "pkgutil.walk_packages",
            Some(Anchor::Imported(0)),
            known(&["."]),
            (3, 3),
        ),
        call(
            Callee::IterModules,
            "pkgutil.iter_modules",
            None,
            known(&["pkg.models."]),
            (4, 4),
        ),
    ];

    let edges = edges_of(&app, &[], "app.py");

    let discovered: Vec<&Owned> = edges.iter().filter(|edge| edge.1 == "discovery").collect();
    assert_eq!(
        discovered,
        [
            &possible("pkg/__init__.py", "discovery", 3),
            &possible("pkg/models.py", "discovery", 4),
            &possible("pkg/plugins/__init__.py", "discovery", 3),
            &possible("pkg/plugins/a.py", "discovery", 3),
            &possible("pkg/plugins/deep/__init__.py", "discovery", 3),
            &possible("pkg/plugins/deep/b.py", "discovery", 3),
        ]
    );
}

/// A call that imports a module gives a possible edge by `string` to the file of each name that its value may be, a name of one part among them; `patch` to the module of its target, and `resolve_name` to the module before its `:`; an open value to every file under the package that its start names.
///
/// Scenario: `app.py` calls on line 2 `import_module("other")`, on line 3 `patch("pkg.models.Thing")`, on line 4 `resolve_name("pkg.plugins.a:run")` and on line 5 `import_module` of an open value starting with `pkg.plugins.deep.`; the edges from `app.py` are read.
///
/// Expected behavior:
/// - by `string`, possible and at import: to `other.py` from line 2; to `pkg/models.py` and `pkg/__init__.py` from line 3; to `pkg/plugins/a.py` and `pkg/plugins/__init__.py` from line 4; to `pkg/plugins/deep/__init__.py` and `pkg/plugins/deep/b.py` from line 5;
/// - no other edge.
#[test]
fn an_importing_call_gives_edges_to_the_files_that_its_names_give() {
    let mut app = nothing();
    app.calls = vec![
        call(
            Callee::ImportModule,
            "import_module",
            None,
            known(&["other"]),
            (2, 2),
        ),
        call(
            Callee::Patch,
            "patch",
            None,
            known(&["pkg.models.Thing"]),
            (3, 3),
        ),
        call(
            Callee::ResolveName,
            "resolve_name",
            None,
            known(&["pkg.plugins.a:run"]),
            (4, 4),
        ),
        call(
            Callee::ImportModule,
            "import_module",
            None,
            open("pkg.plugins.deep."),
            (5, 5),
        ),
    ];

    let edges = edges_of(&app, &[], "app.py");

    let mut expected = vec![
        possible("other.py", "string", 2),
        possible("pkg/__init__.py", "string", 3),
        possible("pkg/models.py", "string", 3),
        possible("pkg/plugins/__init__.py", "string", 4),
        possible("pkg/plugins/a.py", "string", 4),
        possible("pkg/plugins/deep/__init__.py", "string", 5),
        possible("pkg/plugins/deep/b.py", "string", 5),
    ];
    expected.sort_unstable();
    assert_eq!(edges, expected);
}

/// `patch` of a target with a `:` gives an edge to the module before the `:`, as `pkgutil.resolve_name` reads `patch`'s target less its last part.
///
/// Scenario: `app.py` calls on line 2 `patch("pkg.models:Thing.attribute")` and on line 3 `patch("pkg.plugins:run")`; the edges from `app.py` are read.
///
/// Expected behavior:
/// - by `string`, possible and at import: to `pkg/models.py` and `pkg/__init__.py` from line 2, and to `pkg/__init__.py` alone from line 3, whose target less its last part is `pkg`;
/// - neither call is unresolved.
#[test]
fn a_patch_of_a_target_with_a_colon_gives_an_edge_to_the_module_before_it() {
    let mut app = nothing();
    app.calls = vec![
        call(
            Callee::Patch,
            "patch",
            None,
            known(&["pkg.models:Thing.attribute"]),
            (2, 2),
        ),
        call(
            Callee::Patch,
            "patch",
            None,
            known(&["pkg.plugins:run"]),
            (3, 3),
        ),
    ];

    let edges = edges_of(&app, &[], "app.py");
    let found = built(&app, &[]).unresolved_calls();

    assert_eq!(
        edges,
        [
            possible("pkg/__init__.py", "string", 2),
            possible("pkg/models.py", "string", 2),
        ]
    );
    assert_eq!(found, []);
}

/// A name that a call imports by the import system, one of whose parts is no identifier, gives an edge to the file that bears each such part exactly, and the call is unresolved where no file or folder does; `resolve_name`, which reads only identifiers, is unresolved given one.
///
/// Scenario: beside the files of `FILES`, `pkg/0001-x.py`, `0002_top.py` and `pkg/my-dir/c.py` stand; `app.py` calls on line 2 `import_module("pkg.0001-x")`, on line 3 `__import__("0002_top")`, on line 4 `import_module("pkg.my-dir.c")`, on line 5 `import_module("pkg.no-file")`, on line 6 `import_module("pkg.models.0003")`, below a module, and on line 7 `resolve_name("pkg.0001-x")`.
///
/// Expected behavior:
/// - by `string`, possible and at import: to `pkg/__init__.py` and `pkg/0001-x.py` from line 2, `0002_top.py` from line 3, `pkg/my-dir/c.py` from line 4, and `pkg/models.py` from line 6, on the way;
/// - the calls of lines 5, 6 and 7 are unresolved, and the others are not.
#[test]
fn a_name_that_is_no_identifier_gives_an_edge_to_the_file_that_bears_it_exactly() {
    let paths: Vec<&str> = FILES_AND.iter().copied().chain(super::FILES).collect();
    let mut app = nothing();
    app.calls = vec![
        call(
            Callee::ImportModule,
            "import_module",
            None,
            known(&["pkg.0001-x"]),
            (2, 2),
        ),
        call(
            Callee::Import,
            "__import__",
            None,
            known(&["0002_top"]),
            (3, 3),
        ),
        call(
            Callee::ImportModule,
            "import_module",
            None,
            known(&["pkg.my-dir.c"]),
            (4, 4),
        ),
        call(
            Callee::ImportModule,
            "import_module",
            None,
            known(&["pkg.no-file"]),
            (5, 5),
        ),
        call(
            Callee::ImportModule,
            "import_module",
            None,
            known(&["pkg.models.0003"]),
            (6, 6),
        ),
        call(
            Callee::ResolveName,
            "resolve_name",
            None,
            known(&["pkg.0001-x"]),
            (7, 7),
        ),
    ];

    let edges = edges_in(&paths, &app, &[], "app.py");
    let found = built_of(&paths, &app, &[]).unresolved_calls();

    let mut expected = vec![
        possible("0002_top.py", "string", 3),
        possible("pkg/0001-x.py", "string", 2),
        possible("pkg/__init__.py", "string", 2),
        possible("pkg/models.py", "string", 6),
        possible("pkg/my-dir/c.py", "string", 4),
    ];
    expected.sort_unstable();
    assert_eq!(edges, expected);
    assert_eq!(
        found,
        [
            unresolved("app.py", 5, "import_module"),
            unresolved("app.py", 6, "import_module"),
            unresolved("app.py", 7, "resolve_name"),
        ]
    );
}

/// The files that stand beside those of `FILES` in the case of names that
/// are no identifiers.
const FILES_AND: [&str; 3] = ["pkg/0001-x.py", "0002_top.py", "pkg/my-dir/c.py"];

/// A call that loads a module whose name linking does not work out is unresolved, unless a declaration of loads stands on a line that it is written on: one whose value gives a name that is not read, or whose anchor gives no name; `iter_modules` imports nothing, and a value after an anchor that gives a dotted start, or with a dotted start of its own, is worked out.
///
/// Scenario: `app.py`, a module at the top, calls `importlib.import_module` of any string on line 2; `walk_packages` of any string on line 3; `iter_modules` of any string on line 4; `find_spec` of an open value starting with `plug` on line 5; `import_module` of `.sub`, relative, on line 6; `import_module` of any string from line 7 to line 9, with `# ordy: loads(pkg.a)` on line 8; `import_module` of any string after `__name__` and a dot on line 10; `import_module` of an open value starting with `pkg.` on line 11; `import_module` of any string after `__name__` alone on line 12; `import_module` of `x` after `__package__`, which a module at the top has empty, on line 13; and `import_module` of `pkg.0001_initial`, whose last part starts with a digit, on line 14. Its graph is linked beside the files of `FILES`.
///
/// Expected behavior:
/// - the calls of lines 2, 3, 5, 6, 12, 13 and 14 are unresolved, each by its file, its line and what is called, in order;
/// - the others are not.
#[test]
fn a_call_whose_name_is_not_worked_out_is_unresolved_unless_a_declaration_says_what_it_loads() {
    let any = || open("");
    let import = |start: Option<Anchor>, value: Values, line: u32| {
        call(
            Callee::ImportModule,
            "import_module",
            start,
            value,
            (line, line),
        )
    };
    let mut facts = nothing();
    facts.calls = vec![
        call(
            Callee::ImportModule,
            "importlib.import_module",
            None,
            any(),
            (2, 2),
        ),
        call(
            Callee::WalkPackages,
            "pkgutil.walk_packages",
            None,
            any(),
            (3, 3),
        ),
        call(
            Callee::IterModules,
            "pkgutil.iter_modules",
            None,
            any(),
            (4, 4),
        ),
        call(Callee::FindSpec, "find_spec", None, open("plug"), (5, 5)),
        import(None, known(&[".sub"]), 6),
        call(Callee::ImportModule, "import_module", None, any(), (7, 9)),
        import(Some(Anchor::Module), open("."), 10),
        import(None, open("pkg."), 11),
        import(Some(Anchor::Module), any(), 12),
        import(Some(Anchor::Package), known(&["x"]), 13),
        import(None, known(&["pkg.0001_initial"]), 14),
    ];
    facts.pragmas = vec![pragma("ordy", "loads", &["pkg.a"], 8)];

    let found = built(&facts, &[]).unresolved_calls();

    assert_eq!(
        found,
        [
            unresolved("app.py", 2, "importlib.import_module"),
            unresolved("app.py", 3, "pkgutil.walk_packages"),
            unresolved("app.py", 5, "find_spec"),
            unresolved("app.py", 6, "import_module"),
            unresolved("app.py", 12, "import_module"),
            unresolved("app.py", 13, "import_module"),
            unresolved("app.py", 14, "import_module"),
        ]
    );
}

/// `__import__`'s relative name is read from its file's package at the level of its dots, as a `from` statement's is: it gives the edges that the name read so gives, and is unresolved where the level leaves no part of the package; another callee's relative name stays unresolved; and a dot after an anchor is read after the anchor's name.
///
/// Scenario: `pkg/plugins/a.py`, of the package `pkg.plugins`, calls `__import__` of `..models` on line 2, of any string after `.deep.` on line 3, as given the name `deep`, a list of names and level 1, and of `...` on line 4; and `import_module` of `.deep` on line 5; and `pkg/models.py` calls `__import__` of any string after `__package__` and a dot on line 2, as given `__package__` and a list of names. Their graph is linked beside the other files of `FILES`.
///
/// Expected behavior:
/// - by `string`, possible: to `pkg/models.py` from line 2, and to `pkg/plugins/deep/__init__.py` and `pkg/plugins/deep/b.py` from line 3; `pkg/__init__.py` and `pkg/plugins/__init__.py` are on the file's own way, and no edge goes to them;
/// - from `pkg/models.py`, by `string`, possible, on line 2: to each file under `pkg` but its own `pkg/__init__.py`, which is on its own way, and itself;
/// - the calls of lines 4 and 5 are unresolved.
#[test]
fn a_relative_name_of_import_is_read_from_the_file_s_package() {
    let import = |start: Option<Anchor>, value: Values, line: u32| {
        call(Callee::Import, "__import__", start, value, (line, line))
    };
    let mut plugin = nothing();
    plugin.calls = vec![
        import(None, known(&["..models"]), 2),
        import(None, open(".deep."), 3),
        import(None, known(&["..."]), 4),
        call(
            Callee::ImportModule,
            "import_module",
            None,
            known(&[".deep"]),
            (5, 5),
        ),
    ];
    let mut models = nothing();
    models.calls = vec![import(Some(Anchor::Package), open("."), 2)];

    let builder = built(
        &nothing(),
        &[("pkg/plugins/a.py", &plugin), ("pkg/models.py", &models)],
    );
    let found = builder.unresolved_calls();
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let strings: Vec<_> = read(&graph, "pkg/plugins/a.py")
        .into_iter()
        .filter(|edge| edge.1 == "string")
        .map(|edge| (edge.0, edge.2, edge.3, edge.4))
        .collect();
    let of_models: Vec<_> = read(&graph, "pkg/models.py")
        .into_iter()
        .filter(|edge| edge.1 == "string")
        .map(|edge| (edge.0, edge.2, edge.4))
        .collect();
    assert_eq!(
        strings,
        [
            ("pkg/models.py", Certainty::Possible, Loads::AtImport, 2),
            (
                "pkg/plugins/deep/__init__.py",
                Certainty::Possible,
                Loads::AtImport,
                3
            ),
            (
                "pkg/plugins/deep/b.py",
                Certainty::Possible,
                Loads::AtImport,
                3
            ),
        ]
    );
    assert_eq!(
        of_models,
        [
            ("pkg/plugins/__init__.py", Certainty::Possible, 2),
            ("pkg/plugins/a.py", Certainty::Possible, 2),
            ("pkg/plugins/deep/__init__.py", Certainty::Possible, 2),
            ("pkg/plugins/deep/b.py", Certainty::Possible, 2),
        ]
    );
    assert_eq!(
        found,
        [
            unresolved("pkg/plugins/a.py", 4, "__import__"),
            unresolved("pkg/plugins/a.py", 5, "import_module"),
        ]
    );
}

/// A call by a name alone that every import binding it imports from a module of the codebase whose file defines the name itself, by a `def` or a `class` at its top, names the codebase's own function and loads nothing by its name: it is not unresolved and asks for nothing. The library's function stays the library's, and so does one that its module only re-exports or binds otherwise too. `CPython` 3.15.2 runs the function that the module defines.
///
/// Scenario: `pkg/models.py` defines `resolve_name` and `patch` by a `def` at its top, and `pkg/plugins/a.py` binds `patch` by an assignment. `app.py` imports `resolve_name` from `pkg.models` and calls it on line 3 given any string; imports `patch` from `pkg.plugins.a` and calls it on line 4; and imports `import_module` from `importlib` and calls it on line 5, each given any string. Its graph is linked beside the files of `FILES`.
///
/// Expected behavior:
/// - the calls of lines 4 and 5 are unresolved;
/// - the call of line 3 is not.
#[test]
fn a_call_of_the_codebase_s_own_function_named_as_the_library_s_loads_nothing() {
    let import = |module: &str, name: &str, line: u32| Import {
        imported: Imported::Name {
            origin: Origin::Absolute {
                module: module.to_owned(),
            },
            name: name.to_owned(),
            alias: None,
        },
        place: at(line),
        within: None,
        lazy: false,
        used_while_loading: None,
    };
    let definition = |name: &str, defined: Defined| Definition {
        defined,
        name: name.to_owned(),
        place: at(1),
        within: None,
    };
    let mut models = nothing();
    models.definitions = vec![
        definition("patch", Defined::Function),
        definition("resolve_name", Defined::Function),
    ];
    let mut plugin: Facts = nothing();
    plugin.definitions = vec![definition("patch", Defined::Assignment)];
    let mut app = nothing();
    app.imports = vec![
        import("pkg.models", "resolve_name", 1),
        import("pkg.plugins.a", "patch", 1),
        import("importlib", "import_module", 2),
    ];
    app.calls = vec![
        call(Callee::ResolveName, "resolve_name", None, open(""), (3, 3)),
        call(Callee::Patch, "patch", None, open(""), (4, 4)),
        call(
            Callee::ImportModule,
            "import_module",
            None,
            open(""),
            (5, 5),
        ),
    ];

    let found = built(
        &app,
        &[("pkg/models.py", &models), ("pkg/plugins/a.py", &plugin)],
    )
    .unresolved_calls();

    assert_eq!(
        found,
        [
            unresolved("app.py", 4, "patch"),
            unresolved("app.py", 5, "import_module"),
        ]
    );
}
