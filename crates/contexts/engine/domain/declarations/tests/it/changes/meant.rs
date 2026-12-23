// SPDX-License-Identifier: MIT OR Apache-2.0
//! What each side's key means, as that side's reader fills it in: a forbid's `when` by its own `direct`, a template's rule's likewise, a key that a `[[units]]` leaves out as its template's, every key of a template, its rule and a `[[units]]` written out at its default, and layers, whose order means and whose peers' does not (3.12 of `docs/spec/check.md`).

use ordy_declarations::{Fault, RuleFiles, Table, Value};

use super::defaults::EVERY;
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

/// A key of a template, of its rule and of a `[[units]]` written out at its default changes nothing, both ways: its points `loaded`, its name the parts that the `*` of the match stand for, and the default of every other key.
///
/// Scenario: the template `context`, giving the forbid `core-no-lib` from `core` to `//lib`, applied by the units of `shop/*`, and the units of `lib/*` on the levels `y` over `x`. One side writes out:
/// - in the template: `when = { layers = "loaded" }`, `open = false`, `exhaustive = false`, `mode = "hold"`, `possible = "report"`, `mechanisms = { reads = [every label] }` and `exceptions = { reads = 0 }`;
/// - in its rule: `tests = false` and `exceptions = 0`;
/// - in the units of `shop/*`: the same `when`, `open`, `exhaustive`, `mode`, `possible` and `mechanisms` as the template;
/// - in the units of `lib/*`: `when = { levels = "loaded" }` and `name = "*"`.
///
/// The other side writes none.
///
/// Expected behavior:
/// - no rule change, either way.
#[test]
fn keys_written_out_at_their_defaults_change_nothing() -> Result<(), Fault> {
    let inner = |key: &str, value: Value| Value::Table(table(30, &[(key, value)]));
    let structure = [
        ("when", inner("layers", text("loaded"))),
        ("open", Value::Boolean(false)),
        ("exhaustive", Value::Boolean(false)),
        ("mode", text("hold")),
        ("possible", text("report")),
        ("mechanisms", inner("reads", texts(31, &EVERY))),
    ];
    let configured = |written: bool| {
        let lib = [("match", text("lib/*")), ("levels", texts(21, &["y", "x"]))];
        let (mut lib, mut shop, mut rule) = (lib.to_vec(), Vec::new(), Vec::new());
        if written {
            lib.extend([
                ("when", inner("levels", text("loaded"))),
                ("name", text("*")),
            ]);
            shop.extend(structure.iter().cloned());
            rule.extend([
                ("tests", Value::Boolean(false)),
                ("exceptions", Value::Whole(0)),
            ]);
        }
        let mut keys = shop.clone();
        if written {
            keys.push(("exceptions", inner("reads", Value::Whole(0))));
        }
        let rule = forbid(2, "core-no-lib", (text("core"), text("//lib")), &rule);
        context((&keys, vec![rule]), &shop, vec![table(20, &lib)])
    };
    let (bare, written) = (configured(false)?, configured(true)?);

    assert_eq!(said(&checked(&[&bare], &written)), []);
    assert_eq!(said(&checked(&[&written], &bare)), []);
    Ok(())
}

/// Layers reordered are changed, as levels are, and the peers of a layer written in another order are not: they are a set.
///
/// Scenario: the units of `shop/*` at line 1 have, at line 3, the layer `api` over the peers `core` and `infra`; the head writes the peers as `infra` and `core`, and then puts them over `api`.
///
/// Expected behavior:
/// - the peers written in another order: no rule change;
/// - the layers reordered: `changed` of `layers`, at line 3, coded `//shop/*`.
#[test]
fn layers_reordered_are_changed_and_peers_reordered_are_not() -> Result<(), Fault> {
    let configured = |layers: Vec<Value>| {
        let layers = Value::List(layers.into_iter().map(|layer| (3, layer)).collect());
        let keys = [("match", text("shop/*")), ("layers", layers)];
        files(
            "ordy.toml",
            vec![tables("units", vec![table(1, &keys)])],
            Vec::new(),
        )
    };
    let peers = |one: &str, other: &str| Value::List(vec![(3, text(one)), (3, text(other))]);
    let base = configured(vec![text("api"), peers("core", "infra")])?;
    let swapped = configured(vec![text("api"), peers("infra", "core")])?;
    let reordered = configured(vec![peers("core", "infra"), text("api")])?;

    assert_eq!(said(&checked(&[&base], &swapped)), []);
    assert_eq!(
        said(&checked(&[&base], &reordered)),
        [one("changed", "//shop/*", Some("layers"), ("ordy.toml", 3))]
    );
    Ok(())
}
