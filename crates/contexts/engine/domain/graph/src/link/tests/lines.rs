// SPDX-License-Identifier: MIT OR Apache-2.0
//! The line that linking gives each edge, each edge into an external package and each missing import: the line on which the facts place its statement, and the least where several statements give one (2.30 to 2.35 of `docs/spec/graph.md`).

use std::num::NonZeroU32;

use facts::{Body, Facts, Guard, Import, Place, Within};

use super::super::{IMPORT_STATEMENT, PARENT_PACKAGE};
use super::statements::at_line;
use super::{
    Codebase, LazyMode, Placed, TOP, Written, defines, from, link, linked, module, says, standing,
    star,
};
use crate::{Certainty, Graph, Head, Kind, Loads, Snapshot};

/// An edge as these tests read it: the path that it goes to, its
/// certainty, its hop word and its label, and the line that it keeps.
type Kept<'bytes> = ((&'bytes str, Certainty, Loads, &'bytes str), u32);

/// Returns the edges that go from the file at `path` in `graph`, each
/// with the line that it keeps, 0 for none, by the path that it goes to,
/// then its label, then its hop word, as the link tests write them.
fn kept<'bytes>(graph: &Graph<'bytes, Head>, path: &str) -> Vec<Kept<'bytes>> {
    let file = graph.file(path).unwrap();
    let mut kept: Vec<Kept<'bytes>> = graph
        .edges_from(file)
        .map(|edge| {
            let to = graph.path(edge.to).unwrap();
            let label = graph.label(edge.mechanism).unwrap();
            let line = graph.line(edge).map_or(0, NonZeroU32::get);
            ((to, edge.certainty, edge.loads, label), line)
        })
        .collect();
    kept.sort_unstable_by_key(|((to, _, loads, label), _)| (*to, *label, *loads));
    kept
}

/// What a file keeps of the outside, of one sort: each by its name, its
/// hop word and the line that it keeps, 0 for none.
type Outside<'bytes> = Vec<(&'bytes str, Loads, u32)>;

/// Returns the edges into external packages and the missing imports of
/// the file at `path` in `graph`, each with the line that it keeps.
fn outside<'bytes>(graph: &Graph<'bytes, Head>, path: &str) -> (Outside<'bytes>, Outside<'bytes>) {
    let file = graph.file(path).unwrap();
    let number = |line: Option<NonZeroU32>| line.map_or(0, NonZeroU32::get);
    let external = graph.externals_from(file).map(|edge| {
        let root = graph.import_root(edge.package).unwrap();
        (root, edge.loads, number(graph.external_line(edge)))
    });
    let missing = graph.missing_from(file).map(|import| {
        (
            import.name,
            import.loads,
            number(graph.missing_line(import)),
        )
    });
    (external.collect(), missing.collect())
}

/// Returns the facts of a file that says nothing.
fn blank() -> Facts {
    says(Vec::new(), Vec::new())
}

/// Returns the store, linked: the packages `store` and `store.stock`, the
/// modules `store.stock.counts` and `store.prices`, each of which says
/// nothing, and `app.py`, which has no package and holds `imports`.
fn store(imports: Vec<Placed<Import>>) -> Snapshot {
    let files = [
        ("app.py", says(imports, Vec::new())),
        ("store/__init__.py", blank()),
        ("store/prices.py", blank()),
        ("store/stock/__init__.py", blank()),
        ("store/stock/counts.py", blank()),
    ];
    linked(&files, &["."])
}

/// Returns a certain edge to `to`, whose target `loads` so, by `label`.
const fn certain<'given>(
    to: &'given str,
    loads: Loads,
    label: &'given str,
) -> (&'given str, Certainty, Loads, &'given str) {
    (to, Certainty::Certain, loads, label)
}

/// Each edge keeps the line on which the facts place its statement, and an edge that several statements give the least of their lines.
///
/// Scenario: in the store, `app.py` holds four statements, given in this order: `import store.stock.counts` on line 7, `from store.prices import net` on line 14, `import store.stock` on line 5, and, in a function, `from store import prices` on line 19.
///
/// Expected behavior:
/// - the edge by a parent package to `store/__init__.py`, which the three statements at import give, keeps line 5, the least of 7, 14 and 5, and the one later keeps line 19;
/// - the edge by an import statement to `store/prices.py` keeps line 14 at import and line 19 later;
/// - to `store/stock/__init__.py`, the edge by an import statement keeps line 5 and the edge by a parent package line 7: of two edges to one file, each keeps its own line;
/// - the edge by an import statement to `store/stock/counts.py` keeps line 7.
#[test]
fn each_edge_keeps_the_line_of_its_statement_and_the_least_where_several_give_it() {
    let function = Within::Body(Body::Function { name: "f".into() });
    let imports = vec![
        at_line(module("store.stock.counts"), 7),
        at_line(from("store.prices", "net"), 14),
        at_line(module("store.stock"), 5),
        at_line(standing(from("store", "prices"), &[function]), 19),
    ];

    let snapshot = store(imports);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let (at_import, later) = (Loads::AtImport, Loads::Later);
    let (init, stock) = ("store/__init__.py", "store/stock/__init__.py");
    let expected = [
        (certain(init, at_import, PARENT_PACKAGE), 5),
        (certain(init, later, PARENT_PACKAGE), 19),
        (certain("store/prices.py", at_import, IMPORT_STATEMENT), 14),
        (certain("store/prices.py", later, IMPORT_STATEMENT), 19),
        (certain(stock, at_import, IMPORT_STATEMENT), 5),
        (certain(stock, at_import, PARENT_PACKAGE), 7),
        (
            certain("store/stock/counts.py", at_import, IMPORT_STATEMENT),
            7,
        ),
    ];
    assert_eq!(kept(&graph, "app.py"), expected);
}

/// A certain edge keeps the line of the first statement that gives it as certain, and a possible edge the least line of all, at import, later and for types only.
///
/// Scenario: `pkg/__init__.py` defines the name `tool` at its top level, so `from pkg import tool` gives the edge to `pkg/tool.py` as possible, and `import pkg.tool` gives it as certain. `early.py` holds `from pkg import tool` on line 4 and `import pkg.tool` on the lines 11 and 8; `never.py` holds `from pkg import tool` on the lines 10 and 2; `deferred.py` holds it in a function on the lines 33 and 15, and in the body of an `if TYPE_CHECKING:` on the lines 6 and 21.
///
/// Expected behavior:
/// - from `early.py` the edge to `pkg/tool.py` is certain and keeps line 8, neither 4, where it is given as possible, nor 11; the edge by a parent package to `pkg/__init__.py` keeps line 4;
/// - from `never.py` it is possible and keeps line 2, as the edge by a parent package does;
/// - from `deferred.py` it is possible later, on line 15, and possible for types only, on line 6, and the edges by a parent package keep the same two lines.
#[test]
fn a_certain_edge_keeps_its_first_certain_line_and_a_possible_edge_the_least_at_each_hop_word() {
    let function = [Within::Body(Body::Function { name: "f".into() })];
    let checking = [Within::Guard(Guard::TypeChecking)];
    let from_pkg =
        |line: u32, within: &[Within]| at_line(standing(from("pkg", "tool"), within), line);
    let early = vec![
        from_pkg(4, &[]),
        at_line(module("pkg.tool"), 11),
        at_line(module("pkg.tool"), 8),
    ];
    let deferred = vec![
        from_pkg(33, &function),
        from_pkg(15, &function),
        from_pkg(6, &checking),
        from_pkg(21, &checking),
    ];
    let files = [
        ("deferred.py", says(deferred, Vec::new())),
        ("early.py", says(early, Vec::new())),
        (
            "never.py",
            says(vec![from_pkg(10, &[]), from_pkg(2, &[])], Vec::new()),
        ),
        (
            "pkg/__init__.py",
            says(Vec::new(), vec![defines("tool", &[])]),
        ),
        ("pkg/tool.py", blank()),
    ];

    let snapshot = linked(&files, &["."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let (init, tool) = ("pkg/__init__.py", "pkg/tool.py");
    let (at_import, later, for_types) = (Loads::AtImport, Loads::Later, Loads::ForTypes);
    let possible = |loads| (tool, Certainty::Possible, loads, IMPORT_STATEMENT);
    assert_eq!(
        kept(&graph, "early.py"),
        [
            (certain(init, at_import, PARENT_PACKAGE), 4),
            (certain(tool, at_import, IMPORT_STATEMENT), 8),
        ]
    );
    assert_eq!(
        kept(&graph, "never.py"),
        [
            (certain(init, at_import, PARENT_PACKAGE), 2),
            (possible(at_import), 2),
        ]
    );
    assert_eq!(
        kept(&graph, "deferred.py"),
        [
            (certain(init, later, PARENT_PACKAGE), 15),
            (certain(init, for_types, PARENT_PACKAGE), 6),
            (possible(later), 15),
            (possible(for_types), 6),
        ]
    );
}

/// An edge into an external package and a missing import each keep the least line of their statements at each hop word, a missing import that a star import writes among them.
///
/// Scenario: in the store, which holds no `yaml`, no `attr`, no `store.gone` and no `store.lost`, `app.py` holds `import yaml` on the lines 9 and 3 and, in a function, `from yaml.loader import SafeLoader` on line 15; in the body of an `if TYPE_CHECKING:`, `from attr import *` on line 10 and `from attr.validators import instance_of` on line 17; `import store.gone` on the lines 26 and 13, in a function on the lines 31 and 44, and under `TYPE_CHECKING` on the lines 8 and 6; `from store.lost import *` on the lines 18 and 11; and `from .away import *` on line 22, which names nothing in a file with no package.
///
/// Expected behavior:
/// - the edge into `attr` for types only keeps line 10, and the edges into `yaml` keep line 3 at import and line 15 later;
/// - the missing import `store.gone` keeps line 13 at import, line 31 later and line 6 for types only;
/// - the missing import `store.lost`, which the two star imports write, keeps line 11, and `.away` keeps line 22;
/// - the edge by a parent package to `store/__init__.py`, on the way to each missing name, keeps line 11 at import, line 31 later and line 6 for types only.
#[test]
fn an_external_edge_and_a_missing_import_keep_the_least_line_of_their_statements() {
    let function = [Within::Body(Body::Function { name: "f".into() })];
    let checking = [Within::Guard(Guard::TypeChecking)];
    let gone = |line: u32, within: &[Within]| at_line(standing(module("store.gone"), within), line);
    let loader = standing(from("yaml.loader", "SafeLoader"), &function);
    let validators = standing(from("attr.validators", "instance_of"), &checking);
    let imports = vec![
        at_line(module("yaml"), 9),
        at_line(module("yaml"), 3),
        at_line(loader, 15),
        at_line(standing(star("attr"), &checking), 10),
        at_line(validators, 17),
        gone(26, &[]),
        gone(13, &[]),
        gone(31, &function),
        gone(44, &function),
        gone(8, &checking),
        gone(6, &checking),
        at_line(star("store.lost"), 18),
        at_line(star("store.lost"), 11),
        at_line(star(".away"), 22),
    ];

    let snapshot = store(imports);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let (at_import, later, for_types) = (Loads::AtImport, Loads::Later, Loads::ForTypes);
    let (external, missing) = outside(&graph, "app.py");
    assert_eq!(
        external,
        [
            ("attr", for_types, 10),
            ("yaml", at_import, 3),
            ("yaml", later, 15)
        ]
    );
    assert_eq!(
        missing,
        [
            (".away", at_import, 22),
            ("store.gone", at_import, 13),
            ("store.gone", later, 31),
            ("store.gone", for_types, 6),
            ("store.lost", at_import, 11),
        ]
    );
    let init = "store/__init__.py";
    assert_eq!(
        kept(&graph, "app.py"),
        [
            (certain(init, at_import, PARENT_PACKAGE), 11),
            (certain(init, later, PARENT_PACKAGE), 31),
            (certain(init, for_types, PARENT_PACKAGE), 6),
        ]
    );
}

/// A statement that is not read gives no edge, writes no missing import and lends no line.
///
/// Scenario: in the store, `app.py` writes six statements: `import store.stock.counts` on line 3, `import store.gone` on line 5 and `from store.lost import x` on line 9, the three in a part of the file that passed a cap; and `import store.gone` on line 28, `import store.prices` on line 40 and `import store.stock` on line 52. The store is linked with the file's facts as they would hold all six, and as they hold the three that are read.
///
/// Expected behavior:
/// - with all six, the edges by a parent package to `store/__init__.py` and to `store/stock/__init__.py` and the edge to `store/stock/counts.py` each keep line 3, and the missing imports `store.gone` and `store.lost.x` keep the lines 5 and 9;
/// - with the three that are read, `app.py` has three edges and not five: none to `store/stock/counts.py`, and none by a parent package to `store/stock/__init__.py`;
/// - the edge by a parent package to `store/__init__.py` then keeps line 28, the least line of the statements read, of `import store.gone`, which loads it on the way;
/// - the one missing import, `store.gone`, keeps line 28.
#[test]
fn a_statement_that_is_not_read_gives_no_edge_writes_no_missing_import_and_lends_no_line() {
    let capped = || {
        vec![
            at_line(module("store.stock.counts"), 3),
            at_line(module("store.gone"), 5),
            at_line(from("store.lost", "x"), 9),
        ]
    };
    let read = || {
        vec![
            at_line(module("store.prices"), 40),
            at_line(module("store.gone"), 28),
            at_line(module("store.stock"), 52),
        ]
    };
    let mut all = read();
    all.extend(capped());

    let (whole, as_read) = (store(all), store(read()));
    let (whole, as_read): (Graph<'_, Head>, Graph<'_, Head>) =
        (Graph::of(&whole), Graph::of(&as_read));

    let at_import = Loads::AtImport;
    let (init, stock) = ("store/__init__.py", "store/stock/__init__.py");
    let prices = (certain("store/prices.py", at_import, IMPORT_STATEMENT), 40);
    let named = (certain(stock, at_import, IMPORT_STATEMENT), 52);
    assert_eq!(
        kept(&whole, "app.py"),
        [
            (certain(init, at_import, PARENT_PACKAGE), 3),
            prices,
            named,
            (certain(stock, at_import, PARENT_PACKAGE), 3),
            (
                certain("store/stock/counts.py", at_import, IMPORT_STATEMENT),
                3
            ),
        ]
    );
    assert_eq!(
        outside(&whole, "app.py").1,
        [("store.gone", at_import, 5), ("store.lost.x", at_import, 9)]
    );
    assert_eq!(
        kept(&as_read, "app.py"),
        [
            (certain(init, at_import, PARENT_PACKAGE), 28),
            prices,
            named,
        ]
    );
    assert_eq!(
        outside(&as_read, "app.py").1,
        [("store.gone", at_import, 28)]
    );
}

/// A statement whose name has an empty part is not read, and the file's other statements are read as they are.
///
/// Scenario: in the store, `app.py` holds what the grammar reads of four statements that it refuses, half typed, each name with an empty part: `import store.` on line 2, `import store..prices` on line 4, `from store.stock..counts import n` on line 6 and `from .stock..counts import *` on line 8. Beside them it holds two statements that are read: `import store.prices` on line 10 and `import store.gone` on line 12.
///
/// Expected behavior:
/// - the store is linked and its graph freezes;
/// - `app.py` has the two edges of the statement on line 10 alone, and each keeps line 10: by a parent package to `store/__init__.py`, and by an import statement to `store/prices.py`;
/// - its one missing import is `store.gone`, on line 12.
#[test]
fn a_statement_whose_name_has_an_empty_part_is_not_read() {
    let imports = vec![
        at_line(module("store."), 2),
        at_line(module("store..prices"), 4),
        at_line(from("store.stock..counts", "n"), 6),
        at_line(star(".stock..counts"), 8),
        at_line(module("store.prices"), 10),
        at_line(module("store.gone"), 12),
    ];

    let snapshot = store(imports);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let at_import = Loads::AtImport;
    assert_eq!(
        kept(&graph, "app.py"),
        [
            (certain("store/__init__.py", at_import, PARENT_PACKAGE), 10),
            (certain("store/prices.py", at_import, IMPORT_STATEMENT), 10),
        ]
    );
    assert_eq!(outside(&graph, "app.py").1, [("store.gone", at_import, 12)]);
}

/// The imports of one statement share the line on which it starts, and two statements on one line give an edge that one line.
///
/// Scenario: in the store, `app.py` holds one statement, `from store import (` on line 21 with `stock,` on line 22 and `prices,` on line 23, which its facts place once, at line 21, for both imports. Beside it, `pkg/__init__.py` defines the name `tool`, and `both.py` holds two statements on its line 12, `from pkg import tool` at its first column and `import pkg.tool` at column 23.
///
/// Expected behavior:
/// - from `app.py`, the edge by a parent package to `store/__init__.py` and the edges by an import statement to `store/prices.py` and to `store/stock/__init__.py` each keep line 21;
/// - from `both.py`, the edge to `pkg/tool.py` is certain and keeps line 12, and the edge by a parent package to `pkg/__init__.py` keeps line 12.
#[test]
fn the_imports_of_one_statement_share_its_line_and_two_statements_on_one_line_give_that_line() {
    let second = |mut import: Placed<Import>| {
        import.item.place = Place {
            line: NonZeroU32::new(12).unwrap(),
            column: NonZeroU32::new(23).unwrap(),
        };
        import
    };
    let statement = vec![
        at_line(from("store", "stock"), 21),
        at_line(from("store", "prices"), 21),
    ];
    let both = vec![at_line(from("pkg", "tool"), 12), second(module("pkg.tool"))];
    let files = [
        ("app.py", says(statement, Vec::new())),
        ("both.py", says(both, Vec::new())),
        (
            "pkg/__init__.py",
            says(Vec::new(), vec![defines("tool", &[])]),
        ),
        ("pkg/tool.py", blank()),
        ("store/__init__.py", blank()),
        ("store/prices.py", blank()),
        ("store/stock/__init__.py", blank()),
    ];

    let snapshot = linked(&files, &["."]);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let at_import = Loads::AtImport;
    assert_eq!(
        kept(&graph, "app.py"),
        [
            (certain("store/__init__.py", at_import, PARENT_PACKAGE), 21),
            (certain("store/prices.py", at_import, IMPORT_STATEMENT), 21),
            (
                certain("store/stock/__init__.py", at_import, IMPORT_STATEMENT),
                21
            ),
        ]
    );
    assert_eq!(
        kept(&graph, "both.py"),
        [
            (certain("pkg/__init__.py", at_import, PARENT_PACKAGE), 12),
            (certain("pkg/tool.py", at_import, IMPORT_STATEMENT), 12),
        ]
    );
}

/// A statement on the first line of its file, and one on a far line, each give that line to everything that is read from them.
///
/// Scenario: in the store, which holds no `numpy` and no `store.gone`, `app.py` holds one statement three times, `import store.prices, numpy, store.gone`, whose three imports its facts place together: on line 1 at the top level; on line 65,536, one past what two bytes count, in the body of an `if TYPE_CHECKING:`; and on line 4,294,967,295, the last that four bytes count, in a function.
///
/// Expected behavior:
/// - each of the two edges that the statement gives keeps line 1 at import, line 4,294,967,295 later and line 65,536 for types only: the edge by a parent package to `store/__init__.py`, on the way to `store.prices` and to `store.gone`, and the edge by an import statement to `store/prices.py`;
/// - the edge into `numpy` keeps the same three lines at the three hop words;
/// - the missing import `store.gone` keeps the same three lines at the three hop words.
#[test]
fn a_statement_on_the_first_line_and_one_on_a_far_line_each_give_their_own_line() {
    let function = [Within::Body(Body::Function { name: "f".into() })];
    let checking = [Within::Guard(Guard::TypeChecking)];
    let statement = |line: u32, within: &[Within]| {
        ["store.prices", "numpy", "store.gone"]
            .map(|name| at_line(standing(module(name), within), line))
    };
    let imports = [
        statement(u32::MAX, &function),
        statement(1, &[]),
        statement(65_536, &checking),
    ]
    .concat();

    let snapshot = store(imports);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let hops = [
        (Loads::AtImport, 1),
        (Loads::Later, 4_294_967_295),
        (Loads::ForTypes, 65_536),
    ];
    let edges = |to, label| hops.map(|(loads, line)| (certain(to, loads, label), line));
    let expected = [
        edges("store/__init__.py", PARENT_PACKAGE),
        edges("store/prices.py", IMPORT_STATEMENT),
    ]
    .concat();
    assert_eq!(kept(&graph, "app.py"), expected);
    let (external, missing) = outside(&graph, "app.py");
    assert_eq!(external, hops.map(|(loads, line)| ("numpy", loads, line)));
    assert_eq!(
        missing,
        hops.map(|(loads, line)| ("store.gone", loads, line))
    );
}

/// An edge that the builder of a linked codebase is given with no statement keeps no line, beside the edges that the codebase's statements give.
///
/// Scenario: `kit/__init__.py` defines the name `saw`, and `shop.py` holds `from kit import saw` on line 6, which gives its edge to `kit/saw.py` as possible and the edge by a parent package to `kit/__init__.py` as certain. The codebase is linked, and its builder is then given three edges from `shop.py` at import with no line: to `kit/saw.py` by an import statement, as certain; to `kit/__init__.py` by a parent package, as certain; and to `kit/drill.py`, which no statement names, by the label `plugin`.
///
/// Expected behavior:
/// - the edge by a parent package to `kit/__init__.py` keeps line 6: the giving with no line takes none away;
/// - the edge to `kit/drill.py` keeps no line, in a graph that is read from a codebase;
/// - the edge to `kit/saw.py` is certain and keeps no line: no statement gives it as certain, and line 6, where one gives it as possible, is not taken.
#[test]
fn an_edge_given_with_no_statement_beside_a_linked_codebase_s_edges_keeps_no_line() {
    let defines_saw = says(Vec::new(), vec![defines("saw", &[])]);
    let shop = says(vec![at_line(from("kit", "saw"), 6)], Vec::new());
    let nothing = blank();
    let files = [
        ("kit/__init__.py", &defines_saw),
        ("kit/drill.py", &nothing),
        ("kit/saw.py", &nothing),
        ("shop.py", &shop),
    ];
    let codebase = Codebase {
        files: files
            .map(|(path, facts)| Written {
                path,
                kind: Kind::Source,
                facts,
            })
            .to_vec(),
        found: &super::given(&[TOP]),
        lazy: LazyMode::Normal,
    };
    let (certain_one, at_import) = (Certainty::Certain, Loads::AtImport);

    let mut builder = link(&codebase).unwrap();
    for (to, label) in [
        ("kit/saw.py", IMPORT_STATEMENT),
        ("kit/__init__.py", PARENT_PACKAGE),
        ("kit/drill.py", "plugin"),
    ] {
        builder.edge("shop.py", to, certain_one, at_import, label, None);
    }
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    assert_eq!(
        kept(&graph, "shop.py"),
        [
            (certain("kit/__init__.py", at_import, PARENT_PACKAGE), 6),
            (certain("kit/drill.py", at_import, "plugin"), 0),
            (certain("kit/saw.py", at_import, IMPORT_STATEMENT), 0),
        ]
    );
}
