// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the line that an edge and a missing import keep at each hop word and from each form of statement, each against 2.31, 2.32 and 2.35 of `docs/spec/graph.md`.

use std::num::NonZeroU32;

use crate::graph::{Certainty, Edge, IMPORT_STATEMENT, Loads};
use crate::written::{Import, Imported, Origin};

use super::super::reading::{bound, reading, relative};
use super::{MAIN, PKG, SHOP, external, held, kept, missing, named, parent, shop};

/// Returns the import `from module import *`, whose statement stands where `loads` says.
fn star(module: &str, loads: Loads) -> Import {
    Import {
        imported: Imported::Star {
            origin: Origin::Absolute {
                module: module.to_owned(),
            },
        },
        loads,
        statement: None,
        line: NonZeroU32::MIN,
        binds: None,
        caught: crate::written::Caught::Nothing,
    }
}

/// A statement that stands for types only, and a star import, each give their edges the line of the statement.
///
/// Scenario: `main.py` holds `from shop.cart import *` on line 4 and, in the body of an `if TYPE_CHECKING:`, `import shop.prices` on line 11.
///
/// Expected behavior:
/// - at import, the star's edge by an import statement to `shop/cart/__init__.py` and its edge by a parent package to `shop/__init__.py` each keep line 4;
/// - for types only, the edge by an import statement to `shop/prices.py` and the edge by a parent package to `shop/__init__.py` each keep line 11;
/// - the reading holds four edges, and each keeps a line.
#[test]
fn a_statement_for_types_only_and_a_star_import_each_give_their_edges_their_line() {
    let (at_import, for_types) = (Loads::AtImport, Loads::ForTypes);

    let read = shop(&[
        (4, star("shop.cart", at_import)),
        (11, Import::module("shop.prices", for_types)),
    ]);

    assert_eq!(
        read.lines,
        kept(&[
            (named(MAIN, "shop/cart/__init__.py", at_import), 4),
            (parent(MAIN, "shop/__init__.py", at_import), 4),
            (named(MAIN, "shop/prices.py", for_types), 11),
            (parent(MAIN, "shop/__init__.py", for_types), 11),
        ])
    );
    assert_eq!((read.edges.len(), read.lines.len()), (4, 4));
}

/// An edge into an external package that a `from` statement or a star import gives keeps the line of that statement.
///
/// Scenario: `main.py` holds `from yaml.loader import SafeLoader` on line 6 and, in the body of an `if TYPE_CHECKING:`, `from attr import *` on line 10 and `from attr.validators import instance_of` on line 17; the shop holds neither `yaml` nor `attr`.
///
/// Expected behavior:
/// - the edge into `yaml` at import, which the `from` statement alone gives, keeps line 6;
/// - the edge into `attr` for types only keeps line 10, the star's, the lesser of 10 and 17;
/// - the reading holds two edges into external packages.
#[test]
fn an_external_edge_that_a_from_statement_or_a_star_gives_keeps_that_statement_s_line() {
    let for_types = Loads::ForTypes;

    let read = shop(&[
        (
            17,
            Import::name("attr.validators", "instance_of", for_types),
        ),
        (
            6,
            Import::name("yaml.loader", "SafeLoader", Loads::AtImport),
        ),
        (10, star("attr", for_types)),
    ]);

    assert_eq!(
        read.external_lines,
        kept(&[
            (external("attr", for_types), 10),
            (external("yaml", Loads::AtImport), 6),
        ])
    );
    assert_eq!(read.external.len(), 2);
}

/// A statement with a level gives its edges the line of the statement, as one named from the top does.
///
/// Scenario: `shop/cart/totals.py`, whose package is `shop.cart`, holds `from .. import prices` on line 8 and `from . import discounts` on line 3, where the shop holds no `shop.cart.discounts`, so that the second names the package's own file.
///
/// Expected behavior:
/// - the edge by an import statement to `shop/prices.py` keeps line 8;
/// - the edge by an import statement to `shop/cart/__init__.py` keeps line 3;
/// - the edge by a parent package to `shop/__init__.py`, which both statements give, keeps line 3;
/// - the reading holds those three edges alone.
#[test]
fn a_statement_with_a_level_gives_its_edges_the_line_of_the_statement() {
    let totals = "shop/cart/totals.py";
    let imports = held(
        totals,
        &[
            (8, relative(2, "", "prices")),
            (3, relative(1, "", "discounts")),
        ],
    );
    let at_import = Loads::AtImport;

    let read = reading(&SHOP, &imports);

    assert_eq!(
        read.lines,
        kept(&[
            (named(totals, "shop/prices.py", at_import), 8),
            (named(totals, "shop/cart/__init__.py", at_import), 3),
            (parent(totals, "shop/__init__.py", at_import), 3),
        ])
    );
    assert_eq!(read.edges.len(), 3);
}

/// A missing import keeps the least line of the statements that write it, at each of the three hop words.
///
/// Scenario: `main.py` holds `import shop.gone`, which the shop does not hold, six times, given in this order: at its top level on lines 26 and 13, inside a function on lines 31 and 44, and in the body of an `if TYPE_CHECKING:` on lines 9 and 7.
///
/// Expected behavior:
/// - the missing import `shop.gone` keeps line 13 at import, line 31 later and line 7 for types only;
/// - the reading holds those three missing imports alone.
#[test]
fn a_missing_import_keeps_the_least_line_of_its_statements_at_each_hop_word() {
    let (at_import, later, for_types) = (Loads::AtImport, Loads::Later, Loads::ForTypes);
    let gone = |number: u32, loads| (number, Import::module("shop.gone", loads));

    let read = shop(&[
        gone(26, at_import),
        gone(13, at_import),
        gone(31, later),
        gone(44, later),
        gone(9, for_types),
        gone(7, for_types),
    ]);

    assert_eq!(
        read.missing_lines,
        kept(&[
            (missing("shop.gone", at_import), 13),
            (missing("shop.gone", later), 31),
            (missing("shop.gone", for_types), 7),
        ])
    );
    assert_eq!(read.missing.len(), 3);
}

/// A missing import that a star import writes keeps the line of that statement.
///
/// Scenario: `main.py`, which has no package, holds `from shop.lost import *` on lines 18 and 11, where the shop holds no `shop.lost`, and `from .away import *` on line 22, which names nothing in a file with no package.
///
/// Expected behavior:
/// - the missing import `shop.lost` keeps line 11, the lesser of 18 and 11;
/// - the missing import `.away`, kept by its dots and its module, keeps line 22;
/// - the edge by a parent package to `shop/__init__.py`, on the way to `shop.lost`, keeps line 11, and the reading holds no other edge.
#[test]
fn a_missing_import_that_a_star_import_writes_keeps_the_line_of_that_statement() {
    let at_import = Loads::AtImport;
    let away = Import {
        imported: Imported::Star {
            origin: Origin::Relative {
                level: NonZeroU32::MIN,
                module: Some("away".to_owned()),
            },
        },
        loads: at_import,
        statement: None,
        line: NonZeroU32::MIN,
        binds: None,
        caught: crate::written::Caught::Nothing,
    };

    let read = shop(&[
        (18, star("shop.lost", at_import)),
        (22, away),
        (11, star("shop.lost", at_import)),
    ]);

    assert_eq!(
        read.missing_lines,
        kept(&[
            (missing(".away", at_import), 22),
            (missing("shop.lost", at_import), 11),
        ])
    );
    assert_eq!(
        read.lines,
        kept(&[(parent(MAIN, "shop/__init__.py", at_import), 11)])
    );
}

/// A possible edge keeps the least line of the statements that give it, where it loads later and where it is for types only.
///
/// Scenario: `pkg/__init__.py` binds the name `tool`, so `from pkg import tool` gives the edge to `pkg/tool.py` as possible. `early.py` holds that statement four times, given in this order: inside a function on lines 33 and 15, and in the body of an `if TYPE_CHECKING:` on lines 6 and 21.
///
/// Expected behavior:
/// - the edge to `pkg/tool.py` that loads later is possible and keeps line 15, and the one for types only is possible and keeps line 6;
/// - the edges by a parent package to `pkg/__init__.py`, each certain, keep line 15 later and line 6 for types only;
/// - the reading holds those four edges alone.
#[test]
fn a_possible_edge_keeps_its_line_where_it_loads_later_and_where_it_is_for_types_only() {
    let (later, for_types) = (Loads::Later, Loads::ForTypes);
    let from_pkg = |number: u32, loads| (number, Import::name("pkg", "tool", loads));
    let imports = held(
        "early.py",
        &[
            from_pkg(33, later),
            from_pkg(15, later),
            from_pkg(6, for_types),
            from_pkg(21, for_types),
        ],
    );
    let (tool, package) = ("pkg/tool.py", "pkg/__init__.py");
    let possible = |loads| {
        Edge::known(
            "early.py",
            tool,
            Certainty::Possible,
            loads,
            IMPORT_STATEMENT,
        )
    };

    let read = bound(&PKG, &imports, &[(package, "tool")]);

    assert_eq!(
        read.lines,
        kept(&[
            (possible(later), 15),
            (possible(for_types), 6),
            (parent("early.py", package, later), 15),
            (parent("early.py", package, for_types), 6),
        ])
    );
    assert_eq!(read.edges.len(), 4);
}
