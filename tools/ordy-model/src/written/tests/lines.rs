// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the line that each edge, each edge into an external package and each missing import keeps, each against 2.29 to 2.35 of `docs/spec/graph.md`; `lines/forms.rs` holds those of each hop word and each form of statement.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use crate::graph::{Certainty, Edge, IMPORT_STATEMENT, Loads, Means};
use crate::written::{AsRead, External, Import, Missing, PARENT_PACKAGE};

use super::reading::{bound, edge, module, name, reading, relative};

mod forms;

/// The file that holds the statements of the shop.
pub(super) const MAIN: &str = "main.py";

/// The files of the shop: the packages `shop` and `shop.cart`, the modules `shop.cart.totals` and `shop.prices`, and `main.py`, which has no package.
pub(super) const SHOP: [&str; 5] = [
    "shop/__init__.py",
    "shop/cart/__init__.py",
    "shop/cart/totals.py",
    "shop/prices.py",
    MAIN,
];

/// The files of the package `pkg`, whose file binds the name `tool` beside its module `pkg.tool`, and four files that import it.
pub(super) const PKG: [&str; 6] = [
    "pkg/__init__.py",
    "pkg/tool.py",
    "early.py",
    "late.py",
    "never.py",
    "after.py",
];

/// Returns the line `number` of a file.
pub(super) fn line(number: u32) -> NonZeroU32 {
    NonZeroU32::new(number).unwrap()
}

/// Returns `imports` as those of `file`, each with the line on which its statement starts.
pub(super) fn held<'file>(
    file: &'file str,
    imports: &[(u32, Import)],
) -> Vec<(&'file str, Import)> {
    imports
        .iter()
        .map(|(number, import)| (file, import.clone().on_line(line(*number))))
        .collect()
}

/// Returns the shop read, `main.py` holding `imports`, each with its line.
pub(super) fn shop(imports: &[(u32, Import)]) -> AsRead {
    reading(&SHOP, &held(MAIN, imports))
}

/// Returns `lines` as a reading keeps them: each thing kept with its line.
pub(super) fn kept<K: Ord + Clone>(lines: &[(K, u32)]) -> BTreeMap<K, NonZeroU32> {
    lines
        .iter()
        .map(|(key, number)| (key.clone(), line(*number)))
        .collect()
}

/// Returns the certain edge by an import statement from `from` to `to`, whose target `loads` so.
pub(super) fn named(from: &str, to: &str, loads: Loads) -> Edge {
    edge(from, to, loads, IMPORT_STATEMENT)
}

/// Returns the certain edge by a parent package from `from` to `to`, whose target `loads` so.
pub(super) fn parent(from: &str, to: &str, loads: Loads) -> Edge {
    edge(from, to, loads, PARENT_PACKAGE)
}

/// Returns the edge from `main.py` into the external package `package`, whose target `loads` so.
pub(super) fn external(package: &str, loads: Loads) -> External {
    External {
        file: MAIN.to_owned(),
        package: package.to_owned(),
        loads,
        means: Means::Statement,
    }
}

/// Returns the missing import `name` of `main.py`, at the hop word `loads`.
pub(super) fn missing(name: &str, loads: Loads) -> Missing {
    Missing {
        file: MAIN.to_owned(),
        name: name.to_owned(),
        loads,
    }
}

/// An import stands on the first line of its file until it is put on another.
///
/// Scenario: `shop/cart/totals.py`, whose package is `shop.cart`, holds three imports, each made with no line said: `import yaml`, `from attr import s` and `from ..gone import x`, where the shop holds no `shop.gone`. They are read as they are made, and again with the first put on line 7, the second on line 8 and the third on line 9.
///
/// Expected behavior:
/// - as they are made, the edge into `attr`, the edge into `yaml` and the missing import `shop.gone.x` each keep line 1;
/// - put on other lines, they keep the lines 8, 7 and 9.
#[test]
fn an_import_stands_on_the_first_line_of_its_file_until_it_is_put_on_another() {
    let totals = "shop/cart/totals.py";
    let [yaml, attr, gone] = [
        Import::module("yaml", Loads::AtImport),
        Import::name("attr", "s", Loads::AtImport),
        Import::relative(line(2), "gone", "x", Loads::AtImport),
    ];
    let lines = |read: &AsRead| -> Vec<u32> {
        let outside = read.external_lines.values();
        let all = outside.chain(read.missing_lines.values());
        all.map(|line| line.get()).collect()
    };
    let made = [&yaml, &attr, &gone].map(|import| (totals, import.clone()));

    let first = reading(&SHOP, &made);
    let moved = reading(&SHOP, &held(totals, &[(7, yaml), (8, attr), (9, gone)]));

    assert_eq!(lines(&first), [1, 1, 1]);
    assert_eq!(lines(&moved), [8, 7, 9]);
}

/// Each edge that one statement alone gives keeps the line of that statement, the edge to the file named and each edge by a parent package alike.
///
/// Scenario: in the shop, `main.py` holds `import shop.cart.totals` on line 7 and, inside a function, `from shop import prices` on line 19.
///
/// Expected behavior:
/// - at import, the edge by an import statement to `shop/cart/totals.py` and the edges by a parent package to `shop/__init__.py` and to `shop/cart/__init__.py` each keep line 7;
/// - later, the edge by an import statement to `shop/prices.py` and the edge by a parent package to `shop/__init__.py` each keep line 19: one file at two hop words is two edges, each with the line of its own statement;
/// - the reading holds five edges, and each keeps a line.
#[test]
fn each_edge_that_one_statement_alone_gives_keeps_the_line_of_that_statement() {
    let (at_import, later) = (Loads::AtImport, Loads::Later);

    let read = shop(&[
        (7, module("shop.cart.totals")),
        (19, Import::name("shop", "prices", later)),
    ]);

    assert_eq!(
        read.lines,
        kept(&[
            (named(MAIN, "shop/cart/totals.py", at_import), 7),
            (parent(MAIN, "shop/__init__.py", at_import), 7),
            (parent(MAIN, "shop/cart/__init__.py", at_import), 7),
            (named(MAIN, "shop/prices.py", later), 19),
            (parent(MAIN, "shop/__init__.py", later), 19),
        ])
    );
    assert_eq!((read.edges.len(), read.lines.len()), (5, 5));
}

/// An edge into an external package keeps the least line of the statements that name the package at its hop word.
///
/// Scenario: `main.py` holds, given in this order, `from yaml.loader import SafeLoader` on line 9, `import yaml` on line 3 and, inside a function, `import yaml` on line 15 and `import attr` on line 16; the shop holds neither `yaml` nor `attr`.
///
/// Expected behavior:
/// - the edge into `yaml` at import keeps line 3, the lesser of 9 and 3;
/// - the edge into `yaml` later keeps line 15, and the edge into `attr` later keeps line 16;
/// - the reading holds three edges into external packages, and no edge between files.
#[test]
fn an_edge_into_an_external_package_keeps_the_least_line_of_the_statements_that_name_it() {
    let read = shop(&[
        (9, name("yaml.loader", "SafeLoader")),
        (3, module("yaml")),
        (15, Import::module("yaml", Loads::Later)),
        (16, Import::module("attr", Loads::Later)),
    ]);

    assert_eq!(
        read.external_lines,
        kept(&[
            (external("attr", Loads::Later), 16),
            (external("yaml", Loads::AtImport), 3),
            (external("yaml", Loads::Later), 15),
        ])
    );
    assert_eq!((read.external.len(), read.edges.len()), (3, 0));
}

/// A missing import keeps the least line of the statements that write it at its hop word, and the edge by a parent package that its statement gives keeps the statement's line.
///
/// Scenario: `main.py` holds, given in this order, `import shop.gone` on line 20 and again on line 6, `import shop.gone` inside a function on line 31, and `from .lost import x` on line 2, which names nothing in a file with no package; the shop holds no `shop.gone`.
///
/// Expected behavior:
/// - the missing import `shop.gone` at import keeps line 6, the lesser of 20 and 6, and `shop.gone` later keeps line 31;
/// - the missing import `.lost.x` keeps line 2;
/// - the edge by a parent package to `shop/__init__.py`, on the way to `shop.gone`, keeps line 6 at import and line 31 later.
#[test]
fn a_missing_import_keeps_the_least_line_of_the_statements_that_write_it() {
    let read = shop(&[
        (20, module("shop.gone")),
        (6, module("shop.gone")),
        (31, Import::module("shop.gone", Loads::Later)),
        (2, relative(1, "lost", "x")),
    ]);

    assert_eq!(
        read.missing_lines,
        kept(&[
            (missing(".lost.x", Loads::AtImport), 2),
            (missing("shop.gone", Loads::AtImport), 6),
            (missing("shop.gone", Loads::Later), 31),
        ])
    );
    assert_eq!(
        read.lines,
        kept(&[
            (parent(MAIN, "shop/__init__.py", Loads::AtImport), 6),
            (parent(MAIN, "shop/__init__.py", Loads::Later), 31),
        ])
    );
}

/// An edge that several statements give keeps the least of their lines, in whatever order the statements are given.
///
/// Scenario: `main.py` holds `from shop.prices import net` on line 14, `import shop.cart` on line 5 and `from shop.cart import totals` on line 9. The three are given in that order, which is not the file's, and again in the opposite order.
///
/// Expected behavior:
/// - the edge by a parent package to `shop/__init__.py`, which the three give, keeps line 5, the least of 14, 5 and 9;
/// - the edges by an import statement keep line 14 to `shop/prices.py`, line 5 to `shop/cart/__init__.py` and line 9 to `shop/cart/totals.py`;
/// - the edge by a parent package to `shop/cart/__init__.py`, which the statement on line 9 alone gives, keeps line 9: of two edges to one file, each keeps its own line;
/// - given in the opposite order, the three are read into the same lines.
#[test]
fn an_edge_that_several_statements_give_keeps_the_least_of_their_lines_in_whatever_order() {
    let mut statements = vec![
        (14, name("shop.prices", "net")),
        (5, module("shop.cart")),
        (9, name("shop.cart", "totals")),
    ];
    let at_import = Loads::AtImport;

    let read = shop(&statements);
    statements.reverse();
    let reversed = shop(&statements);

    let lines = kept(&[
        (parent(MAIN, "shop/__init__.py", at_import), 5),
        (named(MAIN, "shop/prices.py", at_import), 14),
        (named(MAIN, "shop/cart/__init__.py", at_import), 5),
        (named(MAIN, "shop/cart/totals.py", at_import), 9),
        (parent(MAIN, "shop/cart/__init__.py", at_import), 9),
    ]);
    assert_eq!(read.lines, lines);
    assert_eq!(reversed.lines, lines);
}

/// A certain edge keeps the line of the first statement that gives it as certain, and a possible edge the least line of all.
///
/// Scenario: `pkg/__init__.py` binds the name `tool`, so `from pkg import tool` gives the edge to `pkg/tool.py` as possible, and `import pkg.tool` gives it as certain. `early.py` holds `from pkg import tool` on line 4 and `import pkg.tool` on lines 11 and 8, given in that order; `late.py` holds `import pkg.tool` on line 3 and `from pkg import tool` on line 6; `never.py` holds `from pkg import tool` on lines 10 and 2; `after.py` holds `from pkg import tool` on line 2 and `import pkg.tool` on line 9, given with the statement of line 9 first.
///
/// Expected behavior:
/// - from `early.py` the edge to `pkg/tool.py` is certain and keeps line 8: neither 4, where it is given as possible, nor 11;
/// - from `late.py` it is certain and keeps line 3;
/// - from `never.py` it is possible and keeps line 2, the least line of the two;
/// - from `after.py` it is certain and keeps line 9: the statement on line 2, given after it, gives it as possible and lends it nothing;
/// - the edge by a parent package to `pkg/__init__.py`, which every statement gives as certain, keeps the least line of its file: 4, 3, 2 and 2.
#[test]
fn a_certain_edge_keeps_the_line_of_the_first_statement_that_gives_it_as_certain() {
    let from_pkg = || name("pkg", "tool");
    let mut imports = held(
        "early.py",
        &[
            (4, from_pkg()),
            (11, module("pkg.tool")),
            (8, module("pkg.tool")),
        ],
    );
    imports.extend(held("late.py", &[(3, module("pkg.tool")), (6, from_pkg())]));
    imports.extend(held("never.py", &[(10, from_pkg()), (2, from_pkg())]));
    imports.extend(held(
        "after.py",
        &[(9, module("pkg.tool")), (2, from_pkg())],
    ));
    let (at_import, tool, package) = (Loads::AtImport, "pkg/tool.py", "pkg/__init__.py");

    let read = bound(&PKG, &imports, &[(package, "tool")]);

    let possible = Edge::known(
        "never.py",
        tool,
        Certainty::Possible,
        at_import,
        IMPORT_STATEMENT,
    );
    assert_eq!(
        read.lines,
        kept(&[
            (named("early.py", tool, at_import), 8),
            (named("late.py", tool, at_import), 3),
            (possible, 2),
            (parent("early.py", package, at_import), 4),
            (parent("late.py", package, at_import), 3),
            (parent("never.py", package, at_import), 2),
            (named("after.py", tool, at_import), 9),
            (parent("after.py", package, at_import), 2),
        ])
    );
}

/// The imports of one statement each keep the line that the statement is given, wherever its names are written.
///
/// Scenario: `main.py` holds one statement, `from shop import (` on line 21, `cart,` on line 22, `prices,` on line 23 and `)` on line 24. It is given as the model takes a statement: two imports of the statement numbered 1, each with the statement's line, 21.
///
/// Expected behavior:
/// - the edges by an import statement to `shop/cart/__init__.py` and to `shop/prices.py` each keep line 21;
/// - the edge by a parent package to `shop/__init__.py` keeps line 21, and no other line is kept.
#[test]
fn the_imports_of_one_statement_each_keep_the_line_that_the_statement_is_given() {
    let first = NonZeroU32::MIN;
    let statement = [name("shop", "cart"), name("shop", "prices")]
        .map(|import| (21, import.in_statement(first)));
    let at_import = Loads::AtImport;

    let read = shop(&statement);

    assert_eq!(
        read.lines,
        kept(&[
            (named(MAIN, "shop/cart/__init__.py", at_import), 21),
            (named(MAIN, "shop/prices.py", at_import), 21),
            (parent(MAIN, "shop/__init__.py", at_import), 21),
        ])
    );
}

/// Two statements written on one line give an edge that one line, whichever of them gives it as it is kept.
///
/// Scenario: `pkg/__init__.py` binds the name `tool`. `early.py` holds two statements on line 12, `from pkg import tool; import pkg.tool`, the first of the file and its second, and `late.py` holds the same two on its line 5 in the other order.
///
/// Expected behavior:
/// - from `early.py` the edge to `pkg/tool.py` is certain and keeps line 12, and the edge by a parent package to `pkg/__init__.py` keeps line 12;
/// - from `late.py` the two edges each keep line 5.
#[test]
fn two_statements_on_one_line_give_an_edge_that_one_line() {
    let number = |statement: u32| NonZeroU32::new(statement).unwrap();
    let possibly = |statement: u32| name("pkg", "tool").in_statement(number(statement));
    let surely = |statement: u32| module("pkg.tool").in_statement(number(statement));
    let mut imports = held("early.py", &[(12, possibly(1)), (12, surely(2))]);
    imports.extend(held("late.py", &[(5, surely(1)), (5, possibly(2))]));
    let (at_import, tool, package) = (Loads::AtImport, "pkg/tool.py", "pkg/__init__.py");

    let read = bound(&PKG, &imports, &[(package, "tool")]);

    assert_eq!(
        read.lines,
        kept(&[
            (named("early.py", tool, at_import), 12),
            (parent("early.py", package, at_import), 12),
            (named("late.py", tool, at_import), 5),
            (parent("late.py", package, at_import), 5),
        ])
    );
}

/// A statement that is not given to the model, as one that is not read, gives no edge and lends no line, and the statements given keep their own lines.
///
/// Scenario: `main.py` writes `import shop.cart.totals` on line 3, in a part of the file that passed a cap, `import shop.prices` on line 40 and `import shop.cart` on line 52. The file is given whole, with the three, and as it is read, with the two that stand after the cap.
///
/// Expected behavior:
/// - given whole, the edge to `shop/cart/totals.py` and the edges by a parent package to `shop/__init__.py` and to `shop/cart/__init__.py` each keep line 3, the edge to `shop/prices.py` keeps line 40, and the edge by an import statement to `shop/cart/__init__.py` line 52;
/// - the whole file is read into five edges, and the file as it is read into three: no edge to `shop/cart/totals.py`, and none by a parent package to `shop/cart/__init__.py`, which the statement of line 3 alone gives;
/// - given as it is read, the edge by a parent package to `shop/__init__.py` keeps line 40, the least line of the statements given, and the two other edges keep lines 40 and 52 as before.
#[test]
fn a_statement_that_is_not_given_gives_no_edge_and_lends_no_line() {
    let at_import = Loads::AtImport;
    let capped = (3, module("shop.cart.totals"));
    let read = [(40, module("shop.prices")), (52, module("shop.cart"))];
    let after = |package: u32| {
        vec![
            (parent(MAIN, "shop/__init__.py", at_import), package),
            (named(MAIN, "shop/prices.py", at_import), 40),
            (named(MAIN, "shop/cart/__init__.py", at_import), 52),
        ]
    };
    let mut of_the_whole = after(3);
    of_the_whole.extend([
        (named(MAIN, "shop/cart/totals.py", at_import), 3),
        (parent(MAIN, "shop/cart/__init__.py", at_import), 3),
    ]);

    let whole = shop(&[read[1].clone(), capped, read[0].clone()]);
    let as_read = shop(&read);

    assert_eq!(whole.lines, kept(&of_the_whole));
    assert_eq!((whole.edges.len(), as_read.edges.len()), (5, 3));
    assert_eq!(as_read.lines, kept(&after(40)));
}

/// A statement that is not given to the model, as one that is not read, writes no missing import and lends none its line.
///
/// Scenario: `main.py` writes `import shop.gone` on lines 5 and 28 and `from shop.lost import x` on line 9, where the shop holds neither `shop.gone` nor `shop.lost`; the statements of lines 5 and 9 stand in a part of the file that passed a cap. The file is given whole, with the three, and as it is read, with the statement of line 28 alone.
///
/// Expected behavior:
/// - given whole, the missing import `shop.gone` keeps line 5 and `shop.lost.x` keeps line 9;
/// - given as it is read, `shop.gone` keeps line 28, and the reading holds no other missing import.
#[test]
fn a_statement_that_is_not_given_writes_no_missing_import_and_lends_none_its_line() {
    let gone = |number: u32| (number, module("shop.gone"));
    let at_import = Loads::AtImport;

    let whole = shop(&[gone(28), (9, name("shop.lost", "x")), gone(5)]);
    let as_read = shop(&[gone(28)]);

    assert_eq!(
        whole.missing_lines,
        kept(&[
            (missing("shop.gone", at_import), 5),
            (missing("shop.lost.x", at_import), 9),
        ])
    );
    assert_eq!(
        as_read.missing_lines,
        kept(&[(missing("shop.gone", at_import), 28)])
    );
    assert_eq!(as_read.missing.len(), 1);
}

/// The line that an edge keeps is the same in whatever order the codebase's files are given, and with the statements of two files given one among the other.
///
/// Scenario: beside the shop, `side.py` holds `import shop.prices` on lines 7 and 21, and `main.py` holds it on lines 30 and 12. The codebase is given with its files in the order written here and its statements file by file, and again with its files in the opposite order and the statements of the two files taken in turn, the later line of each first.
///
/// Expected behavior:
/// - from `main.py` the edges to `shop/prices.py` and by a parent package to `shop/__init__.py` each keep line 12, and from `side.py` each keep line 7;
/// - the second reading keeps the same four lines.
#[test]
fn the_line_of_an_edge_is_the_same_in_whatever_order_files_and_statements_are_given() {
    let side = "side.py";
    let on = |file: &'static str, number: u32| (file, module("shop.prices").on_line(line(number)));
    let files = [&SHOP[..], &[side]].concat();
    let turned: Vec<&str> = files.iter().rev().copied().collect();
    let at_import = Loads::AtImport;

    let read = reading(
        &files,
        &[on(MAIN, 30), on(MAIN, 12), on(side, 7), on(side, 21)],
    );
    let mixed = reading(
        &turned,
        &[on(side, 21), on(MAIN, 30), on(side, 7), on(MAIN, 12)],
    );

    let lines = kept(&[
        (named(MAIN, "shop/prices.py", at_import), 12),
        (parent(MAIN, "shop/__init__.py", at_import), 12),
        (named(side, "shop/prices.py", at_import), 7),
        (parent(side, "shop/__init__.py", at_import), 7),
    ]);
    assert_eq!(read.lines, lines);
    assert_eq!(mixed.lines, lines);
}

/// An edge whose statement moves to another line is the same edge, with another line.
///
/// Scenario: `main.py` holds `import shop.prices`, `import yaml` and `import shop.gone`, read once with the three on lines 2, 3 and 4, and once with them on lines 30, 31 and 32.
///
/// Expected behavior:
/// - the two readings hold the same edges, the same edge into `yaml` and the same missing import;
/// - the first keeps line 2 for the edge to `shop/prices.py` and for the edge by a parent package to `shop/__init__.py`, which `shop.gone` loads on the way too, line 3 for `yaml` and line 4 for `shop.gone`;
/// - the second keeps 30, 30, 31 and 32 for the same four.
#[test]
fn an_edge_whose_statement_moves_to_another_line_is_the_same_edge_with_another_line() {
    let on = |lines: [u32; 3]| {
        let [prices, yaml, gone] = lines;
        shop(&[
            (prices, module("shop.prices")),
            (yaml, module("yaml")),
            (gone, module("shop.gone")),
        ])
    };
    let at_import = Loads::AtImport;
    let lines = |[prices, yaml, gone]: [u32; 3]| {
        (
            kept(&[
                (named(MAIN, "shop/prices.py", at_import), prices),
                (parent(MAIN, "shop/__init__.py", at_import), prices),
            ]),
            kept(&[(external("yaml", at_import), yaml)]),
            kept(&[(missing("shop.gone", at_import), gone)]),
        )
    };

    let (first, second) = (on([2, 3, 4]), on([30, 31, 32]));

    assert_eq!(
        (&first.edges, &first.external, &first.missing),
        (&second.edges, &second.external, &second.missing)
    );
    let of = |read: &AsRead| {
        (
            read.lines.clone(),
            read.external_lines.clone(),
            read.missing_lines.clone(),
        )
    };
    assert_eq!(of(&first), lines([2, 3, 4]));
    assert_eq!(of(&second), lines([30, 31, 32]));
}
