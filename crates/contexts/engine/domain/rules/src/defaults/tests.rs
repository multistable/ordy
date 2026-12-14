// SPDX-License-Identifier: MIT OR Apache-2.0
//! What each default rule judges, and what it leaves out (11.2 and 11.3 of `docs/spec/rules.md`).

use std::num::NonZeroU32;

use graph::{
    Builder, Certainty, Fails, Graph, Head, IMPORT_STATEMENT, Kind, Loads, PARENT_PACKAGE, Snapshot,
};

use super::{NO_CYCLE_AT_IMPORT, NO_MISSING_IMPORT, defaults};
use crate::declaration::Mode;
use crate::judge::judge_all;
use crate::verdict::Verdict;

/// Returns the line `line`.
fn line(line: u32) -> Option<NonZeroU32> {
    NonZeroU32::new(line)
}

/// Returns the missing imports of [`codebase`], each by its file and its name, with how it fails: plain, caught, looked up in a module and installed, and two plain ones written by a test file and by a file with no module name.
fn missing() -> [(&'static str, &'static str, Fails); 6] {
    let plain = Fails::default();
    [
        ("shop/a.py", "shop.nope", plain),
        (
            "shop/b.py",
            "shop.caught",
            Fails {
                caught: true,
                ..plain
            },
        ),
        (
            "shop/c.py",
            "shop.held.x",
            Fails {
                in_a_module: true,
                ..plain
            },
        ),
        (
            "shop/d.py",
            "shop.made",
            Fails {
                installed: true,
                ..plain
            },
        ),
        ("tests/test_a.py", "shop.gone", plain),
        ("scripts/run.py", "shop.lost", plain),
    ]
}

/// Returns a codebase of pairs that load each other: `shop/a.py` and `shop/b.py` at import by import statements; `shop/c.py` and `shop/d.py`, `d` back only later; `shop/e.py` and `shop/f.py`, `f` back only for types; `shop/g.py` and `shop/__init__.py`, back by the parent package's edge; and `tests/test_a.py` and `shop/a.py`, a test file. It holds missing imports too: `shop/a.py` writes `shop.nope`, not caught; `shop/b.py` writes `shop.caught`, caught; `shop/c.py` writes `shop.held.x`, looked up in a module; `shop/d.py` writes `shop.made`, installed; `tests/test_a.py` writes `shop.gone`; and `scripts/run.py`, which has no module name, writes `shop.lost`. Each file but `scripts/run.py` bears its module name.
fn codebase() -> Snapshot {
    let mut builder = Builder::default();
    let named = [
        ("shop/__init__.py", "shop"),
        ("shop/a.py", "shop.a"),
        ("shop/b.py", "shop.b"),
        ("shop/c.py", "shop.c"),
        ("shop/d.py", "shop.d"),
        ("shop/e.py", "shop.e"),
        ("shop/f.py", "shop.f"),
        ("shop/g.py", "shop.g"),
        ("tests/test_a.py", "test_a"),
    ];
    for (path, name) in named {
        let kind = if path.starts_with("tests/") {
            Kind::Test
        } else {
            Kind::Source
        };
        builder.file(path, kind);
        builder.module(path, name);
    }
    builder.file("scripts/run.py", Kind::Source);
    let mut edge = |from: &str, to: &str, loads: Loads, mechanism: &str| {
        builder.edge(from, to, Certainty::Certain, loads, mechanism, line(1));
    };
    edge("shop/a.py", "shop/b.py", Loads::AtImport, IMPORT_STATEMENT);
    edge("shop/b.py", "shop/a.py", Loads::AtImport, IMPORT_STATEMENT);
    edge("shop/c.py", "shop/d.py", Loads::AtImport, IMPORT_STATEMENT);
    edge("shop/d.py", "shop/c.py", Loads::Later, IMPORT_STATEMENT);
    edge("shop/e.py", "shop/f.py", Loads::AtImport, IMPORT_STATEMENT);
    edge("shop/f.py", "shop/e.py", Loads::ForTypes, IMPORT_STATEMENT);
    edge(
        "shop/__init__.py",
        "shop/g.py",
        Loads::AtImport,
        IMPORT_STATEMENT,
    );
    edge(
        "shop/g.py",
        "shop/__init__.py",
        Loads::AtImport,
        PARENT_PACKAGE,
    );
    edge(
        "tests/test_a.py",
        "shop/a.py",
        Loads::AtImport,
        IMPORT_STATEMENT,
    );
    edge(
        "shop/a.py",
        "tests/test_a.py",
        Loads::AtImport,
        IMPORT_STATEMENT,
    );
    for (path, name, fails) in missing() {
        builder.missing(path, name, Loads::AtImport, line(2), fails);
    }
    builder.freeze().unwrap()
}

/// The two default rules find exactly two source files that load each other at import by import statements, and a source file that writes a missing name.
///
/// Scenario: the default rules are judged on a codebase whose pairs load each other at import, later, for types, by the parent package's edge and with a test file, and whose missing imports are plain, caught, looked up in a module, installed, written by a test file and written by a file with no module name.
///
/// Expected behavior:
/// - the rules are `ordy/no-cycle-at-import` and `ordy/no-missing-import`, in that order, each held, with why and a fix, and declared by no file;
/// - the cycle rule is broken by one breach, `shop/a.py` and `shop/b.py`: the later, the for-types, the parent package's and the test file's pairs take no part;
/// - the missing rule is broken by one breach, `shop/a.py` writing `shop.nope`: the caught, looked-up, installed, test file's and unnamed file's missing imports take no part.
#[test]
fn the_default_rules_find_a_cycle_at_import_and_a_missing_name_of_source_files() {
    let kept = codebase();
    let graph: Graph<'_, Head> = Graph::of(&kept);
    let declared = defaults();
    let rules: Vec<_> = declared
        .iter()
        .map(|default| default.rule.clone())
        .collect();

    let judged = judge_all(&graph, &rules);

    let ids: Vec<&str> = rules.iter().map(|rule| rule.id.as_str()).collect();
    assert_eq!(ids, [NO_CYCLE_AT_IMPORT, NO_MISSING_IMPORT]);
    assert!(
        declared
            .iter()
            .all(|default| default.why.is_some() && default.fix.is_some())
    );
    assert!(
        declared
            .iter()
            .all(|default| default.mode == Mode::Hold && default.place.is_none())
    );
    let breaches: Vec<(Verdict, Vec<[&str; 2]>)> = judged
        .iter()
        .map(|judgment| {
            let judgment = judgment.as_ref().unwrap();
            let found = judgment
                .breaches
                .iter()
                .map(|breach| breach.identity.fingerprint())
                .collect();
            (judgment.verdict, found)
        })
        .collect();
    assert_eq!(
        breaches,
        [
            (Verdict::Broken, vec![["shop/a.py", "shop/b.py"]]),
            (Verdict::Broken, vec![["shop/a.py", "shop.nope"]]),
        ]
    );
}

/// Neither default rule holds missing names where a rule is refused for them, so neither is a finding of the declarations.
///
/// Scenario: each default rule is asked where it holds misplaced missing names.
///
/// Expected behavior:
/// - neither holds any.
#[test]
fn neither_default_rule_holds_missing_names_where_a_rule_is_refused() {
    let misplaced: Vec<_> = defaults()
        .iter()
        .map(|default| default.rule.misplaced())
        .collect();

    assert_eq!(misplaced, [None, None]);
}
