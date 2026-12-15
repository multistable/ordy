// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a `[[units]]` may state beside its template: each key that tightens the template's value read, each that loosens it refused (14.2 of `docs/spec/rules.md`).

use ordy_declarations::{Value, read};

use super::{table, text, texts, top};

/// A `[[units]]` may state a key beside its template only where it tightens the template's value, stated or left at its default: each loosening is refused, naming the template's value, and each tightening is read, the unit's value standing; a unit's words stand beside its template's.
///
/// Scenario: one key at a time, a `[[units]]` of `shop/*` beside the template `context`: `mode = "report"` beside none, and `mode = "hold"` beside `report`; `possible = "report"` beside `hold`, and `"hold"` beside none; `when.layers = "at-import"` beside none, and `"mentioned"` beside `"loaded"`; `mechanisms.layers` of `import statement` beside none, and of `import statement` and `string` beside `import statement`; `open = true` beside none, and `false` beside `true`; `exhaustive = false` beside `true`, and `true` beside a table that excepts `extra`; `why.layers` beside the template's; and `why.reads` and `fix.reads` beside the template's, on a head of `shop/sales/a.py`.
///
/// Expected behavior:
/// - each loosening is refused at its line, naming its key and what the template says: `hold`, `hold`, `loaded`, `every mechanism`, `false` and `true`;
/// - each tightening is read: the mode `hold`, then `hold` with possible breaches, the point `mentioned`, the two mechanisms, a closed unit, an exhaustive one excepting nothing, and the unit's own words, which `sales/reads` takes too.
#[test]
fn a_units_may_tighten_its_template_and_never_loosen_it() {
    let applied = |mine: (&str, Value), theirs: Option<(&str, Value)>| {
        let held = [("match", text("shop/*")), ("template", text("context"))];
        let units = table(2, &[held.as_slice(), &[mine]].concat());
        let template = table(50, theirs.as_slice());
        read(&top(vec![units], vec![("context", template)]), "ordy.toml")
    };
    let words = |line, key: &str, value: &str| {
        format!(
            "Line {line}: `{key}` loosens the template `context`, which says `{value}`, stated or by default. A `[[units]]` may only tighten its template: write what holds as much at least, or take the key out."
        )
    };
    let keyed = |key: &str, line, inner: &str, value: Value| {
        (key.to_owned(), Value::Table(table(line, &[(inner, value)])))
    };
    let refused = |mine: (&str, Value), theirs| {
        applied(mine, theirs).map_or_else(|fault| fault.to_string(), |_| String::new())
    };
    let labels =
        |line, labels: &[&str]| keyed("mechanisms", line, "layers", texts(line + 1, labels));
    let (mechanisms, held_mechanisms) = (
        labels(4, &["import statement"]),
        labels(51, &["import statement"]),
    );
    let except = Value::Table(table(51, &[("except", texts(52, &["extra"]))]));
    let (early, late) = (
        keyed("when", 4, "layers", text("at-import")),
        keyed("when", 4, "layers", text("mentioned")),
    );

    let loosened = [
        refused(("mode", text("report")), None),
        refused(
            ("possible", text("report")),
            Some(("possible", text("hold"))),
        ),
        refused((&early.0, early.1), None),
        refused((&mechanisms.0, mechanisms.1.clone()), None),
        refused(("open", Value::Boolean(true)), None),
        refused(
            ("exhaustive", Value::Boolean(false)),
            Some(("exhaustive", Value::Boolean(true))),
        ),
    ];
    let units = |mine: (&str, Value), theirs| {
        let declarations = applied(mine, theirs).unwrap();
        declarations.units.into_iter().next().unwrap()
    };
    let mode = units(("mode", text("hold")), Some(("mode", text("report")))).mode;
    let possible = units(("possible", text("hold")), None).mode;
    let loaded = Value::Table(table(51, &[("layers", text("loaded"))]));
    let point = units((&late.0, late.1), Some(("when", loaded))).when_layers;
    let wider = labels(4, &["import statement", "string"]);
    let labelled = units(
        (&wider.0, wider.1),
        Some((&held_mechanisms.0, held_mechanisms.1)),
    )
    .mechanisms;
    let open = units(
        ("open", Value::Boolean(false)),
        Some(("open", Value::Boolean(true))),
    )
    .open;
    let exhaustive = units(
        ("exhaustive", Value::Boolean(true)),
        Some(("exhaustive", except)),
    )
    .exhaustive;
    let why = |line| {
        keyed(
            "why",
            line,
            "layers",
            text(if line == 4 { "mine" } else { "theirs" }),
        )
    };
    let worded = units((&why(4).0, why(4).1), Some((&why(51).0, why(51).1)))
        .why
        .layers;
    let reads = |line, said: &str| Value::Table(table(line, &[("reads", text(said))]));
    let both = [("why", reads(4, "mine")), ("fix", reads(5, "mine"))];
    let theirs = table(
        50,
        &[("why", reads(51, "theirs")), ("fix", reads(52, "theirs"))],
    );
    let held = [("match", text("shop/*")), ("template", text("context"))];
    let own = table(2, &[held.as_slice(), both.as_slice()].concat());
    let declarations = read(&top(vec![own], vec![("context", theirs)]), "ordy.toml").unwrap();
    let applied = declarations.units.first().unwrap();
    let paths = ["shop/sales/a.py"];
    let resolved = ordy_declarations::resolve(&declarations, &paths);
    let closed = resolved
        .rules
        .iter()
        .find(|rule| rule.rule.id == "sales/reads")
        .unwrap();

    assert_eq!(
        loosened,
        [
            words(5, "units[1].mode", "hold"),
            words(5, "units[1].possible", "hold"),
            words(5, "units[1].when.layers", "loaded"),
            words(5, "units[1].mechanisms.layers", "every mechanism"),
            words(5, "units[1].open", "false"),
            words(5, "units[1].exhaustive", "true"),
        ]
    );
    assert_eq!(
        (mode, possible),
        (rules::Mode::Hold, rules::Mode::HoldPossible)
    );
    assert_eq!(point, Some(graph::Point::Mentioned));
    assert_eq!(labelled.layers, ["import statement", "string"]);
    assert_eq!((open, exhaustive), (false, Some(Vec::new())));
    assert_eq!(worded.as_deref(), Some("mine"));
    assert_eq!(
        (applied.why.reads.as_deref(), applied.fix.reads.as_deref()),
        (Some("mine"), Some("mine"))
    );
    assert_eq!(
        (closed.why.as_deref(), closed.fix.as_deref()),
        (Some("mine"), Some("mine"))
    );
}

/// A template holds no key of `levels`, since a template makes no rule of levels: its `when.levels` and its `exceptions.levels` are refused as keys that their tables do not hold, and its `mode` never reaches the rule of levels; and a `[[units]]` that applies it states its own `when.levels` freely, with no template's value to tighten.
///
/// Scenario: a `[[units]]` of `shop/*` with `levels` of `sales` over `billing` applies the template `context`, which states nothing, and states `when.levels = "at-import"`; then the template states `when.levels = "mentioned"` on line 52; then `exceptions.levels = 1` on line 52; then `mode = "report"`, on a head of `sales` and `billing`.
///
/// Expected behavior:
/// - the first is read, its point of levels `at-import`;
/// - the second is refused for the key `templates.context.when.levels`, the nearest `templates.context.when.layers`;
/// - the third for `templates.context.exceptions.levels`, the nearest `templates.context.exceptions.layers`;
/// - with the template's `mode = "report"`, `billing/levels` holds, and `billing/reads` and `billing/publishes` report.
#[test]
fn a_template_holds_no_key_of_levels_and_a_unit_states_them_freely() {
    let levels = Value::List(vec![(4, text("sales")), (4, text("billing"))]);
    let units = table(
        2,
        &[
            ("match", text("shop/*")),
            ("template", text("context")),
            ("levels", levels),
            (
                "when",
                Value::Table(table(5, &[("levels", text("at-import"))])),
            ),
        ],
    );
    let early = top(vec![units.clone()], vec![("context", table(50, &[]))]);
    let stated = table(
        50,
        &[(
            "when",
            Value::Table(table(51, &[("levels", text("mentioned"))])),
        )],
    );
    let held = top(vec![units.clone()], vec![("context", stated)]);
    let limited = table(
        50,
        &[(
            "exceptions",
            Value::Table(table(51, &[("levels", Value::Whole(1))])),
        )],
    );
    let limited = top(vec![units.clone()], vec![("context", limited)]);
    let reporting = top(
        vec![units],
        vec![("context", table(50, &[("mode", text("report"))]))],
    );

    let read_early = read(&early, "ordy.toml").unwrap();
    let refused =
        read(&held, "ordy.toml").map_or_else(|fault| fault.to_string(), |_| String::new());
    let refused_limit =
        read(&limited, "ordy.toml").map_or_else(|fault| fault.to_string(), |_| String::new());
    let paths = ["shop/sales/a.py", "shop/billing/b.py"];
    let made = ordy_declarations::resolve(&read(&reporting, "ordy.toml").unwrap(), &paths);
    let modes: Vec<(&str, rules::Mode)> = made
        .rules
        .iter()
        .filter(|rule| rule.rule.id.starts_with("billing/"))
        .map(|rule| (rule.rule.id.as_str(), rule.mode))
        .collect();

    let point = read_early.units.first().and_then(|units| units.when_levels);
    assert_eq!(point, Some(graph::Point::AtImport));
    assert_eq!(
        refused,
        "Line 52: No key of a unit's `when` is `templates.context.when.levels`. The nearest is `templates.context.when.layers`."
    );
    assert_eq!(
        refused_limit,
        "Line 52: No key of a template's `exceptions` is `templates.context.exceptions.levels`. The nearest is `templates.context.exceptions.layers`."
    );
    assert_eq!(
        modes,
        [
            ("billing/levels", rules::Mode::Hold),
            ("billing/publishes", rules::Mode::Report),
            ("billing/reads", rules::Mode::Report)
        ]
    );
}
