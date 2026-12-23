// SPDX-License-Identifier: MIT OR Apache-2.0
//! The missing imports that a rule into missing names leaves undecided, counted by why (3.4 of `docs/spec/record.md`).

use std::num::NonZeroU32;

use graph::{Builder, Declared, Fails, Graph, Head, Kind, Loads, Snapshot};

use super::{Undecided, undecided};
use crate::defaults::defaults;

/// Returns a codebase whose source files write missing imports: `shop/a.py` writes `shop.nope`, plain, at import, and `shop.caught`, caught; `shop/b.py` writes `shop.made`, installed, and `shop.held.x`, looked up in a module and caught; `shop/c.py` writes `shop.twice` caught at import and plain later, and `shop._fast`, which the tree declares an extension module; `scripts/run.py`, with no module name, writes `shop.lost`; and `tests/test_a.py` writes `shop.gone`, caught.
fn codebase() -> Snapshot {
    let mut builder = Builder::default();
    builder.file("shop/__init__.py", Kind::Source);
    builder.module("shop/__init__.py", "shop");
    for (path, name) in [
        ("shop/a.py", "shop.a"),
        ("shop/b.py", "shop.b"),
        ("shop/c.py", "shop.c"),
    ] {
        builder.file(path, Kind::Source);
        builder.module(path, name);
    }
    builder.file("scripts/run.py", Kind::Source);
    builder.file("tests/test_a.py", Kind::Test);
    builder.module("tests/test_a.py", "test_a");
    let plain = Fails::default();
    let caught = Fails {
        caught: true,
        ..plain
    };
    let missing = [
        ("shop/a.py", "shop.nope", Loads::AtImport, plain),
        ("shop/a.py", "shop.caught", Loads::AtImport, caught),
        (
            "shop/b.py",
            "shop.made",
            Loads::AtImport,
            Fails {
                installed: true,
                ..plain
            },
        ),
        (
            "shop/b.py",
            "shop.held.x",
            Loads::AtImport,
            Fails {
                in_a_module: true,
                ..caught
            },
        ),
        ("shop/c.py", "shop.twice", Loads::AtImport, caught),
        ("shop/c.py", "shop.twice", Loads::Later, plain),
        (
            "shop/c.py",
            "shop._fast",
            Loads::AtImport,
            Fails {
                declared: Declared::ExtensionModule,
                ..plain
            },
        ),
        ("scripts/run.py", "shop.lost", Loads::AtImport, plain),
        ("tests/test_a.py", "shop.gone", Loads::AtImport, caught),
    ];
    for (path, name, loads, fails) in missing {
        builder.missing(path, name, loads, NonZeroU32::new(1), fails);
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// The missing rule leaves undecided each import of a source file that writes no missing name at any hop word, counted once and under each reason that holds of it; the cycle rule counts none.
///
/// Scenario: on a codebase of plain, caught, installed, looked-up and caught, caught-then-plain, extension modules', unnamed and test files' missing imports, each default rule is asked what it leaves undecided.
///
/// Expected behavior:
/// - the cycle rule, whose second set holds no missing name, counts nothing;
/// - the missing rule leaves five undecided: `shop.caught`, `shop.made`, `shop.held.x`, `shop._fast` and `shop.lost`, one installed, two caught, one looked up in a module, one into an extension module and one with no module name; `shop.nope` and `shop.twice`, which write a missing name, and the test file's import, outside the sources, are not counted.
#[test]
fn the_missing_rule_leaves_undecided_each_import_that_writes_no_missing_name() {
    let kept = codebase();
    let graph: Graph<'_, Head> = Graph::of(&kept);
    let [cycle, missing] = defaults();

    let counted = (
        undecided(&graph, &cycle.rule),
        undecided(&graph, &missing.rule),
    );

    assert_eq!(
        counted,
        (
            None,
            Some(Undecided {
                total: 5,
                installed: 1,
                caught: 2,
                in_a_module: 1,
                extension_module: 1,
                no_module_name: 1,
            })
        )
    );
}
