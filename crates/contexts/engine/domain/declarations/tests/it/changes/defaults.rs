// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a declaration means, not what it spells: a key at its default is the key left out, both ways; a key that the head drops away from its default, and levels reordered, are changed; and a path is compared as the documents resolve it, a `[[units]]`'s from its text alone (3.12 of `docs/spec/check.md`).

use ordy_declarations::{Fault, Value};

use super::{checked, files, forbid, one, said, table, tables, templated, text, texts, units};

/// The labels of every mechanism, as `mechanisms` writes them.
pub(super) const EVERY: [&str; 8] = [
    "import statement",
    "parent package",
    "conftest",
    "string",
    "declared",
    "basedir",
    "discovery",
    "child program",
];

/// A key that one side states at its default and the other leaves out changes nothing, both ways.
///
/// Scenario: the base's forbid `keep-a` states `mode = "hold"`, and `keep-b` states nothing more; the head's `keep-a` states no `mode`, and its `keep-b` states `possible = "report"`, `direct = false` and `mechanisms` of every label.
///
/// Expected behavior:
/// - no rule change.
#[test]
fn a_key_at_its_default_is_the_key_left_out_both_ways() -> Result<(), Fault> {
    let sets = || (text("shop/domain"), text("shop/infra"));
    let base = files(
        "ordy.toml",
        vec![tables(
            "forbid",
            vec![
                forbid(1, "keep-a", sets(), &[("mode", text("hold"))]),
                forbid(10, "keep-b", sets(), &[]),
            ],
        )],
        Vec::new(),
    )?;
    let more = [
        ("possible", text("report")),
        ("direct", Value::Boolean(false)),
        ("mechanisms", texts(16, &EVERY)),
    ];
    let head = files(
        "ordy.toml",
        vec![tables(
            "forbid",
            vec![
                forbid(1, "keep-a", sets(), &[]),
                forbid(10, "keep-b", sets(), &more),
            ],
        )],
        Vec::new(),
    )?;

    assert_eq!(said(&checked(&[&base], &head)), []);
    Ok(())
}

/// A key that one side leaves out and the other states away from its default is changed, both ways.
///
/// Scenario: the base's forbid `keep-a` states `mode = "report"`; the head's states no `mode`, so holds; the head's `keep-b` states `possible = "hold"` and `direct = true`, which the base's leaves out.
///
/// Expected behavior:
/// - `changed` of `keep-a`'s `mode`, at its table's line 1 on the head, which states none;
/// - `changed` of `keep-b`'s `possible` at line 14 and its `direct` at line 15.
#[test]
fn a_key_left_out_against_one_away_from_its_default_is_changed() -> Result<(), Fault> {
    let sets = || (text("shop/domain"), text("shop/infra"));
    let base = files(
        "ordy.toml",
        vec![tables(
            "forbid",
            vec![
                forbid(1, "keep-a", sets(), &[("mode", text("report"))]),
                forbid(10, "keep-b", sets(), &[]),
            ],
        )],
        Vec::new(),
    )?;
    let more = [("possible", text("hold")), ("direct", Value::Boolean(true))];
    let head = files(
        "ordy.toml",
        vec![tables(
            "forbid",
            vec![
                forbid(1, "keep-a", sets(), &[]),
                forbid(10, "keep-b", sets(), &more),
            ],
        )],
        Vec::new(),
    )?;

    assert_eq!(
        said(&checked(&[&base], &head)),
        [
            one("changed", "keep-a", Some("mode"), ("ordy.toml", 1)),
            one("changed", "keep-b", Some("possible"), ("ordy.toml", 14)),
            one("changed", "keep-b", Some("direct"), ("ordy.toml", 15)),
        ]
    );
    Ok(())
}

/// A key that the head drops is changed, and levels reordered are changed: an order of levels is no set.
///
/// Scenario: the base's units of `shop/*` have the layers `api` over `core` and are `exhaustive`, and those of `lib/*` stand on the levels `y` over `x`; the head's `shop/*` drop `exhaustive`, and its `lib/*` stand on `x` over `y`.
///
/// Expected behavior:
/// - `changed` of `exhaustive`, at the head's table's line 1, coded `//shop/*`;
/// - `changed` of `levels`, at line 12, coded `//lib/*`.
#[test]
fn a_key_that_the_head_drops_and_levels_reordered_are_changed() -> Result<(), Fault> {
    let configured = |exhaustive: bool, levels: &[&str]| {
        let mut shop = vec![
            ("match", text("shop/*")),
            ("layers", texts(3, &["api", "core"])),
        ];
        if exhaustive {
            shop.push(("exhaustive", Value::Boolean(true)));
        }
        let lib = [("match", text("lib/*")), ("levels", texts(12, levels))];
        files(
            "ordy.toml",
            vec![tables("units", vec![table(1, &shop), table(10, &lib)])],
            Vec::new(),
        )
    };
    let base = configured(true, &["y", "x"])?;
    let head = configured(false, &["x", "y"])?;

    assert_eq!(
        said(&checked(&[&base], &head)),
        [
            one("changed", "//shop/*", Some("exhaustive"), ("ordy.toml", 1)),
            one("changed", "//lib/*", Some("levels"), ("ordy.toml", 12)),
        ]
    );
    Ok(())
}

/// A path is compared as the documents resolve it, from each unit's folder: `..` and `../` are one, and so are `../domain` and `../domain/`, and `a.py` and `./a.py`.
///
/// Scenario: a template that reads `..` against one that reads `../`; and units of `shop/*` that read `../domain` and publish `a.py` against units that read `../domain/` and publish `./a.py`.
///
/// Expected behavior:
/// - no rule change of either.
#[test]
fn a_path_is_compared_as_the_documents_resolve_it() -> Result<(), Fault> {
    let template = |reads| {
        files(
            "ordy.toml",
            templated(&[("reads", text(reads))], "client"),
            Vec::new(),
        )
    };
    let shop = |reads, publishes| {
        let more = [("publishes", texts(4, &[publishes]))];
        files(
            "ordy.toml",
            vec![tables("units", vec![units(1, &[reads], &more)])],
            Vec::new(),
        )
    };

    assert_eq!(said(&checked(&[&template("..")?], &template("../")?)), []);
    assert_eq!(
        said(&checked(
            &[&shop("../domain", "a.py")?],
            &shop("../domain/", "./a.py")?
        )),
        []
    );
    Ok(())
}

/// A path of a `[[units]]` is read from its text alone, against each unit's folder: a trailing `/` or `/.` changes nothing however far it climbs, and one that climbs further, into a folder of whatever name, is another path.
///
/// Scenario: the units of `a/b/c/d/e/f/g/h/i/*` read `../../../../../../../../..`, nine parts up, and on the head the same with a trailing `/`, or with `/.`; and the units of `shop/*` read `../infra`, and on the head `../../ordy-unit-7/infra`.
///
/// Expected behavior:
/// - of the trailing `/` and `/.`: no rule change;
/// - of the folder climbed into: `added` of `reads` at line 3, coded `//shop/*`.
#[test]
fn a_path_of_units_is_read_from_its_text_alone() -> Result<(), Fault> {
    let deep = |reads: &str| {
        let keys = [
            ("match", text("a/b/c/d/e/f/g/h/i/*")),
            ("reads", texts(3, &[reads])),
        ];
        let units = tables("units", vec![table(1, &keys)]);
        files("ordy.toml", vec![units], Vec::new())
    };
    let shop = |reads: &str| {
        let units = tables("units", vec![units(1, &[reads], &[])]);
        files("ordy.toml", vec![units], Vec::new())
    };
    let up = "../../../../../../../../..";

    assert_eq!(said(&checked(&[&deep(up)?], &deep(&format!("{up}/"))?)), []);
    assert_eq!(
        said(&checked(&[&deep(up)?], &deep(&format!("{up}/."))?)),
        []
    );
    assert_eq!(
        said(&checked(
            &[&shop("../infra")?],
            &shop("../../ordy-unit-7/infra")?
        )),
        [one("added", "//shop/*", Some("reads"), ("ordy.toml", 3))]
    );
    Ok(())
}
