// SPDX-License-Identifier: MIT OR Apache-2.0
//! A unit that the change moves or renames stood where the unit that its files are paired with stands on the base, as 13.1 of `docs/spec/rules.md` carries the head's units there: what the change adds to it is listed, and an aside of its rule is of the base's rule under that unit's name (3.12 of `docs/spec/check.md`).

use ordy_declarations::{Fault, Table, Value};

use super::{entry, files, forbid, listed, moved, one, said, table, tables, text};

/// The `[[units]]` of `shop/*` at line 1, with `more` after its match.
fn shop(more: &[(&str, Value)]) -> Vec<ordy_declarations::Entry> {
    let mut keys = vec![("match", text("shop/*"))];
    keys.extend(more.iter().cloned());
    vec![tables("units", vec![table(1, &keys)])]
}

/// Returns the exception at `line` of the rule `rule`, from `from` to `to`.
fn excepting(line: u32, rule: &str, (from, to): (&str, &str)) -> Table {
    let keys = [
        ("rule", text(rule)),
        ("from", text(from)),
        ("to", text(to)),
        ("why", text("It moves.")),
    ];
    table(line, &keys)
}

/// The forbid `no-lib` of a local file, at line 4: from its folder to `//lib`.
fn no_lib() -> Table {
    forbid(4, "no-lib", (text("."), text("//lib")), &[])
}

/// Returns the local file whose `reads` holds `reads`, at lines 1 and on, with the forbids `rules` and the exceptions `asides` after it.
fn local(reads: &[&str], rules: Vec<Table>, asides: Vec<Table>) -> Table {
    let reads = reads.iter().zip(1..).map(|(read, line)| (line, text(read)));
    let mut entries = vec![entry("reads", 1, Value::List(reads.collect()))];
    if !rules.is_empty() {
        entries.push(tables("forbid", rules));
    }
    if !asides.is_empty() {
        entries.push(tables("exceptions", asides));
    }
    Table { line: 1, entries }
}

/// A local file's grant beside a unit that the change moves is listed: the unit stood where the unit that its files are paired with stands on the base.
///
/// Scenario: the units of `shop/*` stand on both; the base holds `shop/domain/a.py`, and its `shop/domain/ordy.toml` reads `//lib/x.py`; the head moves `a.py` to `shop/core/a.py`, and has `shop/core/ordy.toml`, which reads `//lib/y.py` too.
///
/// Expected behavior:
/// - across the move: `added` of each of the head's `reads`, at `shop/core/ordy.toml`'s lines 1 and 2, coded `//shop/core`, the file standing at a path that the base lacks;
/// - with no move told: nothing, `core` a unit that the change makes.
#[test]
fn a_grant_beside_a_moved_unit_is_listed_where_its_pair_stood() -> Result<(), Fault> {
    let base = files(
        "ordy.toml",
        shop(&[]),
        vec![(
            "shop/domain/ordy.toml",
            local(&["//lib/x.py"], Vec::new(), Vec::new()),
        )],
    )?;
    let head = files(
        "ordy.toml",
        shop(&[]),
        vec![(
            "shop/core/ordy.toml",
            local(&["//lib/x.py", "//lib/y.py"], Vec::new(), Vec::new()),
        )],
    )?;
    let paths = (&["shop/domain/a.py"][..], &["shop/core/a.py"][..]);

    let (across, _) = moved(
        &[&base],
        &head,
        paths,
        &[("shop/domain/a.py", "shop/core/a.py")],
    );
    let (unmoved, _) = listed(&[&base], &head, paths);

    let added = |line| {
        one(
            "added",
            "//shop/core",
            Some("reads"),
            ("shop/core/ordy.toml", line),
        )
    };
    assert_eq!(said(&across), [added(1), added(2)]);
    assert_eq!(said(&unmoved), []);
    Ok(())
}

/// An exception of a moved unit's rule is listed where the rule of the unit that it is paired with stood, under that unit's name: of the root and of the unit's local file.
///
/// Scenario: the units of `shop/*` stand on both; the base holds `shop/domain/a.py`, and its `shop/domain/ordy.toml` declares the forbid `no-lib`; the head moves `a.py` to `shop/core/a.py`, has `shop/core/ordy.toml`, which declares `no-lib` and an exception of it at line 10, and the root adds an exception of `core/reads` at line 20.
///
/// Expected behavior:
/// - `removed` of the local rule at the base's `shop/domain/ordy.toml` line 4;
/// - `added` of the root's exception of `core/reads`, which `domain/reads` stood as, at line 20;
/// - `added` of the local file's `reads`, at a path that the base lacks, at its line 1;
/// - `added` of the local exception, coded `no-lib`, which `domain/no-lib` stood as, at `shop/core/ordy.toml`'s line 10.
#[test]
fn an_exception_of_a_moved_unit_s_rule_is_listed_where_its_pair_s_rule_stood() -> Result<(), Fault>
{
    let base = files(
        "ordy.toml",
        shop(&[]),
        vec![(
            "shop/domain/ordy.toml",
            local(&["//lib/x.py"], vec![no_lib()], Vec::new()),
        )],
    )?;
    let root = [
        shop(&[]),
        vec![tables(
            "exceptions",
            vec![excepting(20, "core/reads", ("shop/core/a.py", "//lib"))],
        )],
    ]
    .concat();
    let aside = excepting(10, "no-lib", (".", "//lib/x.py"));
    let head = files(
        "ordy.toml",
        root,
        vec![(
            "shop/core/ordy.toml",
            local(&["//lib/x.py"], vec![no_lib()], vec![aside]),
        )],
    )?;
    let moves = [("shop/domain/a.py", "shop/core/a.py")];

    let (changes, _) = moved(
        &[&base],
        &head,
        (&["shop/domain/a.py"], &["shop/core/a.py"]),
        &moves,
    );

    let excepted = |code, place| one("added", code, Some("exceptions"), place);
    assert_eq!(
        said(&changes),
        [
            one(
                "removed",
                "//shop/domain",
                None,
                ("shop/domain/ordy.toml", 4)
            ),
            excepted("core/reads", ("ordy.toml", 20)),
            one(
                "added",
                "//shop/core",
                Some("reads"),
                ("shop/core/ordy.toml", 1)
            ),
            excepted("no-lib", ("shop/core/ordy.toml", 10)),
        ]
    );
    Ok(())
}

/// Units that the change names anew stood where their files did: a grant and an exception that the same change adds to them are listed beside the change of `name`.
///
/// Scenario: the units of `shop/*` stand on both, the head's named `s-*`; the tree holds `shop/domain/a.py`; `shop/domain/ordy.toml` reads `//lib/x.py` and declares the forbid `no-lib` on both, and the head's reads `//lib/y.py` too and adds an exception of `no-lib` at line 10.
///
/// Expected behavior:
/// - `changed` of the units' `name`, at line 3;
/// - `added` of `reads` at `shop/domain/ordy.toml`'s line 2, and of the exception at its line 10.
#[test]
fn units_named_anew_stood_where_their_files_did() -> Result<(), Fault> {
    let base = files(
        "ordy.toml",
        shop(&[]),
        vec![(
            "shop/domain/ordy.toml",
            local(&["//lib/x.py"], vec![no_lib()], Vec::new()),
        )],
    )?;
    let aside = excepting(10, "no-lib", (".", "//lib/x.py"));
    let head = files(
        "ordy.toml",
        shop(&[("name", text("s-*"))]),
        vec![(
            "shop/domain/ordy.toml",
            local(&["//lib/x.py", "//lib/y.py"], vec![no_lib()], vec![aside]),
        )],
    )?;
    let paths = &["shop/domain/a.py"][..];

    let (changes, _) = listed(&[&base], &head, (paths, paths));

    let file = "shop/domain/ordy.toml";
    assert_eq!(
        said(&changes),
        [
            one("changed", "//shop/*", Some("name"), ("ordy.toml", 3)),
            one("added", "//shop/domain", Some("reads"), (file, 2)),
            one("added", "no-lib", Some("exceptions"), (file, 10)),
        ]
    );
    Ok(())
}
