// SPDX-License-Identifier: MIT OR Apache-2.0
//! What each side's key means, as that side's reader fills it in: a forbid's `when` by its own `direct`, a template's rule's likewise, a key that a `[[units]]` leaves out as its template's, and the points and the name of a `[[units]]` written out at their defaults (3.12 of `docs/spec/check.md`).

use ordy_declarations::{Fault, RuleFiles, Table, Value};

use super::{checked, entry, files, forbid, one, said, table, tables, text, texts};

/// Returns the configuration whose template `context`, at line 1, states `keys` and gives `rules`, applied by the units of `shop/*` at line 10, which state `unit` after their match and their template, beside the `[[units]]` of `others`.
fn context(
    (keys, rules): (&[(&str, Value)], Vec<Table>),
    unit: &[(&str, Value)],
    others: Vec<Table>,
) -> Result<RuleFiles, Fault> {
    let mut template = table(1, keys);
    if !rules.is_empty() {
        template.entries.push(tables("forbid", rules));
    }
    let templates = Table {
        line: 1,
        entries: vec![entry("context", 1, Value::Table(template))],
    };
    let mut applying = vec![("match", text("shop/*")), ("template", text("context"))];
    applying.extend(unit.iter().cloned());
    let units = [vec![table(10, &applying)], others].concat();
    let entries = vec![
        entry("templates", 1, Value::Table(templates)),
        tables("units", units),
    ];
    files("ordy.toml", entries, Vec::new())
}

/// A forbid's `when` left out means what its own side's `direct` makes it, `mentioned` with `direct = true` and `loaded` without, so that `when` is named where what it means changes, and not where it does not.
///
/// Scenario: the forbid `domain-no-infra` at line 1, from `shop/domain` to `shop/infra`, whose keys from line 5 are:
/// - `direct = true` and `when = "mentioned"` on the base, and none on the head, which loads;
/// - `direct = true` on the base, so `mentioned`, and `when = "loaded"` on the head;
/// - `direct = true` and `when = "loaded"` on the base, and none on the head, which loads too;
/// - none on the base, which loads, and `direct = true` and `when = "mentioned"` on the head.
///
/// Expected behavior:
/// - the first: `changed` of `direct` and of `when`, each at the head's table, line 1;
/// - the second: `changed` of `direct` at line 1, and of `when` at line 5;
/// - the third: `changed` of `direct` alone, at line 1;
/// - the fourth: `changed` of `direct` at line 5, and of `when` at line 6.
#[test]
fn a_forbid_s_when_left_out_means_what_its_own_side_s_direct_makes_it() -> Result<(), Fault> {
    let configured = |more: &[(&str, Value)]| {
        let sets = (text("shop/domain"), text("shop/infra"));
        let rule = forbid(1, "domain-no-infra", sets, more);
        files("ordy.toml", vec![tables("forbid", vec![rule])], Vec::new())
    };
    let compared = |base: &[(&str, Value)], head: &[(&str, Value)]| -> Result<_, Fault> {
        Ok(said(&checked(&[&configured(base)?], &configured(head)?)))
    };
    let changed = |keys: &[(&str, u32)]| -> Vec<_> {
        let each = keys.iter().map(|(key, line)| {
            one(
                "changed",
                "domain-no-infra",
                Some(key),
                ("ordy.toml", *line),
            )
        });
        each.collect()
    };
    let direct = || ("direct", Value::Boolean(true));
    let when = |point: &str| ("when", text(point));

    assert_eq!(
        compared(&[direct(), when("mentioned")], &[])?,
        changed(&[("direct", 1), ("when", 1)])
    );
    assert_eq!(
        compared(&[direct()], &[when("loaded")])?,
        changed(&[("direct", 1), ("when", 5)])
    );
    assert_eq!(
        compared(&[direct(), when("loaded")], &[])?,
        changed(&[("direct", 1)])
    );
    assert_eq!(
        compared(&[], &[direct(), when("mentioned")])?,
        changed(&[("direct", 5), ("when", 6)])
    );
    Ok(())
}

/// A template's rule's `when` left out means what its own `direct` makes it, as a forbid's does.
///
/// Scenario: the template `context`, applied by the units of `shop/*`, gives the forbid `core-no-lib` at line 2, from `core` to `//lib`, with `direct = true` and `when = "mentioned"` on the base; the head drops both.
///
/// Expected behavior:
/// - `changed` of `direct` and of `when`, each coded `//shop/*` at the head's table, line 2.
#[test]
fn a_template_rule_s_when_left_out_means_what_its_own_direct_makes_it() -> Result<(), Fault> {
    let configured = |more: &[(&str, Value)]| {
        let rule = forbid(2, "core-no-lib", (text("core"), text("//lib")), more);
        context((&[], vec![rule]), &[], Vec::new())
    };
    let base = configured(&[
        ("direct", Value::Boolean(true)),
        ("when", text("mentioned")),
    ])?;
    let head = configured(&[])?;

    assert_eq!(
        said(&checked(&[&base], &head)),
        [
            one("changed", "//shop/*", Some("direct"), ("ordy.toml", 2)),
            one("changed", "//shop/*", Some("when"), ("ordy.toml", 2)),
        ]
    );
    Ok(())
}

/// A key that a `[[units]]` leaves out is its template's: a unit that held, and holds by its template now, is not changed, and neither is one that reported, and reports by its template now; a unit that held and reports by its template now is.
///
/// Scenario: the template `context`, its `mode` at line 2, applied by the units of `shop/*` at line 10, whose `mode` is at line 13:
/// - the base's template reports and its units hold; the head's template holds and its units state no `mode`;
/// - both templates report, and the base's units state `mode = "report"`, the head's none;
/// - the base's template reports and its units hold, and the head's units state no `mode`.
///
/// Expected behavior:
/// - the first: `changed` of the template's `mode` alone, at line 2, coded `//shop/*`;
/// - the second: no rule change;
/// - the last: `changed` of the units' `mode`, at their table's line 10.
#[test]
fn a_key_that_units_leave_out_is_their_template_s() -> Result<(), Fault> {
    let configured = |template: &str, unit: &[(&str, Value)]| {
        context((&[("mode", text(template))], Vec::new()), unit, Vec::new())
    };
    let compared = |base: RuleFiles, head: RuleFiles| said(&checked(&[&base], &head));
    let mode = |word: &str| [("mode", text(word))];

    assert_eq!(
        compared(
            configured("report", &mode("hold"))?,
            configured("hold", &[])?
        ),
        [one("changed", "//shop/*", Some("mode"), ("ordy.toml", 2))]
    );
    assert_eq!(
        compared(
            configured("report", &mode("report"))?,
            configured("report", &[])?
        ),
        []
    );
    assert_eq!(
        compared(
            configured("report", &mode("hold"))?,
            configured("report", &[])?
        ),
        [one("changed", "//shop/*", Some("mode"), ("ordy.toml", 10))]
    );
    Ok(())
}

/// The points of a template and of a `[[units]]`, and a `[[units]]`'s name, written out at their defaults change nothing, both ways: `loaded`, and the parts that the `*` of the match stand for.
///
/// Scenario: the template `context`, applied by the units of `shop/*`, and the units of `lib/*` on the levels `y` over `x`; one side writes out `when = { layers = "loaded" }` in the template and in the units of `shop/*`, and `when = { levels = "loaded" }` and `name = "*"` in the units of `lib/*`; the other writes none.
///
/// Expected behavior:
/// - no rule change, either way.
#[test]
fn points_and_a_name_written_out_at_their_defaults_change_nothing() -> Result<(), Fault> {
    let when = |key: &str| ("when", Value::Table(table(30, &[(key, text("loaded"))])));
    let configured = |written: bool| {
        let lib = [("match", text("lib/*")), ("levels", texts(21, &["y", "x"]))];
        let mut lib = lib.to_vec();
        let mut shop = Vec::new();
        if written {
            lib.extend([when("levels"), ("name", text("*"))]);
            shop.push(when("layers"));
        }
        let keys = shop.clone();
        context((&keys, Vec::new()), &shop, vec![table(20, &lib)])
    };
    let (bare, written) = (configured(false)?, configured(true)?);

    assert_eq!(said(&checked(&[&bare], &written)), []);
    assert_eq!(said(&checked(&[&written], &bare)), []);
    Ok(())
}
