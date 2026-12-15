// SPDX-License-Identifier: MIT OR Apache-2.0
//! A template read and applied: what it gives each unit of a `[[units]]` that applies it, the rules that it gives each unit, what of it names nothing in every unit, and the refusals of its text (section 14 of `docs/spec/rules.md`, sections 3 and 5 of `docs/spec/documents.md`).

use ordy_declarations::{Emptied, Entry, Of, Says, Table, Value, read, resolve};
use rules::Form;

/// Returns the text `text` as a value.
fn text(text: &str) -> Value {
    Value::Text(text.to_owned())
}

/// Returns the texts `texts` as an array, each on line `line`.
fn texts(line: u32, texts: &[&str]) -> Value {
    Value::List(texts.iter().map(|each| (line, text(each))).collect())
}

/// Returns the table at `line` that holds `keys`, each on the line after the last.
fn table(line: u32, keys: &[(&str, Value)]) -> Table {
    let entries = keys
        .iter()
        .zip(line + 1..)
        .map(|((key, value), line)| Entry {
            key: (*key).to_owned(),
            line,
            value: value.clone(),
        });
    Table {
        line,
        entries: entries.collect(),
    }
}

/// Returns the configuration whose top holds one `[[units]]` for each of `units`, in order, each at its line, and, on line 40, the templates `templates`, each a name and a table at its line.
fn top(units: Vec<Table>, templates: Vec<(&str, Table)>) -> Table {
    let items = units
        .into_iter()
        .map(|unit| (unit.line, Value::Table(unit)));
    let declared: Vec<Entry> = templates
        .into_iter()
        .map(|(name, template)| Entry {
            key: name.to_owned(),
            line: template.line,
            value: Value::Table(template),
        })
        .collect();
    let templates = Table {
        line: 40,
        entries: declared,
    };
    table(
        1,
        &[
            ("units", Value::List(items.collect())),
            ("templates", Value::Table(templates)),
        ],
    )
}

/// Returns why `document` is refused; nothing where it is read.
fn refused(document: &Table) -> String {
    read(document, "ordy.toml").map_or_else(|fault| fault.to_string(), |_| String::new())
}

/// The paths of a head: two packages of `shop`, a module beside them, and a file outside.
const PATHS: [&str; 8] = [
    "shop/__init__.py",
    "shop/billing/domain/ledger.py",
    "shop/billing/extra/notes.py",
    "shop/sales/__init__.py",
    "shop/sales/api.py",
    "shop/sales/domain/__init__.py",
    "shop/sales/domain/order.py",
    "shop/util.py",
];

/// The template `context` at line 50: the layers `api` over `domain`, `reads` of `../kernel`, a limit of 2 for `reads`, and at line 60 a forbid `domain-names-no-api` from `domain` to `api.py`, a module by its file, with `direct = true` and a limit of 1.
fn context() -> Table {
    let given = table(
        60,
        &[
            ("id", text("domain-names-no-api")),
            ("from", text("domain")),
            ("to", text("api.py")),
            ("direct", Value::Boolean(true)),
            ("exceptions", Value::Whole(1)),
        ],
    );
    table(
        50,
        &[
            ("layers", texts(51, &["api", "domain"])),
            ("reads", texts(52, &["../kernel"])),
            (
                "exceptions",
                Value::Table(table(53, &[("reads", Value::Whole(2))])),
            ),
            ("forbid", Value::List(vec![(60, Value::Table(given))])),
        ],
    )
}

/// A template gives each unit of a `[[units]]` that applies it its keys beside the table's own, its texts first, and gives each unit its rules, each named `<unit>/<id>`, read from the unit and declared at the rule's line; what of its texts names nothing in every unit is a finding of the template.
///
/// Scenario: `shop/*` applies the template `context` and reads `..` of its own, on a head of `billing`, `sales` and the module `util`.
///
/// Expected behavior:
/// - the `[[units]]` holds the template's layers, and reads `../kernel`, the template's, before `..`; the template states its layers and one text of `reads`, and is told of by `//shop/*`;
/// - the template's rule has the limit 1, and the template the limit 2 for `reads`;
/// - each of `billing`, `sales` and `util` has the rule `<unit>/domain-names-no-api`, declared at line 60, `sales`'s from `shop/sales/domain` to `shop/sales/api.py`; `sales/layers/domain` is declared at the `[[units]]`'s line, 2;
/// - `../kernel` names nothing in any unit: one finding, of the template's line, 50, by `//shop/*`, which empties its key.
#[test]
fn a_template_gives_each_unit_its_keys_and_its_rules_named_by_the_unit() {
    let units = table(
        2,
        &[
            ("match", text("shop/*")),
            ("template", text("context")),
            ("reads", texts(5, &[".."])),
        ],
    );
    let declarations = read(&top(vec![units], vec![("context", context())]), "ordy.toml").unwrap();

    let made = resolve(&declarations, &PATHS);

    let units = declarations.units.first().unwrap();
    let inherited = units.inherited.as_ref().unwrap();
    let layers: Vec<&String> = units
        .layers
        .iter()
        .flat_map(|level| &level.members)
        .collect();
    assert_eq!(layers, ["api", "domain"]);
    assert_eq!(units.reads, ["../kernel", ".."]);
    assert_eq!(
        (
            inherited.name.as_str(),
            inherited.place.line,
            inherited.code.as_str()
        ),
        ("context", 50, "//shop/*")
    );
    assert_eq!((inherited.layers, inherited.reads), (true, 1));
    let template = declarations.templates.first().unwrap();
    assert_eq!(
        (template.given.first().unwrap().limit, template.limits.reads),
        (1, 2)
    );
    let given: Vec<(&str, Option<u32>)> = made
        .rules
        .iter()
        .filter(|rule| rule.rule.id.ends_with("/domain-names-no-api"))
        .map(|rule| {
            (
                rule.rule.id.as_str(),
                rule.place.as_ref().map(|place| place.line),
            )
        })
        .collect();
    assert_eq!(
        given,
        [
            ("billing/domain-names-no-api", Some(60)),
            ("sales/domain-names-no-api", Some(60)),
            ("util/domain-names-no-api", Some(60))
        ]
    );
    let sales = made
        .rules
        .iter()
        .find(|rule| rule.rule.id == "sales/domain-names-no-api")
        .unwrap();
    let Form::Forbid { subject, to, .. } = &sales.rule.form else {
        panic!("{sales:?}");
    };
    assert_eq!(
        (subject.set.to_string(), to.to_string()),
        (
            "//shop/sales/domain".to_owned(),
            "//shop/sales/api.py".to_owned()
        )
    );
    let layer = made
        .rules
        .iter()
        .find(|rule| rule.rule.id == "sales/layers/domain")
        .unwrap();
    assert_eq!(layer.place.as_ref().map(|place| place.line), Some(2));
    let found: Vec<(u32, &str, &Says, Emptied)> = made
        .found
        .iter()
        .map(|found| {
            (
                found.place.line,
                found.code.as_str(),
                &found.says,
                found.alone,
            )
        })
        .collect();
    let kernel = Says::MatchesNothing(Of::Reads, "//shop/kernel".to_owned());
    assert_eq!(found, [(50, "//shop/*", &kernel, Emptied::Key)]);
}

/// A part of a template that some of the units applying it lack is no finding, and one that all of them lack is one finding of the template, read across every `[[units]]` that applies it.
///
/// Scenario: `shop/sales` and `shop/billing` each apply a template whose layers are `api`, which `sales` alone holds, and `ghost`, which neither does, whose rule at line 60 forbids `extra`, which `billing` alone holds, and `ghost/x`, which neither does, and whose rule at line 70 is from `ghost` alone.
///
/// Expected behavior:
/// - the findings are of the template's line, 50, by `//shop/billing, //shop/sales`: the layer `ghost`, which empties its level, echoed from both; of the rule's line, 60, by the same: `ghost/x`, which empties nothing; and of line 70: `ghost`, which empties its key, the rule's `from`;
/// - `api` and `extra` are no finding.
#[test]
fn a_part_that_some_units_lack_is_no_finding_and_one_that_all_lack_is_one() {
    let given = table(
        60,
        &[
            ("id", text("apart")),
            ("from", text(".")),
            ("to", texts(63, &["extra", "ghost/x"])),
        ],
    );
    let lone = table(
        70,
        &[
            ("id", text("lone")),
            ("from", text("ghost")),
            ("to", text("..")),
        ],
    );
    let template = table(
        50,
        &[
            ("layers", texts(51, &["api", "ghost"])),
            (
                "forbid",
                Value::List(vec![(60, Value::Table(given)), (70, Value::Table(lone))]),
            ),
        ],
    );
    let applying = |line: u32, home: &str| {
        table(
            line,
            &[("match", text(home)), ("template", text("context"))],
        )
    };
    let units = vec![applying(2, "shop/sales"), applying(10, "shop/billing")];
    let declarations = read(&top(units, vec![("context", template)]), "ordy.toml").unwrap();

    let made = resolve(&declarations, &PATHS);

    let found: Vec<(u32, &str, &Says, Emptied)> = made
        .found
        .iter()
        .map(|found| {
            (
                found.place.line,
                found.code.as_str(),
                &found.says,
                found.alone,
            )
        })
        .collect();
    let code = "//shop/billing, //shop/sales";
    let ghost = Says::MatchesNothing(
        Of::Layer,
        "//shop/billing/ghost, //shop/sales/ghost".to_owned(),
    );
    let lone = Says::MatchesNothing(
        Of::Rule,
        "//shop/billing/ghost, //shop/sales/ghost".to_owned(),
    );
    let ghost_x = Says::MatchesNothing(
        Of::Rule,
        "//shop/billing/ghost/x, //shop/sales/ghost/x".to_owned(),
    );
    assert_eq!(
        found,
        [
            (50, code, &ghost, Emptied::Level),
            (60, code, &ghost_x, Emptied::Nothing),
            (70, code, &lone, Emptied::Key)
        ]
    );
}

/// A layer that names nothing empties its level where no other of its level names something, so that its fix takes the level out; nothing where one does; and `layers` where none of any level does.
///
/// Scenario: `shop/*` has the layers `domain`, then the peers `api` and `ghost`, then a table whose `open` holds `nothing` alone; only `sales` holds `api`, and no unit holds `ghost` or `nothing`; then, again, with the layers `ghost` and `nothing` alone.
///
/// Expected behavior:
/// - `ghost` empties nothing, since `api` stands on its level;
/// - `nothing` empties its level, its table's `open`;
/// - with no other layer, each empties `layers`.
#[test]
fn a_layer_that_names_nothing_empties_its_level_where_its_level_holds_nothing_else() {
    let open = Value::Table(table(3, &[("open", texts(3, &["nothing"]))]));
    let layers = Value::List(vec![
        (3, text("domain")),
        (3, texts(3, &["api", "ghost"])),
        (3, open),
    ]);
    let lacking = texts(3, &["ghost", "nothing"]);

    let [some, none] = [layers, lacking].map(|layers| {
        let units = table(2, &[("match", text("shop/*")), ("layers", layers)]);
        let document = table(1, &[("units", Value::List(vec![(2, Value::Table(units))]))]);
        let made = resolve(&read(&document, "ordy.toml").unwrap(), &PATHS);
        let found = made.found.into_iter();
        found
            .map(|found| (found.says, found.alone))
            .collect::<Vec<_>>()
    });

    let ghost = Says::MatchesNothing(Of::Layer, "//shop/*/ghost".to_owned());
    let nothing = Says::MatchesNothing(Of::Layer, "//shop/*/nothing".to_owned());
    assert_eq!(
        some,
        [
            (ghost.clone(), Emptied::Nothing),
            (nothing.clone(), Emptied::Level)
        ]
    );
    assert_eq!(none, [(ghost, Emptied::Key), (nothing, Emptied::Key)]);
}

/// Each fault of a template's text, or of what a `[[units]]` says beside its template, is refused with what the file holds and what to write.
///
/// Scenario: one at a time: a template named `Two Words`; a `[[units]]` that applies `ghost`, which no template is; a template that no `[[units]]` applies; a template's limit of `reads` of -1, and a rule's of -1; a template's rule with the unknown key `form`; a `[[units]]` that states `layers` beside its template's, and `when.layers = "at-import"` beside its template's `mentioned`; a `[[units]]`'s `possible = "hold"` under its template's `mode = "report"`; and `layers` that hold `api` twice.
///
/// Expected behavior:
/// - each refusal names its line, the key or the name, and what to write.
#[test]
fn each_fault_of_a_template_is_refused_with_what_to_write() {
    let units = |keys: &[(&str, Value)]| {
        let held = [("match", text("shop/*")), ("template", text("context"))];
        table(2, &[held.as_slice(), keys].concat())
    };
    let template = |keys: &[(&str, Value)]| table(50, keys);
    let alone =
        |units: Table, template: Table| refused(&top(vec![units], vec![("context", template)]));
    let given = |keys: &[(&str, Value)]| {
        let held = [("id", text("one")), ("from", text(".")), ("to", text(".."))];
        let rule = table(60, &[held.as_slice(), keys].concat());
        template(&[("forbid", Value::List(vec![(60, Value::Table(rule))]))])
    };

    let named = refused(&top(vec![], vec![("Two Words", template(&[]))]));
    let ghost = alone(
        table(2, &[("match", text("shop/*")), ("template", text("ghost"))]),
        template(&[("reads", texts(51, &[".."]))]),
    );
    let unapplied = refused(&top(
        vec![table(2, &[("match", text("shop/*"))])],
        vec![("context", template(&[]))],
    ));
    let limit = alone(
        units(&[]),
        template(&[(
            "exceptions",
            Value::Table(table(51, &[("reads", Value::Whole(-1))])),
        )]),
    );
    let given_limit = alone(units(&[]), given(&[("exceptions", Value::Whole(-1))]));
    let unknown = alone(units(&[]), given(&[("form", text("a"))]));
    let layers = alone(
        units(&[("layers", texts(5, &["api"]))]),
        template(&[("layers", texts(51, &["domain"]))]),
    );
    let when = |line, point| Value::Table(table(line, &[("layers", text(point))]));
    let point = alone(
        units(&[("when", when(5, "at-import"))]),
        template(&[("when", when(51, "mentioned"))]),
    );
    let mode = alone(
        units(&[("possible", text("hold"))]),
        template(&[("mode", text("report"))]),
    );
    let twice = alone(
        units(&[("layers", texts(5, &["api", "api"]))]),
        template(&[]),
    );

    assert_eq!(
        [
            named, ghost, unapplied, limit, given_limit, unknown, layers, point, mode, twice
        ],
        [
            "Line 50: `Two Words` is no template's name. Write one part of lower-case letters, digits and `-`, that opens with a letter or a digit.",
            "Line 4: `template` holds `ghost`, which no `[templates.<name>]` of the file declares. Write the name of one, or declare it.",
            "Line 50: No `[[units]]` applies the template `context`. Write `template = \"context\"` on the `[[units]]` of its units, or take the template out.",
            "Line 52: `templates.context.exceptions.reads` holds -1. Write how many exceptions an instance may have: 0 or more.",
            "Line 64: `templates.context.forbid[1].exceptions` holds -1. Write how many exceptions an instance may have: 0 or more.",
            "Line 64: No key of a template's `[[forbid]]` is `templates.context.forbid[1].form`. The nearest is `templates.context.forbid[1].from`.",
            "Line 5: `units[1].layers` is stated by the template `context` too, and no key of a `[[units]]` replaces its template's. Take it out of one of the two.",
            "Line 6: `units[1].when.layers` loosens the template `context`, which says `mentioned`, stated or by default. A `[[units]]` may only tighten its template: write what holds as much at least, or take the key out.",
            "Line 5: The rule states `possible = \"hold\"` under `mode = \"report\"`, which would refuse a possible breach and let a certain one through. Keep one of the two.",
            "Line 5: `units[1].layers` holds `api` twice. Write each once.",
        ]
        .map(str::to_owned)
    );
}

/// A `[[units]]` may state a key beside its template only where it tightens the template's value, stated or left at its default: each loosening is refused, naming the template's value, and each tightening is read, the unit's value standing; a unit's words stand beside its template's.
///
/// Scenario: one key at a time, a `[[units]]` of `shop/*` beside the template `context`: `mode = "report"` beside none, and `mode = "hold"` beside `report`; `possible = "report"` beside `hold`, and `"hold"` beside none; `when.layers = "at-import"` beside none, and `"mentioned"` beside `"loaded"`; `mechanisms.layers` of `import statement` beside none, and of `import statement` and `string` beside `import statement`; `open = true` beside none, and `false` beside `true`; `exhaustive = false` beside `true`, and `true` beside a table that excepts `extra`; and `why.layers` beside the template's.
///
/// Expected behavior:
/// - each loosening is refused at its line, naming its key and what the template says: `hold`, `hold`, `loaded`, `every mechanism`, `false` and `true`;
/// - each tightening is read: the mode `hold`, then `hold` with possible breaches, the point `mentioned`, the two mechanisms, a closed unit, an exhaustive one excepting nothing, and the unit's own words.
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
}
