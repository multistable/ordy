// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the edges that a codebase as written is read into, and of each file's external packages and missing imports, each against a statement of section 2 of `docs/spec/graph.md`.

use std::collections::BTreeSet;
use std::num::NonZeroU32;

use crate::graph::{Certainty, Edge, IMPORT_STATEMENT, Loads, Means};
use crate::written::{
    AsRead, Bound, Codebase, Entering, External, Found, Import, Imported, Missing, Origin,
    PARENT_PACKAGE, Statement, Writing, read,
};

use super::owned;

/// The line of a name that a file binds below its imports, which stand on
/// its first line unless a test puts them elsewhere.
pub(super) const BELOW: NonZeroU32 = NonZeroU32::MIN.saturating_add(1);

/// Returns `codebase` of `files` under the top, with `imports` and the
/// names that files bind at their top level, `binds`, each on the second
/// line of its file, read.
pub(super) fn bound(files: &[&str], imports: &[(&str, Import)], binds: &[(&str, &str)]) -> AsRead {
    read(&Codebase {
        files: owned(files),
        found: Found::Given(owned(&["."])),
        imports: imports
            .iter()
            .map(|(file, import)| ((*file).to_owned(), import.clone()))
            .collect(),
        binds: binds
            .iter()
            .map(|&(file, name)| Bound::on_line(file, name, BELOW))
            .collect(),
        installs: Vec::new(),
    })
}

/// Returns `codebase` of `files` under the top, with `imports`, read.
pub(super) fn reading(files: &[&str], imports: &[(&str, Import)]) -> AsRead {
    bound(files, imports, &[])
}

/// Returns the certain edge from `from` to `to`, whose target `loads` so,
/// known by `mechanism`.
pub(super) fn edge(from: &str, to: &str, loads: Loads, mechanism: &str) -> Edge {
    Edge::known(from, to, Certainty::Certain, loads, mechanism)
}

/// Returns `edges` in their order, each once.
pub(super) fn sorted(edges: &[Edge]) -> Vec<Edge> {
    edges
        .iter()
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// Returns the import `import module`, standing at import.
pub(super) fn module(module: &str) -> Import {
    Import::module(module, Loads::AtImport)
}

/// Returns the import `from module import name`, standing at import.
pub(super) fn name(module: &str, name: &str) -> Import {
    Import::name(module, name, Loads::AtImport)
}

/// Returns the import `from <dots><module> import name`, standing at import.
pub(super) fn relative(dots: u32, module: &str, name: &str) -> Import {
    Import::relative(
        NonZeroU32::new(dots).unwrap(),
        module,
        name,
        Loads::AtImport,
    )
}

/// Returns the missing import `name` of `file`, standing at import.
fn missing(file: &str, name: &str) -> Missing {
    Missing {
        file: file.to_owned(),
        name: name.to_owned(),
        loads: Loads::AtImport,
    }
}

/// The files of the plain codebase: the packages `a` and `a.b`, three modules under them, and the module `m`.
const PLAIN: [&str; 6] = [
    "a/__init__.py",
    "a/b/__init__.py",
    "a/b/c.py",
    "a/b/d.py",
    "a/e.py",
    "m.py",
];

/// Each import gives a certain edge by an import statement to the file that it names and an edge by a parent package to each file on the way, each with the hop word of its statement.
///
/// Scenario: on the plain codebase, five files hold one statement each: `import a.b.c` at import; `from a.b import c` standing later; `from a.b import attr`, a name that is no module; `from a import b, e`, read once for each name; and `from a import *`.
///
/// Expected behavior:
/// - `import a.b.c` gives the edge to `a/b/c.py` by an import statement and the edges to `a/__init__.py` and `a/b/__init__.py` by a parent package, each at import;
/// - `from a.b import c` gives the same three, each later;
/// - `from a.b import attr` names `a/b/__init__.py`, with `a/__init__.py` on the way;
/// - `from a import b, e` names `a/b/__init__.py` and `a/e.py`, with `a/__init__.py` on the way, once;
/// - the star names `a/__init__.py` alone;
/// - no external package and no missing import is kept.
#[test]
fn each_import_gives_an_edge_to_the_file_it_names_and_to_each_package_on_the_way() {
    let (a, b, c) = ("a/__init__.py", "a/b/__init__.py", "a/b/c.py");
    let star = Import {
        imported: Imported::Star {
            origin: Origin::Absolute {
                module: "a".to_owned(),
            },
        },
        loads: Loads::AtImport,
        statement: None,
        line: NonZeroU32::MIN,
        binds: None,
        caught: crate::written::Caught::Nothing,
    };

    let of = |import: &[Import]| {
        let imports: Vec<(&str, Import)> = import
            .iter()
            .map(|import| ("q.py", import.clone()))
            .collect();
        reading(&[&PLAIN[..], &["q.py"]].concat(), &imports)
    };
    let whole = of(&[module("a.b.c")]);
    let later = of(&[Import::name("a.b", "c", Loads::Later)]);
    let attribute = of(&[name("a.b", "attr")]);
    let two = of(&[name("a", "b"), name("a", "e")]);
    let starred = of(&[star]);

    let three = |loads| {
        sorted(&[
            edge("q.py", c, loads, IMPORT_STATEMENT),
            edge("q.py", a, loads, PARENT_PACKAGE),
            edge("q.py", b, loads, PARENT_PACKAGE),
        ])
    };
    assert_eq!(whole.edges, three(Loads::AtImport));
    assert_eq!(later.edges, three(Loads::Later));
    assert_eq!(
        attribute.edges,
        sorted(&[
            edge("q.py", b, Loads::AtImport, IMPORT_STATEMENT),
            edge("q.py", a, Loads::AtImport, PARENT_PACKAGE),
        ])
    );
    assert_eq!(
        two.edges,
        sorted(&[
            edge("q.py", b, Loads::AtImport, IMPORT_STATEMENT),
            edge("q.py", "a/e.py", Loads::AtImport, IMPORT_STATEMENT),
            edge("q.py", a, Loads::AtImport, PARENT_PACKAGE),
        ])
    );
    assert_eq!(
        starred.edges,
        [edge("q.py", a, Loads::AtImport, IMPORT_STATEMENT)]
    );
    let kept = [&whole, &later, &attribute, &two, &starred]
        .map(|reading| (reading.external.len(), reading.missing.len()));
    assert_eq!(kept, [(0, 0); 5]);
}

/// A name whose first part is held nowhere is an external package's, a node named by its import root with an edge into it, a name held in part and no further in a regular package or a module is a missing import, kept by its name, which names no file and loads each file that the name gives on the way by a parent package, and a name that a package with no file lacks is an external package's too.
///
/// Scenario: on the plain codebase with `w/x.py` in a folder with no `__init__.py` and the stub `only.pyi`, which this version does not read, as a later one may, the file `q.py` holds ten statements: `import zz.sub` and `from zz.sub import thing`; `import only`; `import a.b.nothing`, `import a.x.y`, `from a.x import y` and `import m.sub`; `from m import nothing`; `from w import nothing`; and `import w`.
///
/// Expected behavior:
/// - the edges into external packages are one to `only`, which no file with the ending `.py` holds, one to `zz`, and one to `w.nothing`, a part that the package with no file `w` lacks, each at import, and the packages are those three;
/// - the missing imports kept are `a.b.nothing`, `a.x.y` and `m.sub`, each once;
/// - each missing import names no file and loads the files on its way by a parent package: `a.b.nothing` loads `a/__init__.py` and `a/b/__init__.py`; `a.x.y`, written either way, loads `a/__init__.py`; and `m.sub` loads `m.py`, which `from m import nothing` names, by an import statement; and `from w import nothing`, whose one prefix is a package with no file, names no file;
/// - `import w`, a package with no file, gives no edge and is kept nowhere.
#[test]
fn an_external_package_is_a_node_by_its_import_root_and_a_missing_import_names_no_file() {
    let imports = [
        module("zz.sub"),
        name("zz.sub", "thing"),
        module("only"),
        module("a.b.nothing"),
        module("a.x.y"),
        name("a.x", "y"),
        module("m.sub"),
        name("m", "nothing"),
        name("w", "nothing"),
        module("w"),
    ]
    .map(|import| ("q.py", import));

    let read = reading(
        &[&PLAIN[..], &["only.pyi", "q.py", "w/x.py"]].concat(),
        &imports,
    );

    let into = |package: &str| External {
        file: "q.py".to_owned(),
        package: package.to_owned(),
        loads: Loads::AtImport,
        means: Means::Statement,
    };
    assert_eq!(
        read.external.iter().cloned().collect::<Vec<_>>(),
        [into("only"), into("w.nothing"), into("zz")]
    );
    assert_eq!(
        read.packages().into_iter().collect::<Vec<_>>(),
        ["only", "w.nothing", "zz"]
    );
    assert_eq!(
        read.missing.into_iter().collect::<Vec<_>>(),
        ["a.b.nothing", "a.x.y", "m.sub"].map(|name| missing("q.py", name))
    );
    assert_eq!(
        read.edges,
        sorted(&[
            edge("q.py", "a/b/__init__.py", Loads::AtImport, PARENT_PACKAGE),
            edge("q.py", "a/__init__.py", Loads::AtImport, PARENT_PACKAGE),
            edge("q.py", "m.py", Loads::AtImport, IMPORT_STATEMENT),
            edge("q.py", "m.py", Loads::AtImport, PARENT_PACKAGE),
        ])
    );
}

/// A relative name is read from the importing file's package, the level dropping one part fewer than its count, and names nothing where the file has no package or the level drops every part.
///
/// Scenario: under the top, the package `a` with its module `e`, the packages `a.b`, with its module `d`, and `a.pk`, with its module `inner`, and `ns/y.py` in a folder with no `__init__.py`. Four files hold relative statements: `a/b/q.py` holds `from . import d`, `from . import nothing`, `from .. import e`, `from ..e import g`, `from ... import a` and `from .nothing import x`; `a/pk/__init__.py` holds `from . import inner`; `top.py` holds `from . import a` and `from .a import x`; and `ns/q.py` holds `from . import y` and `from .. import ns`.
///
/// Expected behavior:
/// - in `a/b/q.py`: `d` is `a/b/d.py`; `nothing` falls to the package's own file, `a/b/__init__.py`; `..` gives `a/e.py`, twice; and `a/__init__.py` and `a/b/__init__.py` are on the way;
/// - in `a/pk/__init__.py`, the package is the file's own: `inner` is `a/pk/inner.py`, `a/__init__.py` is on the way, and no edge goes from the file to itself;
/// - in `ns/q.py`, `y` is `ns/y.py`, with no file on the way;
/// - the missing imports are `...a`, which drops every part and names no file, `a.b.nothing.x`, which names `a/b/__init__.py`, the two of `top.py`, which has no package, each by its dots, its module and its name, `.a` for `from . import a` and `.a.x` for `from .a import x`, and `..ns`.
#[test]
fn a_relative_name_is_read_from_the_importing_file_s_package_by_its_level() {
    let files = [
        "a/__init__.py",
        "a/b/__init__.py",
        "a/b/d.py",
        "a/b/q.py",
        "a/e.py",
        "a/pk/__init__.py",
        "a/pk/inner.py",
        "ns/q.py",
        "ns/y.py",
        "top.py",
    ];
    let (q, pk) = ("a/b/q.py", "a/pk/__init__.py");
    let imports = [
        (q, relative(1, "", "d")),
        (q, relative(1, "", "nothing")),
        (q, relative(2, "", "e")),
        (q, relative(2, "e", "g")),
        (q, relative(3, "", "a")),
        (q, relative(1, "nothing", "x")),
        (pk, relative(1, "", "inner")),
        ("top.py", relative(1, "", "a")),
        ("top.py", relative(1, "a", "x")),
        ("ns/q.py", relative(1, "", "y")),
        ("ns/q.py", relative(2, "", "ns")),
    ];

    let read = reading(&files, &imports);

    let at = Loads::AtImport;
    assert_eq!(
        read.edges,
        sorted(&[
            edge(q, "a/b/d.py", at, IMPORT_STATEMENT),
            edge(q, "a/b/__init__.py", at, IMPORT_STATEMENT),
            edge(q, "a/e.py", at, IMPORT_STATEMENT),
            edge(q, "a/__init__.py", at, PARENT_PACKAGE),
            edge(q, "a/b/__init__.py", at, PARENT_PACKAGE),
            edge(pk, "a/pk/inner.py", at, IMPORT_STATEMENT),
            edge(pk, "a/__init__.py", at, PARENT_PACKAGE),
            edge("ns/q.py", "ns/y.py", at, IMPORT_STATEMENT),
        ])
    );
    assert_eq!(
        read.missing.into_iter().collect::<Vec<_>>(),
        [
            missing(q, "...a"),
            missing(q, "a.b.nothing.x"),
            missing("ns/q.py", "..ns"),
            missing("top.py", ".a"),
            missing("top.py", ".a.x"),
        ]
    );
    assert_eq!(read.external.len(), 0);
}

/// No edge goes from a file to itself, an edge read twice is one edge, and two statements that stand otherwise give two edges.
///
/// Scenario: under the top, the package `a` and its module `x`. `a/__init__.py` holds `import a`, `from a import attr` and `from . import x`; `a/x.py` holds `import a` twice at import and once later, and `from . import nothing`.
///
/// Expected behavior:
/// - `a/__init__.py` has the one edge to `a/x.py`: the statements that name its own file, and its own file on the way, give none;
/// - `a/x.py` has two edges to `a/__init__.py` by an import statement, one at import and one later, and none to itself.
#[test]
fn no_edge_goes_from_a_file_to_itself_and_an_edge_read_twice_is_one_edge() {
    let (init, x) = ("a/__init__.py", "a/x.py");
    let imports = [
        (init, module("a")),
        (init, name("a", "attr")),
        (init, relative(1, "", "x")),
        (x, module("a")),
        (x, module("a")),
        (x, Import::module("a", Loads::Later)),
        (x, relative(1, "", "nothing")),
    ];

    let read = reading(&[init, x], &imports);

    assert_eq!(
        read.edges,
        sorted(&[
            edge(init, x, Loads::AtImport, IMPORT_STATEMENT),
            edge(x, init, Loads::AtImport, IMPORT_STATEMENT),
            edge(x, init, Loads::Later, IMPORT_STATEMENT),
        ])
    );
}

/// What a codebase is read into is the same whatever order its files and its imports were given in, and a file with no module name has its statements read, its relative names naming nothing.
///
/// Scenario: under the top, the plain codebase with `scripts/my-script.py`, which has no module name and holds `import a.b.c`, `import zz` and `from . import helper`; and `m.py`, which holds `from a import e` and `import a.x`. The codebase is read as given, and again with its files and its imports each in the reverse order.
///
/// Expected behavior:
/// - the two readings are equal;
/// - the script has its three edges for `a.b.c`, its external package `zz`, and its relative name kept as the missing import `.helper`;
/// - `m.py` has its edge to `a/e.py`, its one edge to `a/__init__.py`, by a parent package, on the way of both statements, the missing import `a.x` naming no file, and that missing import.
#[test]
fn a_reading_is_the_same_whatever_order_its_files_and_imports_were_given_in() {
    let script = "scripts/my-script.py";
    let files = [&PLAIN[..], &[script]].concat();
    let imports = [
        (script, module("a.b.c")),
        (script, module("zz")),
        (script, relative(1, "", "helper")),
        ("m.py", name("a", "e")),
        ("m.py", module("a.x")),
    ];
    let reversed = |mut files: Vec<&'static str>, mut imports: Vec<(&'static str, Import)>| {
        files.reverse();
        imports.reverse();
        reading(&files, &imports)
    };

    let read = reading(&files, &imports);
    let otherwise = reversed(files.clone(), imports.to_vec());

    let at = Loads::AtImport;
    assert_eq!(read, otherwise);
    assert_eq!(
        read.edges,
        sorted(&[
            edge(script, "a/b/c.py", at, IMPORT_STATEMENT),
            edge(script, "a/__init__.py", at, PARENT_PACKAGE),
            edge(script, "a/b/__init__.py", at, PARENT_PACKAGE),
            edge("m.py", "a/e.py", at, IMPORT_STATEMENT),
            edge("m.py", "a/__init__.py", at, PARENT_PACKAGE),
        ])
    );
    assert_eq!(
        (
            read.external.len(),
            read.missing.into_iter().collect::<Vec<_>>()
        ),
        (1, vec![missing("m.py", "a.x"), missing(script, ".helper")])
    );
}

/// A missing import keeps the hop word of its statement, as its edges do, and a name that gives a package with no file names no file and is no missing import.
///
/// Scenario: on the plain codebase with `a/sub/m.py` in a folder with no `__init__.py`, the file `q.py` holds `import a.b.nothing`, standing later, and, at import, `import a.sub` and `from a import sub`.
///
/// Expected behavior:
/// - the one missing import is `a.b.nothing`, kept as standing later;
/// - it names no file, and loads `a/__init__.py` and `a/b/__init__.py` on the way, each later;
/// - `import a.sub` and `from a import sub` each give the edge by a parent package to `a/__init__.py`, at import, and no edge by an import statement: the name gives a package with no file, and falls back to no file.
#[test]
fn a_missing_import_keeps_its_hop_word_and_a_package_with_no_file_names_no_file() {
    let imports = [
        Import::module("a.b.nothing", Loads::Later),
        module("a.sub"),
        name("a", "sub"),
    ]
    .map(|import| ("q.py", import));

    let read = reading(&[&PLAIN[..], &["a/sub/m.py", "q.py"]].concat(), &imports);

    assert_eq!(
        read.missing.into_iter().collect::<Vec<_>>(),
        [Missing {
            file: "q.py".to_owned(),
            name: "a.b.nothing".to_owned(),
            loads: Loads::Later,
        }]
    );
    assert_eq!(
        read.edges,
        sorted(&[
            edge("q.py", "a/b/__init__.py", Loads::Later, PARENT_PACKAGE),
            edge("q.py", "a/__init__.py", Loads::Later, PARENT_PACKAGE),
            edge("q.py", "a/__init__.py", Loads::AtImport, PARENT_PACKAGE),
        ])
    );
}

/// Each statement that names an external package is kept with the package and its number, and each missing import is kept once for its file, name and hop word, with each statement that writes it beside it, so that both can be counted by statement.
///
/// Scenario: on the plain codebase, `q.py`, which has no package, holds five statements, numbered as they stand: the first imports the modules `zz` and `yy`, of no file; the second imports `zz.sub`; the third imports `nothing` and `other` from `a.x`, which the package `a` does not hold; the fourth imports `a.x.nothing`; and the fifth is `from .gone import x`, a relative name that names nothing. A sixth import of `zz`, numbered by no statement, stands beside them.
///
/// Expected behavior:
/// - what is kept as naming an external package is the first statement, for `yy` and for `zz`, the second, for `zz`, and the unnumbered import, for `zz`, as a statement of its own: four entries, of three statements;
/// - the missing imports kept are `.gone.x`, `a.x.nothing` and `a.x.other`, each once;
/// - the statements kept beside them are the fifth, writing `.gone.x`, the third and the fourth, writing `a.x.nothing`, and the third, writing `a.x.other`: the third statement writes two missing imports, and `a.x.nothing` is written by two statements;
/// - the edges into external packages are one to `yy` and one to `zz`, each once whatever the statements.
#[test]
fn a_statement_into_an_external_package_and_a_missing_import_keep_the_statement_that_writes_them() {
    let at = |number: u32| NonZeroU32::new(number).unwrap_or(NonZeroU32::MIN);
    let imports = [
        module("zz").in_statement(at(1)),
        module("yy").in_statement(at(1)),
        module("zz.sub").in_statement(at(2)),
        name("a.x", "nothing").in_statement(at(3)),
        name("a.x", "other").in_statement(at(3)),
        module("a.x.nothing").in_statement(at(4)),
        relative(1, "gone", "x").in_statement(at(5)),
        module("zz"),
    ]
    .map(|import| ("q.py", import));

    let read = reading(&[&PLAIN[..], &["q.py"]].concat(), &imports);

    let entering = |package: &str, statement: Option<u32>| Entering {
        file: "q.py".to_owned(),
        package: package.to_owned(),
        statement: statement.map_or(Statement::Alone(0), |number| {
            Statement::Numbered(at(number))
        }),
    };
    let writing = |name: &str, statement: u32| Writing {
        file: "q.py".to_owned(),
        name: name.to_owned(),
        statement: Statement::Numbered(at(statement)),
    };
    assert_eq!(
        read.entering.into_iter().collect::<Vec<_>>(),
        [
            entering("yy", Some(1)),
            entering("zz", Some(1)),
            entering("zz", Some(2)),
            entering("zz", None),
        ]
    );
    assert_eq!(
        read.missing.into_iter().collect::<Vec<_>>(),
        [
            missing("q.py", ".gone.x"),
            missing("q.py", "a.x.nothing"),
            missing("q.py", "a.x.other")
        ]
    );
    assert_eq!(
        read.writing.into_iter().collect::<Vec<_>>(),
        [
            writing(".gone.x", 5),
            writing("a.x.nothing", 3),
            writing("a.x.nothing", 4),
            writing("a.x.other", 3)
        ]
    );
    assert_eq!(
        read.external
            .iter()
            .map(|edge| edge.package.as_str())
            .collect::<Vec<_>>(),
        ["yy", "zz"]
    );
}
