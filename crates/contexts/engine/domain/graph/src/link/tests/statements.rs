// SPDX-License-Identifier: MIT OR Apache-2.0
//! What each form of statement names: a file, the files on the way, an external package or a missing import, and what statements name outside the codebase counted by statement (2.18, 2.21 to 2.23 and 2.25 to 2.27 of `docs/spec/graph.md`), and no missing import or external package for a name with an empty part (2.27); `statements/fails.rs` how each missing import fails, `statements/declared.rs` one that the tree declares an extension module (2.90), `statements/basedirs.rs` what a statement names through the basedirs that pytest puts on Python's path, and `statements/deciding.rs` which basedir decides a name and what stands beside it (2.77 to 2.81).

use std::num::NonZeroU32;

use facts::{Body, Guard, Import, Place, Within};

use super::super::{IMPORT_STATEMENT, LazyMode, PARENT_PACKAGE, TOP};
use super::{Placed, from, linked, loaded, may, module, says, standing, star, sure};
use crate::{Certainty, Codebase, Graph, Head, Kind, Loads, Written, link};

mod basedirs;
mod deciding;
mod declared;
mod fails;

/// What a file keeps of the outside, of one sort: each by its name and
/// its hop word.
type Kept<'bytes> = Vec<(&'bytes str, Loads)>;

/// Returns what the file at `path` keeps of the outside in `graph`: its
/// edges into external packages, by their import root and hop word, and
/// its missing imports, by their name and hop word.
fn outside<'bytes>(graph: &Graph<'bytes, Head>, path: &str) -> (Kept<'bytes>, Kept<'bytes>) {
    let file = graph.file(path).unwrap();
    let external = graph
        .externals_from(file)
        .map(|edge| (graph.import_root(edge.package).unwrap(), edge.loads));
    let missing = graph
        .missing_from(file)
        .map(|import| (import.name, import.loads));
    (external.collect(), missing.collect())
}

/// Each import gives an edge to the file that it names and to each package on the way, an edge into an external package, or a missing import.
///
/// Scenario: under the top, `pkg/__init__.py`, `pkg/core.py`, `pkg/sub/__init__.py` and `pkg/sub/deep.py` say nothing, and `app.py` holds ten imports: `import pkg.sub.deep`; `from pkg import core`, in a function; `from pkg import helper`, a name that is no module; `import requests.adapters`; `from requests import get`, in the body of an `if TYPE_CHECKING:`; `import pkg.gone.more`; `from pkg.core import x`; `from . import x` and `from .a import *`, in a file with no package; and `import app`, its own file. The codebase is linked, frozen and opened.
///
/// Expected behavior:
/// - `app.py` has seven edges, each certain: to `pkg/__init__.py` by an import statement at import, which `from pkg import helper` names, and by a parent package at import, on the way of the missing import among others, and later; to `pkg/core.py` by an import statement at import and later; to `pkg/sub/__init__.py` by a parent package; and to `pkg/sub/deep.py` by an import statement;
/// - no edge goes from `app.py` to itself;
/// - it has two edges into the external package `requests`, at import and for types only;
/// - it has three missing imports, each at import: `.a`, `.x` and `pkg.gone.more`.
#[test]
fn each_import_gives_its_edges_an_edge_into_an_external_package_or_a_missing_import() {
    let function = Within::Body(Body::Function { name: "f".into() });
    let checking = Within::Guard(Guard::TypeChecking);
    let app = says(
        vec![
            module("pkg.sub.deep"),
            standing(from("pkg", "core"), &[function]),
            from("pkg", "helper"),
            module("requests.adapters"),
            standing(from("requests", "get"), &[checking]),
            module("pkg.gone.more"),
            from("pkg.core", "x"),
            from(".", "x"),
            star(".a"),
            module("app"),
        ],
        vec![],
    );
    let empty = || says(vec![], vec![]);
    let files = [
        ("app.py", app),
        ("pkg/__init__.py", empty()),
        ("pkg/core.py", empty()),
        ("pkg/sub/__init__.py", empty()),
        ("pkg/sub/deep.py", empty()),
    ];

    let snapshot = linked(&files, &["."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let edge = |to, loads, label| (to, Certainty::Certain, loads, label);
    let expected = [
        edge("pkg/__init__.py", Loads::AtImport, IMPORT_STATEMENT),
        edge("pkg/__init__.py", Loads::AtImport, PARENT_PACKAGE),
        edge("pkg/__init__.py", Loads::Later, PARENT_PACKAGE),
        edge("pkg/core.py", Loads::AtImport, IMPORT_STATEMENT),
        edge("pkg/core.py", Loads::Later, IMPORT_STATEMENT),
        edge("pkg/sub/__init__.py", Loads::AtImport, PARENT_PACKAGE),
        edge("pkg/sub/deep.py", Loads::AtImport, IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "app.py"), expected);
    let (external, missing) = outside(&graph, "app.py");
    let requests = [("requests", Loads::AtImport), ("requests", Loads::ForTypes)];
    assert_eq!(external, requests);
    let names = [".a", ".x", "pkg.gone.more"].map(|name| (name, Loads::AtImport));
    assert_eq!(missing, names);
}

/// A statement with a level is read from the package of its file, and one that names nothing writes a missing import kept as it is written.
///
/// Scenario: under the top, `pkg/__init__.py` and `pkg/core.py` say nothing. `pkg/sub/deep.py`, whose package is `pkg.sub`, holds `from . import deep`, its own file; `from .. import core`; `from ... import x`, whose level leaves no part of the package; `from .gone import x`; and `from ..core import *`. `pkg/sub/__init__.py`, whose package is `pkg.sub` too, holds `from . import deep` and `from .. import core`. The codebase is linked, frozen and opened.
///
/// Expected behavior:
/// - `pkg/sub/deep.py` loads `pkg/__init__.py` by a parent package; `pkg/core.py` by an import statement; and `pkg/sub/__init__.py` by a parent package alone, on the way of `pkg.sub.gone.x`, which names no file; and no edge goes to itself;
/// - its missing imports are `...x`, as it is written, and `pkg.sub.gone.x`, as it was looked up;
/// - `pkg/sub/__init__.py` loads `pkg/__init__.py` by a parent package, and `pkg/core.py` and `pkg/sub/deep.py` by an import statement, and has no missing import.
#[test]
fn a_statement_with_a_level_is_read_from_the_package_of_its_file() {
    let deep = says(
        vec![
            from(".", "deep"),
            from("..", "core"),
            from("...", "x"),
            from(".gone", "x"),
            star("..core"),
        ],
        vec![],
    );
    let sub = says(vec![from(".", "deep"), from("..", "core")], vec![]);
    let files = [
        ("pkg/__init__.py", says(vec![], vec![])),
        ("pkg/core.py", says(vec![], vec![])),
        ("pkg/sub/__init__.py", sub),
        ("pkg/sub/deep.py", deep),
    ];

    let snapshot = linked(&files, &["."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let edge = |to, label| (to, Certainty::Certain, Loads::AtImport, label);
    let expected = [
        edge("pkg/__init__.py", PARENT_PACKAGE),
        edge("pkg/core.py", IMPORT_STATEMENT),
        edge("pkg/sub/__init__.py", PARENT_PACKAGE),
    ];
    assert_eq!(loaded(&graph, "pkg/sub/deep.py"), expected);
    let (_, missing) = outside(&graph, "pkg/sub/deep.py");
    let names = ["...x", "pkg.sub.gone.x"].map(|name| (name, Loads::AtImport));
    assert_eq!(missing, names);
    let expected = [
        edge("pkg/__init__.py", PARENT_PACKAGE),
        edge("pkg/core.py", IMPORT_STATEMENT),
        edge("pkg/sub/deep.py", IMPORT_STATEMENT),
    ];
    assert_eq!(loaded(&graph, "pkg/sub/__init__.py"), expected);
    assert_eq!(outside(&graph, "pkg/sub/__init__.py").1, []);
}

/// A name with an empty part is written as no missing import and no external package, and its statement is read as any other.
///
/// Scenario: under the top, `pkg/__init__.py`, `pkg/core.py`, `pkg/sub/__init__.py` and `pkg/sub/deep.py` say nothing, and so does `ns/mod.py`, in a folder with no `__init__.py`. `app.py` holds what the grammar reads of six statements that it refuses, half typed, each name with an empty part: `import pkg.` on line 2, `import pkg..core` on line 3, `from pkg.sub..deep import n` on line 4, `from .sub..deep import *` on line 5, `import numpy.` on line 7 and `import ns..mod` on line 8, whose part after `ns` is lacking in a namespace package; on line 6, an import of the empty name, as no parser reads one; and `import pkg.core` on line 10 and `import pkg.gone` on line 12. The codebase is linked, frozen and opened.
///
/// Expected behavior:
/// - `app.py` loads, each certain and at import, `pkg/__init__.py` by a parent package on line 2, on the way of the first statement; `pkg/sub/__init__.py` by a parent package on line 4; and `pkg/core.py` by an import statement on line 10;
/// - it has one edge into an external package, `numpy`, which `import numpy.` names by its first part, and none into one that `import ns..mod` would name by its name down to its empty part;
/// - its one missing import is `pkg.gone`: no name with an empty part is written, the empty name among them.
#[test]
fn a_name_with_an_empty_part_is_written_as_no_missing_import_and_no_external_package() {
    let app = says(
        vec![
            at_line(module("pkg."), 2),
            at_line(module("pkg..core"), 3),
            at_line(from("pkg.sub..deep", "n"), 4),
            at_line(star(".sub..deep"), 5),
            at_line(module(""), 6),
            at_line(module("numpy."), 7),
            at_line(module("ns..mod"), 8),
            at_line(module("pkg.core"), 10),
            at_line(module("pkg.gone"), 12),
        ],
        vec![],
    );
    let empty = || says(vec![], vec![]);
    let files = [
        ("app.py", app),
        ("pkg/__init__.py", empty()),
        ("pkg/core.py", empty()),
        ("pkg/sub/__init__.py", empty()),
        ("pkg/sub/deep.py", empty()),
        ("ns/mod.py", empty()),
    ];

    let snapshot = linked(&files, &["."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let file = graph.file("app.py").unwrap();
    let mut lines: Vec<_> = graph
        .edges_from(file)
        .map(|edge| {
            (
                graph.path(edge.to).unwrap(),
                graph.line(edge).map(NonZeroU32::get),
            )
        })
        .collect();
    lines.sort_unstable();
    assert_eq!(
        loaded(&graph, "app.py"),
        [
            sure("pkg/__init__.py", PARENT_PACKAGE),
            sure("pkg/core.py", IMPORT_STATEMENT),
            sure("pkg/sub/__init__.py", PARENT_PACKAGE),
        ]
    );
    assert_eq!(
        lines,
        [
            ("pkg/__init__.py", Some(2)),
            ("pkg/core.py", Some(10)),
            ("pkg/sub/__init__.py", Some(4)),
        ]
    );
    let (external, missing) = outside(&graph, "app.py");
    assert_eq!(external, [("numpy", Loads::AtImport)]);
    assert_eq!(missing, [("pkg.gone", Loads::AtImport)]);
}

/// A statement whose name has an empty part binds its name as any statement does, so that a package that it stands in makes the name.
///
/// Scenario: under the top, `shop/__init__.py` holds what the grammar reads of `import json.`, half typed, which binds `json`; `shop/json.py` says nothing; and `other.py` holds `from shop import json`. The codebase is linked, frozen and opened.
///
/// Expected behavior:
/// - `other.py`'s edge to `shop/json.py` is possible, since `shop/__init__.py` makes the name `json`, and its edge by a parent package to `shop/__init__.py` certain;
/// - `shop/__init__.py` has the edge into the external package `json`, and neither file writes a missing import.
#[test]
fn a_statement_whose_name_has_an_empty_part_binds_its_name() {
    let files = [
        ("other.py", says(vec![from("shop", "json")], vec![])),
        ("shop/__init__.py", says(vec![module("json.")], vec![])),
        ("shop/json.py", says(vec![], vec![])),
    ];

    let snapshot = linked(&files, &["."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    assert_eq!(
        loaded(&graph, "other.py"),
        [
            sure("shop/__init__.py", PARENT_PACKAGE),
            may("shop/json.py", IMPORT_STATEMENT),
        ]
    );
    let (external, missing) = outside(&graph, "shop/__init__.py");
    assert_eq!(external, [("json", Loads::AtImport)]);
    assert_eq!(missing, []);
    assert_eq!(outside(&graph, "other.py").1, []);
}

/// Returns `import` as written at `line` of its file, at its first column.
pub(super) fn at_line(mut import: Placed<Import>, line: u32) -> Placed<Import> {
    import.item.place = Place {
        line: NonZeroU32::new(line).unwrap_or(NonZeroU32::MIN),
        column: NonZeroU32::MIN,
    };
    import
}

/// What statements name outside the codebase is counted by statement, a statement known by its file and where it starts, however many names it imports.
///
/// Scenario: under the top, the package `a` holds no module `x`. `q.py`, which has no package, holds five statements, at lines 1 to 5: `import zz, yy`, two imports at one place, of no file; `import zz.sub`; `from a.x import nothing, other`, two imports at one place; `import a.x.nothing`; and `from .gone import x`, a relative name that names nothing. `r.py` holds `import zz` at line 1.
///
/// Expected behavior:
/// - three statements name an external package, the first two of `q.py` and the one of `r.py`: all three name `zz`, and the first names `yy`;
/// - three statements write missing imports, the third, the fourth and the fifth of `q.py`, the third writing two.
#[test]
fn what_statements_name_outside_the_codebase_is_counted_by_statement() {
    let q = says(
        vec![
            at_line(module("zz"), 1),
            at_line(module("yy"), 1),
            at_line(module("zz.sub"), 2),
            at_line(from("a.x", "nothing"), 3),
            at_line(from("a.x", "other"), 3),
            at_line(module("a.x.nothing"), 4),
            at_line(from(".gone", "x"), 5),
        ],
        Vec::new(),
    );
    let r = says(vec![at_line(module("zz"), 1)], Vec::new());
    let blank = says(Vec::new(), Vec::new());
    let written = [("a/__init__.py", &blank), ("q.py", &q), ("r.py", &r)];
    let codebase = Codebase {
        files: written
            .iter()
            .map(|(path, facts)| Written {
                path,
                kind: Kind::Source,
                facts,
            })
            .collect(),
        found: &super::given(&[TOP]),
        lazy: LazyMode::Normal,
    };

    let counted = link(&codebase).unwrap().statements();

    assert_eq!(counted.external, 3);
    assert_eq!(
        counted.packages.into_iter().collect::<Vec<_>>(),
        [("yy".to_owned(), 1), ("zz".to_owned(), 3)]
    );
    assert_eq!(counted.missing, 3);
}

/// One name that a file writes at two hop words is two missing imports, one for each hop word, and the two statements that write it are two statements.
///
/// Scenario: under the top, the package `a` holds no module `x`. `q.py` holds `import a.x` at line 1, at its top level, and again at line 4, in the body of a function `load`.
///
/// Expected behavior:
/// - the file keeps two missing imports of the name `a.x`: one at import and one later;
/// - two statements write missing imports.
#[test]
fn one_name_written_at_two_hop_words_is_two_missing_imports() {
    let function = Within::Body(Body::Function {
        name: "load".into(),
    });
    let q = says(
        vec![
            at_line(module("a.x"), 1),
            at_line(standing(module("a.x"), &[function]), 4),
        ],
        Vec::new(),
    );
    let files = [("a/__init__.py", says(Vec::new(), Vec::new())), ("q.py", q)];

    let snapshot = linked(&files, &[TOP]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let counted = link(&Codebase {
        files: files
            .iter()
            .map(|(path, facts)| Written {
                path,
                kind: Kind::Source,
                facts,
            })
            .collect(),
        found: &super::given(&[TOP]),
        lazy: LazyMode::Normal,
    })
    .unwrap()
    .statements();

    let (_, missing) = outside(&graph, "q.py");
    assert_eq!(missing, [("a.x", Loads::AtImport), ("a.x", Loads::Later)]);
    assert_eq!(counted.missing, 2);
}

/// A file that a shorter prefix of a name gives is loaded on the way also where the whole name gives that same file.
///
/// Scenario: the roots `src` and `src/ns` are given, in that order. `src/ns/ns/__init__.py` binds `__path__`, so that the package `ns`, found under the root `src/ns`, takes the folder `src/ns` of the root `src` too, in which the part `ns` is that same package. `src/c.py` holds `import ns.ns`. On each order of the two roots `CPython` 3.15.2 answered through the repository's asker `[c] src/ns/ns/__init__.py src/ns/ns/__init__.py`: it holds the one file for the name `ns` and for the name `ns.ns`.
///
/// Expected behavior:
/// - `src/c.py` has two edges to `src/ns/ns/__init__.py`, both certain: one by a parent package, for the prefix `ns`, and one by an import statement, for the name.
#[test]
fn a_file_that_a_shorter_prefix_gives_is_loaded_on_the_way_also_where_the_name_gives_it() {
    let extends = super::defines("__path__", &[]);
    let files = [
        ("src/c.py", says(vec![module("ns.ns")], vec![])),
        ("src/ns/ns/__init__.py", says(vec![], vec![extends])),
    ];

    let snapshot = linked(&files, &["src", "src/ns"]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let edge = |label| {
        (
            "src/ns/ns/__init__.py",
            Certainty::Certain,
            Loads::AtImport,
            label,
        )
    };
    let expected = [edge(IMPORT_STATEMENT), edge(PARENT_PACKAGE)];
    assert_eq!(loaded(&graph, "src/c.py"), expected);
}
