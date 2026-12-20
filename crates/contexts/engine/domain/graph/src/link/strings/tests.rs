// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a file's strings and declarations load, by hand: a literal, a folded string's known values after each anchor, the start of an open value, a declaration of loads and one of another verb, and the hop word and line of each (2.69 to 2.76 of `docs/spec/graph.md`); `basedirs.rs`, what a test's strings and declarations load through pytest's basedirs (2.82); `names.rs`, the names that two more anchors give and the files beneath one package of two whose names share a start; `called.rs`, what a file's calls that name modules load, and the calls whose names it does not work out (2.83 to 2.86); `programs.rs`, what the programs that a file runs load (2.87, 2.88).

use std::num::NonZeroU32;

use facts::{
    Anchor, Body, ContentId, Enclosure, Extractor, Facts, Folded, Guard, Header, Import, Imported,
    Literal, ParseStatus, Place, Pragma, Values, Within,
};

use crate::{Builder, Certainty, Codebase, DeclaredLoad, Found, Graph, Head, LazyMode, Loads, TOP};
use crate::{Written, link};

mod basedirs;
mod called;
mod names;
mod programs;

/// An edge as these tests read it: the path that it goes to, its label,
/// its certainty, its hop word and the line that it keeps, 0 for none.
type Read<'bytes> = (&'bytes str, &'bytes str, Certainty, Loads, u32);

/// An edge as [`Read`] reads it, owning its path and its label.
type Owned = (String, String, Certainty, Loads, u32);

/// Returns the place at the start of `line`.
fn at(line: u32) -> Place {
    Place {
        line: NonZeroU32::new(line).unwrap(),
        column: NonZeroU32::MIN,
    }
}

/// Returns the facts of a file that says nothing.
fn nothing() -> Facts {
    Facts {
        header: Header {
            extractor: Extractor::new(1),
            content: ContentId::of(b""),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        enclosures: Vec::new(),
        definitions: Vec::new(),
        imports: Vec::new(),
        lazy_modules: Vec::new(),
        all: Vec::new(),
        strings: Vec::new(),
        chains: Vec::new(),
        fixtures: Vec::new(),
        requests: Vec::new(),
        pytest_plugins: Vec::new(),
        pragmas: Vec::new(),
        folded: Vec::new(),
        catching: Vec::new(),
        installs: false,
        main_guards: Vec::new(),
        calls: Vec::new(),
        pragmas_within: Vec::new(),
    }
}

/// Returns a string literal of `text` on `line`, in the enclosure `within`.
fn literal(text: &str, line: u32, within: Option<u32>) -> Literal {
    Literal {
        text: text.to_owned(),
        place: at(line),
        within,
    }
}

/// Returns a folded string at the top level on `line`, after `start`.
fn folded(start: Option<Anchor>, value: Values, line: u32) -> Folded {
    Folded {
        start,
        value,
        place: at(line),
        within: None,
    }
}

/// Returns the known strings `strings`.
fn known(strings: &[&str]) -> Values {
    Values::Known(strings.iter().map(|string| (*string).to_owned()).collect())
}

/// Returns the open value that starts with `prefix`.
fn open(prefix: &str) -> Values {
    Values::Open {
        prefix: prefix.to_owned(),
        suffix: String::new(),
    }
}

/// Returns a directive of `tool` and `verb` with `arguments`, on `line`.
fn pragma(tool: &str, verb: &str, arguments: &[&str], line: u32) -> Pragma {
    Pragma {
        tool: tool.to_owned(),
        verb: verb.to_owned(),
        arguments: arguments.iter().map(|one| (*one).to_owned()).collect(),
        place: at(line),
    }
}

/// The files of a package `pkg` with a package of plugins and a module of
/// models, beside a module `other` that nothing names.
const FILES: [&str; 7] = [
    "pkg/__init__.py",
    "pkg/models.py",
    "pkg/plugins/__init__.py",
    "pkg/plugins/a.py",
    "pkg/plugins/deep/__init__.py",
    "pkg/plugins/deep/b.py",
    "other.py",
];

/// Returns the content of the codebase of `FILES` and of `app.py`, under
/// the top as its one root, each file of `FILES` saying what `says` gives
/// it and nothing otherwise, and `app.py` saying `app`.
fn built(app: &Facts, says: &[(&str, &Facts)]) -> Builder {
    built_of(&FILES, app, says)
}

/// Returns the content of the codebase of `paths` and of `app.py`, as
/// [`built`] gives that of `FILES`.
fn built_of(paths: &[&str], app: &Facts, says: &[(&str, &Facts)]) -> Builder {
    built_under(&[TOP], paths, app, says)
}

/// Returns the content of the codebase of `paths` and of `app.py` under
/// the roots `roots`, as [`built_of`] gives it under the top.
fn built_under(roots: &[&str], paths: &[&str], app: &Facts, says: &[(&str, &Facts)]) -> Builder {
    let empty = nothing();
    let found = Found::Given(roots.iter().map(|root| (*root).to_owned()).collect());
    let facts_of = |path: &str| {
        says.iter()
            .find(|(at, _)| *at == path)
            .map_or(&empty, |it| it.1)
    };
    let mut files: Vec<Written<'_>> = paths
        .iter()
        .map(|path| Written {
            path,
            kind: crate::kind(path),
            facts: facts_of(path),
        })
        .collect();
    files.push(Written {
        path: "app.py",
        kind: crate::kind("app.py"),
        facts: app,
    });
    let codebase = Codebase {
        files,
        found: &found,
        lazy: LazyMode::Normal,
    };
    link(&codebase).unwrap()
}

/// Returns the edges that go from the file at `path` in `graph`, each as
/// these tests read one, in order.
fn read<'bytes>(graph: &Graph<'bytes, Head>, path: &str) -> Vec<Read<'bytes>> {
    let file = graph.file(path).unwrap();
    let mut read: Vec<Read<'bytes>> = graph
        .edges_from(file)
        .map(|edge| {
            let to = graph.path(edge.to).unwrap();
            let label = graph.label(edge.mechanism).unwrap();
            let line = graph.line(edge).map_or(0, NonZeroU32::get);
            (to, label, edge.certainty, edge.loads, line)
        })
        .collect();
    read.sort_unstable();
    read
}

/// Returns the edges from `path` of the graph of `app` and `says`.
fn edges_of(app: &Facts, says: &[(&str, &Facts)], path: &str) -> Vec<Owned> {
    edges_in(&FILES, app, says, path)
}

/// Returns the edges from `path` of the graph of `paths`, as [`edges_of`]
/// gives them of `FILES`.
fn edges_in(paths: &[&str], app: &Facts, says: &[(&str, &Facts)], path: &str) -> Vec<Owned> {
    let snapshot = built_of(paths, app, says).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let read = read(&graph, path);
    let owned = |(to, label, certainty, loads, line): Read<'_>| {
        (to.to_owned(), label.to_owned(), certainty, loads, line)
    };
    read.into_iter().map(owned).collect()
}

/// Returns an edge as `edges_of` reads it.
fn edge(to: &str, label: &str, certainty: Certainty, loads: Loads, line: u32) -> Owned {
    (to.to_owned(), label.to_owned(), certainty, loads, line)
}

/// A string literal gives a possible edge, by `string`, to the file that its name gives and to each package on the way, and none where its first part gives nothing.
///
/// Scenario: `app.py` holds the literals `pkg.plugins.a.Thing` on line 3, `os.path` on line 4 and `pkg.missing.x` on line 5, at its top level, beside the files of `FILES`; the edges from `app.py` are read.
///
/// Expected behavior:
/// - the edges are exactly three, each by `string`, possible and at import: to `pkg/plugins/a.py`, the deepest file that the first name gives, and to `pkg/plugins/__init__.py` on line 3, and to `pkg/__init__.py` on line 3, the least of the two lines whose names load it on the way;
/// - `os.path`, whose first part the codebase does not hold, gives none, and nothing goes to `other.py`.
#[test]
fn a_literal_gives_possible_edges_to_the_file_that_its_name_gives_and_the_packages_on_the_way() {
    let mut app = nothing();
    app.strings = vec![
        literal("pkg.plugins.a.Thing", 3, None),
        literal("os.path", 4, None),
        literal("pkg.missing.x", 5, None),
    ];

    let edges = edges_of(&app, &[], "app.py");

    let possible = |to| edge(to, "string", Certainty::Possible, Loads::AtImport, 3);
    let expected = [
        possible("pkg/__init__.py"),
        possible("pkg/plugins/__init__.py"),
        possible("pkg/plugins/a.py"),
    ];
    assert_eq!(edges, expected);
}

/// A string's edges have the hop word of where it stands: later in a function's body or in a main guard, and for types only under an `if TYPE_CHECKING:`.
///
/// Scenario: `app.py` holds `pkg.models` on line 6 in a function's body, `pkg.plugins.a` on line 8 under an `if TYPE_CHECKING:` and `pkg.plugins.deep.b` on line 10 in a main guard; the edges from `app.py` are read.
///
/// Expected behavior:
/// - `pkg/models.py` and `pkg/__init__.py` have an edge later on line 6;
/// - `pkg/plugins/a.py`, `pkg/plugins/__init__.py` and `pkg/__init__.py` have an edge for types only on line 8;
/// - `pkg/plugins/deep/b.py`, `pkg/plugins/deep/__init__.py` and `pkg/plugins/__init__.py` have an edge later on line 10, and `pkg/__init__.py` none more, since its edge later keeps line 6;
/// - each is by `string` and possible.
#[test]
fn a_string_s_edges_have_the_hop_word_of_where_it_stands() {
    let mut app = nothing();
    app.enclosures = vec![
        Enclosure {
            within: Within::Body(Body::Function {
                name: "f".to_owned(),
            }),
            inside: None,
        },
        Enclosure {
            within: Within::Guard(Guard::TypeChecking),
            inside: None,
        },
        Enclosure {
            within: Within::Guard(Guard::If),
            inside: None,
        },
    ];
    app.main_guards = vec![2];
    app.strings = vec![
        literal("pkg.models", 6, Some(0)),
        literal("pkg.plugins.a", 8, Some(1)),
        literal("pkg.plugins.deep.b", 10, Some(2)),
    ];

    let edges = edges_of(&app, &[], "app.py");

    let (later, types) = (Loads::Later, Loads::ForTypes);
    let possible = |to, loads, line| edge(to, "string", Certainty::Possible, loads, line);
    let expected = [
        possible("pkg/__init__.py", later, 6),
        possible("pkg/__init__.py", types, 8),
        possible("pkg/models.py", later, 6),
        possible("pkg/plugins/__init__.py", later, 10),
        possible("pkg/plugins/__init__.py", types, 8),
        possible("pkg/plugins/a.py", types, 8),
        possible("pkg/plugins/deep/__init__.py", later, 10),
        possible("pkg/plugins/deep/b.py", later, 10),
    ];
    assert_eq!(edges, expected);
}

/// A folded string's known values are read after the name that its anchor gives, and a string gives no edge to its own file or to a package on the way to that file's own module name.
///
/// Scenario: `pkg/plugins/__init__.py` holds, on line 2, a folded string after `__name__` whose values are `.a`, `.deep.b` and the empty text, and on line 3 one after `__package__` whose value is `.a`; `pkg/models.py` holds the literals `pkg.models` and `pkg.plugins.a` on line 4; `app.py` imports `pkg.plugins` as `plugins` and `pkg.models`, and holds on line 5 a folded string after `plugins.__name__` whose value is `.deep`, and on line 6 one after the name that `import pkg.models` binds, `pkg`, whose value is `.plugins.a`; the edges of each are read.
///
/// Expected behavior:
/// - from `pkg/plugins/__init__.py`: possible edges by `string` at import on line 2 to `pkg/plugins/a.py`, `pkg/plugins/deep/__init__.py` and `pkg/plugins/deep/b.py`, and none to itself or to `pkg/__init__.py`;
/// - from `pkg/models.py`: edges to `pkg/plugins/a.py` and `pkg/plugins/__init__.py` on line 4, and none to itself or to `pkg/__init__.py`;
/// - from `app.py`: its two statements' edges by `import statement` and `parent package`, certain on line 1, and edges by `string` to `pkg/plugins/deep/__init__.py`, `pkg/plugins/__init__.py` and `pkg/__init__.py` on line 5, and to `pkg/plugins/a.py` on line 6.
#[test]
fn a_folded_string_is_read_after_its_anchor_and_names_nothing_of_its_own_file_s_way() {
    let mut plugins = nothing();
    plugins.folded = vec![
        folded(Some(Anchor::Module), known(&[".a", ".deep.b", ""]), 2),
        folded(Some(Anchor::Package), known(&[".a"]), 3),
    ];
    let mut models = nothing();
    models.strings = vec![
        literal("pkg.models", 4, None),
        literal("pkg.plugins.a", 4, None),
    ];
    let import = |module: &str, alias: Option<&str>| Import {
        imported: Imported::Module {
            module: module.to_owned(),
            alias: alias.map(str::to_owned),
        },
        place: at(1),
        within: None,
        lazy: false,
        used_while_loading: None,
    };
    let mut app = nothing();
    app.imports = vec![
        import("pkg.plugins", Some("plugins")),
        import("pkg.models", None),
    ];
    app.folded = vec![
        folded(Some(Anchor::Imported(0)), known(&[".deep"]), 5),
        folded(Some(Anchor::Imported(1)), known(&[".plugins.a"]), 6),
    ];
    let says = [
        ("pkg/plugins/__init__.py", &plugins),
        ("pkg/models.py", &models),
    ];

    let from_plugins = edges_of(&app, &says, "pkg/plugins/__init__.py");
    let from_models = edges_of(&app, &says, "pkg/models.py");
    let from_app = edges_of(&app, &says, "app.py");

    let string = |to, line| edge(to, "string", Certainty::Possible, Loads::AtImport, line);
    let certain = |to, label| edge(to, label, Certainty::Certain, Loads::AtImport, 1);
    let expected = [
        string("pkg/plugins/a.py", 2),
        string("pkg/plugins/deep/__init__.py", 2),
        string("pkg/plugins/deep/b.py", 2),
    ];
    assert_eq!(from_plugins, expected);
    let expected = [
        string("pkg/plugins/__init__.py", 4),
        string("pkg/plugins/a.py", 4),
    ];
    assert_eq!(from_models, expected);
    let expected = [
        certain("pkg/__init__.py", "parent package"),
        string("pkg/__init__.py", 5),
        certain("pkg/models.py", "import statement"),
        certain("pkg/plugins/__init__.py", "import statement"),
        string("pkg/plugins/__init__.py", 5),
        string("pkg/plugins/a.py", 6),
        string("pkg/plugins/deep/__init__.py", 5),
    ];
    assert_eq!(from_app, expected);
}

/// The start of an open folded string gives an edge to what its parts before the last dot name and, where they name a package, to every file under it.
///
/// Scenario: four codebases of `FILES`: `app.py` holds, on line 3, a folded string whose value is open and starts with `pkg.plugins.`; with `pkg.plu`; with `pkg.models.`; and `pkg/plugins/__init__.py` holds one after `__name__` whose value is open and starts with `.`; the edges of the file that holds it are read.
///
/// Expected behavior:
/// - with `pkg.plugins.`: edges to `pkg/__init__.py` and to the four files under `pkg/plugins`, its `__init__.py` and those of a package below it among them;
/// - with `pkg.plu`, whose last part may be longer: edges to the six files under `pkg`, `pkg/__init__.py` among them;
/// - with `pkg.models.`, which names a module: edges to `pkg/models.py` and `pkg/__init__.py` alone;
/// - after `__name__`: edges to the three other files under `pkg/plugins`, none to itself or to `pkg/__init__.py`;
/// - each by `string`, possible, at import and on line 3.
#[test]
fn an_open_start_gives_an_edge_to_every_file_under_the_package_that_it_names() {
    let of = |prefix: &str| {
        let mut app = nothing();
        app.folded = vec![folded(None, open(prefix), 3)];
        edges_of(&app, &[], "app.py")
    };
    let mut plugins = nothing();
    plugins.folded = vec![folded(Some(Anchor::Module), open("."), 3)];
    let anchored = edges_of(
        &nothing(),
        &[("pkg/plugins/__init__.py", &plugins)],
        "pkg/plugins/__init__.py",
    );

    let string = |to| edge(to, "string", Certainty::Possible, Loads::AtImport, 3);
    let under = [
        "pkg/plugins/__init__.py",
        "pkg/plugins/a.py",
        "pkg/plugins/deep/__init__.py",
        "pkg/plugins/deep/b.py",
    ];
    let mut expected = vec![string("pkg/__init__.py")];
    expected.extend(under.map(string));
    assert_eq!(of("pkg.plugins."), expected);
    let mut expected = vec![string("pkg/__init__.py"), string("pkg/models.py")];
    expected.extend(under.map(string));
    assert_eq!(of("pkg.plu"), expected);
    assert_eq!(
        of("pkg.models."),
        [string("pkg/__init__.py"), string("pkg/models.py")]
    );
    let others = [
        "pkg/plugins/a.py",
        "pkg/plugins/deep/__init__.py",
        "pkg/plugins/deep/b.py",
    ];
    assert_eq!(anchored, others.map(string));
}

/// A declaration of loads gives an edge by `declared` for each name that it lists, as sure as an import of it, and the builder keeps each name that names nothing and each declaration of another verb.
///
/// Scenario: `app.py` holds on line 7 `# ordy: loads(pkg.plugins.a, pkg.typo, requests, a..b)`, on line 8 another tool's `# other: loads(pkg.models)` and on line 9 `# ordy: load(pkg.models)`; the edges from `app.py` and what the builder keeps of its declarations are read.
///
/// Expected behavior:
/// - the edges are exactly three, each by `declared`, certain, at import and on line 7: to `pkg/plugins/a.py`, `pkg/plugins/__init__.py` and `pkg/__init__.py`;
/// - nothing goes to `pkg/models.py`: another tool's declaration and another verb give no edge;
/// - the missing names are `a..b`, which is no dotted name, and `pkg.typo`, which `pkg` lacks, each of `app.py` on line 7; `requests`, whose first part the codebase does not hold, names an external package and is none of them;
/// - the one declaration of another verb is `load`, of `app.py` on line 9.
#[test]
fn a_declaration_gives_certain_edges_and_its_names_that_name_nothing_are_kept() {
    let mut app = nothing();
    app.pragmas = vec![
        pragma(
            "ordy",
            "loads",
            &["pkg.plugins.a", "pkg.typo", "requests", "a..b"],
            7,
        ),
        pragma("other", "loads", &["pkg.models"], 8),
        pragma("ordy", "load", &["pkg.models"], 9),
    ];

    let builder = built(&app, &[]);
    let declarations = builder.declarations();
    let edges = edges_of(&app, &[], "app.py");

    let declared = |to| edge(to, "declared", Certainty::Certain, Loads::AtImport, 7);
    let expected = [
        declared("pkg/__init__.py"),
        declared("pkg/plugins/__init__.py"),
        declared("pkg/plugins/a.py"),
    ];
    assert_eq!(edges, expected);
    let on = |line, written: &str| DeclaredLoad {
        path: "app.py".to_owned(),
        line: NonZeroU32::new(line),
        written: written.to_owned(),
    };
    assert_eq!(declarations.missing, [on(7, "a..b"), on(7, "pkg.typo")]);
    assert_eq!(declarations.other, [on(9, "load")]);
}

/// A declaration's edges have the hop word of where it stands, read as a statement's is: later in a function's body or in a main guard, for types only under an `if TYPE_CHECKING:`, and at import at the top level and where the facts give it no place.
///
/// Scenario: `app.py` holds `# ordy: loads(pkg.models)` on line 6 in a function's body, `# ordy: loads(pkg.plugins.a)` on line 8 under an `if TYPE_CHECKING:`, `# ordy: loads(pkg.plugins.deep.b)` on line 10 in a main guard, `# ordy: loads(other)` on line 12 at the top level, and `# ordy: loads(pkg.models)` again on line 14, which the facts' places do not reach; the edges from `app.py` are read.
///
/// Expected behavior:
/// - `pkg/models.py` and `pkg/__init__.py` have an edge later on line 6, and one at import on line 14;
/// - `pkg/plugins/a.py`, `pkg/plugins/__init__.py` and `pkg/__init__.py` have an edge for types only on line 8;
/// - `pkg/plugins/deep/b.py`, `pkg/plugins/deep/__init__.py` and `pkg/plugins/__init__.py` have an edge later on line 10, and `pkg/__init__.py` none more, since its edge later keeps line 6;
/// - `other.py` has an edge at import on line 12;
/// - each is by `declared` and certain.
#[test]
fn a_declaration_s_edges_have_the_hop_word_of_where_it_stands() {
    let mut app = nothing();
    app.enclosures = vec![
        Enclosure {
            within: Within::Body(Body::Function {
                name: "f".to_owned(),
            }),
            inside: None,
        },
        Enclosure {
            within: Within::Guard(Guard::TypeChecking),
            inside: None,
        },
        Enclosure {
            within: Within::Guard(Guard::If),
            inside: None,
        },
    ];
    app.main_guards = vec![2];
    app.pragmas = vec![
        pragma("ordy", "loads", &["pkg.models"], 6),
        pragma("ordy", "loads", &["pkg.plugins.a"], 8),
        pragma("ordy", "loads", &["pkg.plugins.deep.b"], 10),
        pragma("ordy", "loads", &["other"], 12),
        pragma("ordy", "loads", &["pkg.models"], 14),
    ];
    app.pragmas_within = vec![Some(0), Some(1), Some(2), None];

    let edges = edges_of(&app, &[], "app.py");

    let (now, later, types) = (Loads::AtImport, Loads::Later, Loads::ForTypes);
    let declared = |to, loads, line| edge(to, "declared", Certainty::Certain, loads, line);
    let expected = [
        declared("other.py", now, 12),
        declared("pkg/__init__.py", now, 14),
        declared("pkg/__init__.py", later, 6),
        declared("pkg/__init__.py", types, 8),
        declared("pkg/models.py", now, 14),
        declared("pkg/models.py", later, 6),
        declared("pkg/plugins/__init__.py", later, 10),
        declared("pkg/plugins/__init__.py", types, 8),
        declared("pkg/plugins/a.py", types, 8),
        declared("pkg/plugins/deep/__init__.py", later, 10),
        declared("pkg/plugins/deep/b.py", later, 10),
    ];
    assert_eq!(edges, expected);
}

/// An edge by a declaration has the hop word that an import statement written on the same line has, wherever the two stand.
///
/// Scenario: `app.py` holds, on lines 1 to 5, an import statement of `m1` to `m5` and, on the same line, a declaration of loads of `d1` to `d5`, each pair standing in one place: a function's body, under an `if TYPE_CHECKING:`, in a main guard, in a class's body and at the top level; the edges from `app.py` are read.
///
/// Expected behavior:
/// - on each line, the edge to `mN.py` by `import statement` and the edge to `dN.py` by `declared` have one hop word;
/// - the hop words, line by line, are later, for types only, later, at import and at import.
#[test]
fn a_declaration_s_edge_has_the_hop_word_of_an_import_on_its_line() {
    let mut app = nothing();
    let enclosure = |within| Enclosure {
        within,
        inside: None,
    };
    app.enclosures = vec![
        enclosure(Within::Body(Body::Function {
            name: "f".to_owned(),
        })),
        enclosure(Within::Guard(Guard::TypeChecking)),
        enclosure(Within::Guard(Guard::If)),
        enclosure(Within::Body(Body::Class {
            name: "C".to_owned(),
        })),
    ];
    app.main_guards = vec![2];
    let places = [Some(0), Some(1), Some(2), Some(3), None];
    for (line, within) in (1..).zip(places) {
        app.imports.push(Import {
            imported: Imported::Module {
                module: format!("m{line}"),
                alias: None,
            },
            place: at(line),
            within,
            lazy: false,
            used_while_loading: None,
        });
        let declared = format!("d{line}");
        app.pragmas
            .push(pragma("ordy", "loads", &[declared.as_str()], line));
    }
    app.pragmas_within = places.to_vec();
    let paths: Vec<String> = (1..=5)
        .flat_map(|line| [format!("m{line}.py"), format!("d{line}.py")])
        .collect();
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();

    let edges = edges_in(&paths, &app, &[], "app.py");

    let hop = |label: &str, line| {
        let found = edges.iter().find(|edge| edge.1 == label && edge.4 == line);
        found.map(|edge| edge.3)
    };
    let imported: Vec<Option<Loads>> = (1..=5).map(|line| hop("import statement", line)).collect();
    let declared: Vec<Option<Loads>> = (1..=5).map(|line| hop("declared", line)).collect();
    let (now, later, types) = (Loads::AtImport, Loads::Later, Loads::ForTypes);
    assert_eq!(declared, imported);
    assert_eq!(
        declared,
        [Some(later), Some(types), Some(later), Some(now), Some(now)]
    );
}
