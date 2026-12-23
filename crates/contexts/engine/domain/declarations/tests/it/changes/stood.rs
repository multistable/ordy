// SPDX-License-Identifier: MIT OR Apache-2.0
//! What stood in a tree of the base decides the additions that loosen it: an exception or an accept listed where the rule that it names stood, a local file's grant where its unit stood, what stood resolved only where the head adds one of them, and every one listed where it is not given (3.12 of `docs/spec/check.md`).

use ordy_declarations::{Entry, Fault, RuleFiles, Table, Value, resolve, rule_changes};

use super::{
    PATHS, entry, exception, files, forbid, listed, one, said, table, tables, text, texts, units,
};

/// Returns the accept at `line` of the rule `rule`, from `shop/domain/a.py` to `shop/infra`.
fn accept(line: u32, rule: &str) -> Table {
    let keys = [
        ("rule", text(rule)),
        ("from", text("shop/domain/a.py")),
        ("to", text("shop/infra")),
        ("why", text("It moves.")),
        ("owner", text("shop-team")),
    ];
    table(line, &keys)
}

/// Returns the entry of the forbids `ids`, from line 1, each five lines after the last.
fn forbids(ids: &[&str]) -> Entry {
    let sets = || (text("shop/domain"), text("shop/infra"));
    let rules = ids
        .iter()
        .zip((1..).step_by(5))
        .map(|(id, line)| forbid(line, id, sets(), &[]))
        .collect();
    tables("forbid", rules)
}

/// Returns the local file whose `reads` is `reads`, at line 1, with the forbids `rules` after it.
fn local(reads: Value, rules: Vec<Table>) -> Table {
    let mut document = Table {
        line: 1,
        entries: vec![entry("reads", 1, reads)],
    };
    if !rules.is_empty() {
        document.entries.push(tables("forbid", rules));
    }
    document
}

/// A local file's rules and grants are compared by its path, and a grant that its base lacks is listed where its unit stood in the base: of a unit that the change makes, none.
///
/// Scenario: the units of `shop/*` stand on both; the base holds `shop/sales/a.py`, and its `shop/sales/ordy.toml` reads `../kernel` and declares the forbid `no-tax`; the head holds `shop/tax/b.py` too, its `shop/sales/ordy.toml` reads `../tax` too and declares nothing, and it adds `shop/tax/ordy.toml`, which reads `../kernel`.
///
/// Expected behavior:
/// - `removed` of the local file's rule `no-tax`, at the base's `shop/sales/ordy.toml` line 3, coded `//shop/sales`;
/// - `added` of `reads` at `shop/sales/ordy.toml`'s line 2, coded `//shop/sales`, since the unit `sales` stood;
/// - nothing of `shop/tax/ordy.toml`, whose unit `tax` the change makes;
/// - what stood in the base asked once.
#[test]
fn a_local_file_s_grant_is_listed_where_its_unit_stood() -> Result<(), Fault> {
    let shop = || {
        vec![tables(
            "units",
            vec![table(1, &[("match", text("shop/*"))])],
        )]
    };
    let no_tax = forbid(3, "no-tax", (text("."), text("../tax")), &[]);
    let base = files(
        "ordy.toml",
        shop(),
        vec![(
            "shop/sales/ordy.toml",
            local(text("../kernel"), vec![no_tax]),
        )],
    )?;
    let reads = Value::List(vec![(1, text("../kernel")), (2, text("../tax"))]);
    let head = files(
        "ordy.toml",
        shop(),
        vec![
            ("shop/sales/ordy.toml", local(reads, Vec::new())),
            ("shop/tax/ordy.toml", local(text("../kernel"), Vec::new())),
        ],
    )?;
    let paths = ["shop/sales/a.py", "shop/tax/b.py"];

    let (changes, asked) = listed(&[&base], &head, (&paths[..1], &paths));

    assert_eq!(
        said(&changes),
        [
            one("removed", "//shop/sales", None, ("shop/sales/ordy.toml", 3)),
            one(
                "added",
                "//shop/sales",
                Some("reads"),
                ("shop/sales/ordy.toml", 2)
            ),
        ]
    );
    assert_eq!(asked, 1);
    Ok(())
}

/// A local file's exception is listed where the rule that it names, after its unit's name, stood: of a rule of a unit that the change makes, none.
///
/// Scenario: the units of `shop/*` stand on both; the base holds `shop/sales/a.py`, and its `shop/sales/ordy.toml` declares the forbid `no-tax`; the head holds `shop/tax/b.py` too, its `shop/sales/ordy.toml` adds an exception of `no-tax` at line 10, and it adds `shop/tax/ordy.toml`, which declares the forbid `no-sales` and an exception of it at line 10.
///
/// Expected behavior:
/// - `added` of the exception at `shop/sales/ordy.toml`'s line 10, coded `no-tax`, since `sales/no-tax` stood;
/// - nothing of `shop/tax/ordy.toml`.
#[test]
fn a_local_file_s_exception_is_listed_where_the_rule_of_its_unit_stood() -> Result<(), Fault> {
    let shop = || {
        vec![tables(
            "units",
            vec![table(1, &[("match", text("shop/*"))])],
        )]
    };
    let declaring = |id: &str, to: &str, excepted: bool| {
        let rule = forbid(3, id, (text("."), text(to)), &[]);
        let mut document = local(text("../kernel"), vec![rule]);
        if excepted {
            let keys = [
                ("rule", text(id)),
                ("from", text(".")),
                ("to", text(to)),
                ("why", text("It moves.")),
            ];
            let aside = tables("exceptions", vec![table(10, &keys)]);
            document.entries.push(aside);
        }
        document
    };
    let base = files(
        "ordy.toml",
        shop(),
        vec![("shop/sales/ordy.toml", declaring("no-tax", "../tax", false))],
    )?;
    let head = files(
        "ordy.toml",
        shop(),
        vec![
            ("shop/sales/ordy.toml", declaring("no-tax", "../tax", true)),
            (
                "shop/tax/ordy.toml",
                declaring("no-sales", "../sales", true),
            ),
        ],
    )?;
    let paths = ["shop/sales/a.py", "shop/tax/b.py"];

    let (changes, _) = listed(&[&base], &head, (&paths[..1], &paths));

    assert_eq!(
        said(&changes),
        [one(
            "added",
            "no-tax",
            Some("exceptions"),
            ("shop/sales/ordy.toml", 10)
        )]
    );
    Ok(())
}

/// A first configuration lists what it does to the default rules, which a base with no rule file holds alone, and no grant or exception of a unit that it declares.
///
/// Scenario: the base has no rule file; the head declares the units of `shop/*`, which read `../kernel`, declines `ordy/no-missing-import`, adds an exception of `ordy/no-cycle-at-import` at line 20 and one of `sales/reads` at line 25, and `shop/sales/ordy.toml`, which reads `../tax`; the tree holds `shop/sales/a.py`.
///
/// Expected behavior:
/// - `declined` of `ordy/no-missing-import` at line 1;
/// - `added` of the exception of `ordy/no-cycle-at-import`, a default that stood;
/// - nothing of the units, of `sales/reads`'s exception, nor of the local file's `reads`.
#[test]
fn a_first_configuration_lists_what_it_does_to_the_defaults_alone() -> Result<(), Fault> {
    let base = RuleFiles::default();
    let asides = vec![
        exception(20, "ordy/no-cycle-at-import"),
        exception(25, "sales/reads"),
    ];
    let head = files(
        "ordy.toml",
        vec![
            entry("decline", 1, texts(1, &["ordy/no-missing-import"])),
            tables("units", vec![units(10, &["../kernel"], &[])]),
            tables("exceptions", asides),
        ],
        vec![("shop/sales/ordy.toml", local(text("../tax"), Vec::new()))],
    )?;
    let paths = ["shop/sales/a.py", "shop/tax/b.py"];

    let (changes, _) = listed(&[&base], &head, (&paths, &paths));

    assert_eq!(
        said(&changes),
        [
            one("declined", "ordy/no-missing-import", None, ("ordy.toml", 1)),
            one(
                "added",
                "ordy/no-cycle-at-import",
                Some("exceptions"),
                ("ordy.toml", 20)
            ),
        ]
    );
    Ok(())
}

/// Rules added at once with their own exceptions and accepts list none of them.
///
/// Scenario: the base declares the forbid `keep-a`; the head declares `keep-b` and `keep-c` beside it, an exception of `keep-b` and an accept of `keep-c`.
///
/// Expected behavior:
/// - no rule change;
/// - what stood in the base asked once.
#[test]
fn rules_added_at_once_list_none_of_their_own_exceptions_and_accepts() -> Result<(), Fault> {
    let base = files("ordy.toml", vec![forbids(&["keep-a"])], Vec::new())?;
    let entries = vec![
        forbids(&["keep-a", "keep-b", "keep-c"]),
        tables("exceptions", vec![exception(20, "keep-b")]),
        tables("accept", vec![accept(30, "keep-c")]),
    ];
    let head = files("ordy.toml", entries, Vec::new())?;

    let (changes, asked) = listed(&[&base], &head, (PATHS, PATHS));

    assert_eq!(said(&changes), []);
    assert_eq!(asked, 1);
    Ok(())
}

/// An exception of a rule that stood is listed, beside one of a rule that the change adds, which is not.
///
/// Scenario: the base declares the forbid `keep-a`; the head declares `keep-b` beside it, and an exception of each, `keep-a`'s at line 20 and `keep-b`'s at line 25.
///
/// Expected behavior:
/// - `added` of `keep-a`'s exception at line 20, alone.
#[test]
fn an_exception_of_a_rule_that_stood_is_listed_beside_one_of_a_new_rule() -> Result<(), Fault> {
    let base = files("ordy.toml", vec![forbids(&["keep-a"])], Vec::new())?;
    let asides = vec![exception(20, "keep-a"), exception(25, "keep-b")];
    let head = files(
        "ordy.toml",
        vec![forbids(&["keep-a", "keep-b"]), tables("exceptions", asides)],
        Vec::new(),
    )?;

    let (changes, _) = listed(&[&base], &head, (PATHS, PATHS));

    assert_eq!(
        said(&changes),
        [one(
            "added",
            "keep-a",
            Some("exceptions"),
            ("ordy.toml", 20)
        )]
    );
    Ok(())
}

/// What stood in a tree of the base is asked only of a tree against which the head adds an exception, an accept or a local file's grant: a change that adds none pays nothing.
///
/// Scenario: the base declares the forbid `keep-a` and the units of `shop/*`, which read `../kernel`; one head is the base's; one lowers `keep-a` to `report` and lets the units read `../billing` too; one adds an exception of `keep-a`, against two trees of the base.
///
/// Expected behavior:
/// - what stood asked none of the first and of the second, which lists its two changes;
/// - asked once of each tree of the third.
#[test]
fn what_stood_is_asked_only_of_a_tree_against_which_an_addition_is_to_decide() -> Result<(), Fault>
{
    let sets = || (text("shop/domain"), text("shop/infra"));
    let configured = |mode: &str, reads: &[&str], asides: Vec<Table>| {
        let mut entries = vec![
            tables(
                "forbid",
                vec![forbid(1, "keep-a", sets(), &[("mode", text(mode))])],
            ),
            tables("units", vec![units(10, reads, &[])]),
        ];
        if !asides.is_empty() {
            entries.push(tables("exceptions", asides));
        }
        files("ordy.toml", entries, Vec::new())
    };
    let base = configured("hold", &["../kernel"], Vec::new())?;
    let lowered = configured("report", &["../kernel", "../billing"], Vec::new())?;
    let excepted = configured("hold", &["../kernel"], vec![exception(20, "keep-a")])?;

    let (same, unasked) = listed(&[&base], &base, (PATHS, PATHS));
    let (changes, cheap) = listed(&[&base], &lowered, (PATHS, PATHS));
    let (_, asked) = listed(&[&base, &base], &excepted, (PATHS, PATHS));

    assert_eq!((said(&same), unasked), (Vec::new(), 0));
    assert_eq!(said(&changes).len(), 2);
    assert_eq!(cheap, 0);
    assert_eq!(asked, 2);
    Ok(())
}

/// Where what stood in a tree of the base is not given, every addition is listed: the check says more, never less.
///
/// Scenario: the base declares the forbid `keep-a`; the head declares `keep-b` beside it and an exception of `keep-b`, and adds `shop/sales/ordy.toml`, which reads `../tax`; what stood is given of no tree.
///
/// Expected behavior:
/// - `added` of the local file's `reads` and of `keep-b`'s exception.
#[test]
fn where_what_stood_is_not_given_every_addition_is_listed() -> Result<(), Fault> {
    let base = files("ordy.toml", vec![forbids(&["keep-a"])], Vec::new())?;
    let head = files(
        "ordy.toml",
        vec![
            forbids(&["keep-a", "keep-b"]),
            tables("exceptions", vec![exception(20, "keep-b")]),
        ],
        vec![("shop/sales/ordy.toml", local(text("../tax"), Vec::new()))],
    )?;
    let made = resolve(&head.declarations, PATHS);

    let changes = rule_changes(&[&base], (&head, &made), |_| None);

    assert_eq!(
        said(&changes),
        [
            one("added", "keep-b", Some("exceptions"), ("ordy.toml", 20)),
            one(
                "added",
                "//shop/sales",
                Some("reads"),
                ("shop/sales/ordy.toml", 1)
            ),
        ]
    );
    Ok(())
}

/// With two trees of the base, an exception is listed where its rule stood in either.
///
/// Scenario: the first tree of the base declares the forbid `keep-a`, the second none; the head declares `keep-a` and an exception of it.
///
/// Expected behavior:
/// - against the first and the second, in either order, the exception at line 20: on the second, `keep-a` is a rule that the change adds, and on the first one that stood;
/// - against the second twice, nothing.
#[test]
fn with_two_trees_of_the_base_an_exception_is_listed_where_its_rule_stood_in_either()
-> Result<(), Fault> {
    let first = files("ordy.toml", vec![forbids(&["keep-a"])], Vec::new())?;
    let second = files("ordy.toml", Vec::new(), Vec::new())?;
    let head = files(
        "ordy.toml",
        vec![
            forbids(&["keep-a"]),
            tables("exceptions", vec![exception(20, "keep-a")]),
        ],
        Vec::new(),
    )?;

    let (apart, _) = listed(&[&first, &second], &head, (PATHS, PATHS));
    let (turned, _) = listed(&[&second, &first], &head, (PATHS, PATHS));
    let (neither, _) = listed(&[&second, &second], &head, (PATHS, PATHS));

    let excepted = [one(
        "added",
        "keep-a",
        Some("exceptions"),
        ("ordy.toml", 20),
    )];
    assert_eq!(said(&apart), excepted);
    assert_eq!(said(&turned), excepted);
    assert_eq!(said(&neither), []);
    Ok(())
}
