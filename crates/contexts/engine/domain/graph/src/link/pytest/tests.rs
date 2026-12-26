// SPDX-License-Identifier: MIT OR Apache-2.0
//! What pytest loads for a file, by hand: for a test module or a conftest, each conftest whose folder holds it, every package above a test module, the packages on the way of pytest's import of a conftest, and how those edges meet the edges of the file's statements (2.63 to 2.67 of `docs/spec/graph.md`).

use std::num::NonZeroU32;

use facts::{ContentId, Extractor, Facts, Header, Import, Imported, ParseStatus, Place};

use crate::{Certainty, Codebase, Found, Graph, Head, LazyMode, Loads, Snapshot, TOP};
use crate::{Written, link};

/// An edge as these tests read it: the path that it goes to, its label,
/// and the line that it keeps, 0 for none.
type Read<'bytes> = (&'bytes str, &'bytes str, u32);

/// Returns the facts of a file whose statements are `imports`, each
/// `import` of the module named, standing at the top level on the line
/// given.
fn holding(imports: &[(&str, u32)]) -> Facts {
    let imports = imports.iter().map(|(module, line)| Import {
        imported: Imported::Module {
            module: (*module).to_owned(),
            alias: None,
        },
        place: Place {
            line: NonZeroU32::new(*line).unwrap(),
            column: NonZeroU32::MIN,
        },
        within: None,
        lazy: false,
        used_while_loading: None,
    });
    Facts {
        header: Header {
            extractor: Extractor::new(1),
            content: ContentId::of(b""),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        enclosures: Vec::new(),
        definitions: Vec::new(),
        imports: imports.collect(),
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
        named_guards: Vec::new(),
    }
}

/// Returns the snapshot of the codebase of `files`, each a path and its
/// facts, in the order given, under the top as its one root, each file of
/// the kind that its path gives.
fn linked(files: &[(&str, &Facts)]) -> Snapshot {
    let found = Found::Given(vec![TOP.to_owned()]);
    let codebase = Codebase {
        files: files
            .iter()
            .map(|(path, facts)| Written {
                path,
                kind: crate::kind(path),
                facts,
            })
            .collect(),
        found: &found,
        lazy: LazyMode::Normal,
    };
    link(&codebase).unwrap().freeze().unwrap()
}

/// Returns the snapshot of the codebase of the files at `paths`, none of
/// which holds a statement.
fn of_paths(paths: &[&str]) -> Snapshot {
    let nothing = holding(&[]);
    let files: Vec<(&str, &Facts)> = paths.iter().map(|path| (*path, &nothing)).collect();
    linked(&files)
}

/// Returns the edges that go from the file at `path` in `graph`, each as
/// these tests read one, by the path that it goes to and then its label;
/// and whether each is certain and at import.
fn read<'bytes>(graph: &Graph<'bytes, Head>, path: &str) -> (Vec<Read<'bytes>>, bool) {
    let file = graph.file(path).unwrap();
    let edges: Vec<_> = graph.edges_from(file).collect();
    let sure = edges
        .iter()
        .all(|edge| edge.certainty == Certainty::Certain && edge.loads == Loads::AtImport);
    let mut read: Vec<Read<'bytes>> = edges
        .iter()
        .map(|edge| {
            let to = graph.path(edge.to).unwrap();
            let label = graph.label(edge.mechanism).unwrap();
            (to, label, graph.line(*edge).map_or(0, NonZeroU32::get))
        })
        .collect();
    read.sort_unstable();
    (read, sure)
}

/// The files of a codebase whose tests stand under a folder `tests` with
/// no `__init__.py`, two conftests deep, beside a package and a folder
/// that holds a file whose name only opens with `conftest`.
const SCOPED: [&str; 10] = [
    "app/__init__.py",
    "app/core.py",
    "tests/conftest.py",
    "tests/other.py",
    "tests/unit/conftest.py",
    "tests/unit/test_core.py",
    "tests/unit/data/__init__.py",
    "tests/unit/data/rows.py",
    "lib/conftest_utils.py",
    "lib/x.py",
];

/// A conftest has an edge from each test module and each other conftest beneath its folder, at any depth, and from no other file.
///
/// Scenario: the codebase of `SCOPED` is linked, then the same with a `conftest.py` at the top, every file holding no statement; the edges that go from each file are read.
///
/// Expected behavior:
/// - with no conftest at the top, `tests/unit/conftest.py` has an edge to `tests/conftest.py` alone, and `tests/unit/test_core.py` one to `tests/conftest.py` and one to `tests/unit/conftest.py`;
/// - the helper `tests/other.py`, the package's file and the module of `tests/unit/data`, `tests/conftest.py`, the files of `app`, and `lib/x.py`, beside a file whose name only opens with `conftest`, have none;
/// - each edge is by `conftest`, certain, at import, and keeps no line;
/// - with a conftest at the top, the two conftests of `tests` and the test module have an edge to it besides the edges above, every other file still has none, and the top's conftest has none.
#[test]
fn a_conftest_has_an_edge_from_each_test_module_and_conftest_beneath_its_folder() {
    let without = of_paths(&SCOPED);
    let mut paths = SCOPED.to_vec();
    paths.push("conftest.py");
    let with = of_paths(&paths);

    let graph: Graph<'_, Head> = Graph::of(&without);
    let outer = ("tests/conftest.py", "conftest", 0);
    let inner = ("tests/unit/conftest.py", "conftest", 0);
    let loaded: [(&str, Vec<Read<'_>>); 3] = [
        ("tests/conftest.py", vec![]),
        ("tests/unit/conftest.py", vec![outer]),
        ("tests/unit/test_core.py", vec![outer, inner]),
    ];
    let other = [
        "app/__init__.py",
        "app/core.py",
        "tests/other.py",
        "tests/unit/data/__init__.py",
        "tests/unit/data/rows.py",
        "lib/conftest_utils.py",
        "lib/x.py",
    ];
    for (path, edges) in &loaded {
        assert_eq!(read(&graph, path), (edges.clone(), true), "{path}");
    }
    for path in other {
        assert_eq!(read(&graph, path), (vec![], true), "{path}");
    }
    let graph: Graph<'_, Head> = Graph::of(&with);
    let top = ("conftest.py", "conftest", 0);
    for (path, edges) in &loaded {
        let mut edges = edges.clone();
        edges.insert(0, top);
        assert_eq!(read(&graph, path), (edges, true), "{path}");
    }
    for path in other {
        assert_eq!(read(&graph, path), (vec![], true), "{path}");
    }
    assert_eq!(read(&graph, "conftest.py"), (vec![], true));
}

/// A helper beneath a conftest's folder that a test module of another folder imports gives that module no edge to the conftest, which pytest loads only for the tests beneath its folder.
///
/// Scenario: `tests/api/conftest.py`, a helper `tests/api/helpers.py` and a test module `tests/api/test_orders.py` stand in one folder; `tests/jobs/test_runs.py` holds `import tests.api.helpers` on its first line; no other file holds a statement. The edges that go from each file are read.
///
/// Expected behavior:
/// - `tests/api/helpers.py` has none;
/// - `tests/jobs/test_runs.py` has its edge to the helper, by `import statement` on line 1, and none to `tests/api/conftest.py`;
/// - `tests/api/test_orders.py` has its edge to `tests/api/conftest.py`.
#[test]
fn a_helper_beneath_a_conftest_s_folder_gives_a_test_of_another_folder_no_edge_to_it() {
    let (nothing, importing) = (holding(&[]), holding(&[("tests.api.helpers", 1)]));
    let snapshot = linked(&[
        ("tests/api/conftest.py", &nothing),
        ("tests/api/helpers.py", &nothing),
        ("tests/api/test_orders.py", &nothing),
        ("tests/jobs/test_runs.py", &importing),
    ]);

    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    assert_eq!(read(&graph, "tests/api/helpers.py"), (vec![], true));
    assert_eq!(
        read(&graph, "tests/jobs/test_runs.py"),
        (vec![("tests/api/helpers.py", "import statement", 1)], true)
    );
    assert_eq!(
        read(&graph, "tests/api/test_orders.py"),
        (vec![("tests/api/conftest.py", "conftest", 0)], true)
    );
}

/// The paths of the codebase of the test of the packages that pytest
/// imports.
const PACKAGED: [&str; 23] = [
    "pkg/__init__.py",
    "pkg/tests/__init__.py",
    "pkg/tests/conftest.py",
    "pkg/tests/unit/__init__.py",
    "pkg/tests/unit/test_a.py",
    "pkg/tests/unit/a_test.py",
    "pkg/tests/unit/helpers.py",
    "deep/__init__.py",
    "deep/a/b/test_g.py",
    "top/__init__.py",
    "top/gap/inner/__init__.py",
    "top/gap/inner/conftest.py",
    "top/gap/inner/test_b.py",
    "my-app/__init__.py",
    "my-app/tests/__init__.py",
    "my-app/tests/conftest.py",
    "my-app/tests/test_c.py",
    "api-sdk/tests/__init__.py",
    "api-sdk/tests/attributes/test_f.py",
    "class/__init__.py",
    "class/test_d.py",
    "__init__.py",
    "test_e.py",
];

/// A test module has an edge to the `__init__.py` of every folder above it that holds one, whatever stands between and whatever the folder's name, the top's apart; a conftest, to those of the packages on the way of the name by which pytest imports it; a helper, to none.
///
/// Scenario: a codebase holds a package `pkg` whose folder `tests` and its folder `unit` are packages too, with a test module of each of the two shapes, a helper and a conftest; a folder `deep` whose `__init__.py` stands two folders above a test module, the two between holding none; a test module and a conftest in a package `inner` under a folder `gap` that holds none, under a package `top`; a test module and a conftest in a package `tests` under a package `my-app`, whose name is no identifier; a test module in a folder `attributes` that holds no `__init__.py`, under a package `tests` under a folder `api-sdk` that holds none either; a test module in a package `class`, a keyword; and a test module and an `__init__.py` in the top. No file holds a statement; the edges that go from each file are read.
///
/// Expected behavior:
/// - `pkg/tests/unit/test_a.py` and `pkg/tests/unit/a_test.py` each have an edge by `parent package` to the `__init__.py` of `pkg/tests/unit`, `pkg/tests` and `pkg`, beside an edge to the conftest of `pkg/tests`; that conftest has one to the `__init__.py` of `pkg/tests` and of `pkg`; the helper `pkg/tests/unit/helpers.py` has none;
/// - `deep/a/b/test_g.py` has one to `deep/__init__.py`, across the two folders between;
/// - `top/gap/inner/test_b.py` has one to the `__init__.py` of `top/gap/inner` and of `top`, across `gap`, and the conftest beside it to that of `top/gap/inner` alone, which pytest imports as `inner.conftest`;
/// - `my-app/tests/test_c.py` has one to the `__init__.py` of `my-app/tests` and of `my-app`, and the conftest beside it to that of `my-app/tests` alone;
/// - `api-sdk/tests/attributes/test_f.py` has one to `api-sdk/tests/__init__.py`;
/// - `class/test_d.py` has one to `class/__init__.py`, and none to the top's;
/// - `test_e.py`, in the top, has none, though an `__init__.py` stands there;
/// - each edge is certain, at import, and keeps no line.
#[test]
fn a_test_module_loads_every_package_above_it_and_a_conftest_those_of_its_name() {
    let snapshot = of_paths(&PACKAGED);

    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let package = |path| (path, "parent package", 0);
    let conftest = |path| (path, "conftest", 0);
    let unit = vec![
        package("pkg/__init__.py"),
        package("pkg/tests/__init__.py"),
        conftest("pkg/tests/conftest.py"),
        package("pkg/tests/unit/__init__.py"),
    ];
    let expected: [(&str, Vec<Read<'_>>); 13] = [
        ("pkg/tests/unit/test_a.py", unit.clone()),
        ("pkg/tests/unit/a_test.py", unit),
        (
            "pkg/tests/conftest.py",
            vec![package("pkg/__init__.py"), package("pkg/tests/__init__.py")],
        ),
        ("pkg/tests/unit/helpers.py", vec![]),
        ("deep/a/b/test_g.py", vec![package("deep/__init__.py")]),
        (
            "top/gap/inner/test_b.py",
            vec![
                package("top/__init__.py"),
                package("top/gap/inner/__init__.py"),
                conftest("top/gap/inner/conftest.py"),
            ],
        ),
        (
            "top/gap/inner/conftest.py",
            vec![package("top/gap/inner/__init__.py")],
        ),
        (
            "my-app/tests/test_c.py",
            vec![
                package("my-app/__init__.py"),
                package("my-app/tests/__init__.py"),
                conftest("my-app/tests/conftest.py"),
            ],
        ),
        (
            "my-app/tests/conftest.py",
            vec![package("my-app/tests/__init__.py")],
        ),
        (
            "api-sdk/tests/attributes/test_f.py",
            vec![package("api-sdk/tests/__init__.py")],
        ),
        ("class/test_d.py", vec![package("class/__init__.py")]),
        ("test_e.py", vec![]),
        ("__init__.py", vec![]),
    ];
    for (path, edges) in expected {
        assert_eq!(read(&graph, path), (edges, true), "{path}");
    }
}

/// An edge of pytest's loading that a statement of its file gives too is one edge, and keeps that statement's line.
///
/// Scenario: in a package `pkg`, `pkg/test_a.py` holds `import pkg.helpers` on its third line, which loads `pkg` on the way, and `pkg/test_b.py` holds no statement.
///
/// Expected behavior:
/// - `pkg/test_a.py` has one edge to `pkg/__init__.py`, by `parent package`, certain and at import, which keeps the line 3, beside its edge to `pkg/helpers.py` by `import statement` on that line;
/// - `pkg/test_b.py` has one edge to `pkg/__init__.py`, by `parent package`, certain and at import, which keeps no line.
#[test]
fn an_edge_that_a_statement_gives_too_keeps_the_statement_s_line() {
    let (nothing, importing) = (holding(&[]), holding(&[("pkg.helpers", 3)]));
    let snapshot = linked(&[
        ("pkg/__init__.py", &nothing),
        ("pkg/helpers.py", &nothing),
        ("pkg/test_a.py", &importing),
        ("pkg/test_b.py", &nothing),
    ]);

    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    assert_eq!(
        read(&graph, "pkg/test_a.py"),
        (
            vec![
                ("pkg/__init__.py", "parent package", 3),
                ("pkg/helpers.py", "import statement", 3),
            ],
            true
        )
    );
    assert_eq!(
        read(&graph, "pkg/test_b.py"),
        (vec![("pkg/__init__.py", "parent package", 0)], true)
    );
}

/// The edges of pytest's loading are the same whatever order the files are given in, and a path given twice is read once.
///
/// Scenario: the codebase of `SCOPED`, with a conftest at the top and a test module in the package `app`, is linked with its files in their order, then reversed with `tests/unit/test_core.py` given twice.
///
/// Expected behavior:
/// - the two freeze to the same bytes;
/// - the test module in `app` has its edge to `app/__init__.py` and to the top's conftest.
#[test]
fn the_edges_of_pytest_s_loading_are_the_same_in_any_order_of_the_files() {
    let mut paths = SCOPED.to_vec();
    paths.extend(["conftest.py", "app/test_core.py"]);
    let ordered = of_paths(&paths);
    paths.reverse();
    paths.push("tests/unit/test_core.py");
    let reversed = of_paths(&paths);

    assert_eq!(ordered.as_bytes(), reversed.as_bytes());
    let graph: Graph<'_, Head> = Graph::of(&ordered);
    assert_eq!(
        read(&graph, "app/test_core.py"),
        (
            vec![
                ("app/__init__.py", "parent package", 0),
                ("conftest.py", "conftest", 0),
            ],
            true
        )
    );
}
