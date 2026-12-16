// SPDX-License-Identifier: MIT OR Apache-2.0
//! The exceptions of a rule that a template gives a unit, or of its layer's rule, judged by a check: each in the unit's own file, up to the template's limit of its kind, and none of another unit's rule (16.1 and 16.3 of `docs/spec/rules.md`).

use declarations::{Entry, Table, Value};
use rules::Place;

use super::super::declared::{declaring, rule, text};
use super::asides::{checked, exception, tables, top};
use super::local::{shop, told};
use crate::check::answer::Masked;
use crate::check::{Unset, Verdict, Wrong};

/// A rule that a template gives a unit takes exceptions in the unit's own file, up to the template's limit, 0 where it states none: the first past it is told `over_limit` relating the template's rule, and masks all the same; the root that names the rule sets nothing aside.
///
/// Scenario: the template `part` gives each unit of `shop/*` the forbid `names-no-store`, at line 5, of what it names of `//shop/store`, with no limit; `billing`'s local file excepts it at line 2, from `ledger.py` to `../store/shelf.py`; the root excepts `billing/names-no-store` at line 9; `billing/ledger.py` imports `shop.store.shelf`.
///
/// Expected behavior:
/// - `billing/names-no-store` is kept, its one import masked `design`;
/// - two findings of the declarations: of `//`, at the root's line 9, an exception that names `billing/names-no-store`, which the root may not set aside; and of `billing/names-no-store`, at the local file's line 2, `over_limit` past the limit 0 of the template `part`'s rule `names-no-store`, relating the template's rule at the root's line 5; each refuses.
#[test]
fn a_template_s_rule_takes_exceptions_in_its_unit_s_file_up_to_its_limit() {
    let files = shop("import shop.store.shelf\n");
    let form = Table {
        line: 5,
        entries: vec![
            text("id", 6, "names-no-store"),
            text("from", 6, "."),
            text("to", 6, "//shop/store"),
            Entry {
                key: "direct".to_owned(),
                line: 6,
                value: Value::Boolean(true),
            },
        ],
    };
    let open = Entry {
        key: "open".to_owned(),
        line: 4,
        value: Value::Boolean(true),
    };
    let template = Table {
        line: 4,
        entries: vec![open, tables("forbid", 5, vec![form])],
    };
    let mut root = declaring(vec![rule(
        "units",
        1,
        vec![text("match", 2, "shop/*"), text("template", 2, "part")],
    )]);
    root.entries.push(Entry {
        key: "templates".to_owned(),
        line: 3,
        value: Value::Table(Table {
            line: 3,
            entries: vec![Entry {
                key: "part".to_owned(),
                line: 4,
                value: Value::Table(template),
            }],
        }),
    });
    root.entries.push(tables(
        "exceptions",
        9,
        vec![exception(
            9,
            "billing/names-no-store",
            ("//shop/billing", "//shop/store"),
            "design",
        )],
    ));
    let local = top(vec![tables(
        "exceptions",
        2,
        vec![exception(
            2,
            "names-no-store",
            ("ledger.py", "../store/shelf.py"),
            "design",
        )],
    )]);

    let judged = checked(
        (&files, &files),
        root,
        &[("shop/billing/ordy.toml", "# billing\n", local)],
    );

    let rule = judged
        .rules
        .iter()
        .find(|rule| rule.id == "billing/names-no-store")
        .unwrap();
    assert_eq!(rule.verdict, Some(Verdict::Kept));
    assert_eq!(rule.masked, Some(Masked { design: 1, debt: 0 }));
    let limited = |found: &crate::check::Misdeclared| {
        let Wrong::OverLimit(limited) = &found.what else {
            return None;
        };
        Some((
            limited.limit,
            limited.template.clone(),
            limited.rule.clone(),
            found.related.clone(),
        ))
    };
    let over: Vec<_> = judged.declarations.iter().filter_map(limited).collect();
    let template_rule = Place {
        file: "ordy.toml".to_owned(),
        line: 5,
    };
    assert_eq!(
        over,
        [(
            0,
            "part".to_owned(),
            "names-no-store".to_owned(),
            vec![("billing/names-no-store".to_owned(), template_rule)]
        )]
    );
    let said: Vec<_> = told(&judged)
        .into_iter()
        .map(|(code, file, line, what, refuses)| {
            let what = if let Wrong::OverLimit(_) = what {
                "over_limit".to_owned()
            } else {
                format!("{what:?}")
            };
            (code, file, line, what, refuses)
        })
        .collect();
    let named =
        Wrong::ExceptionMatchesNothing(Unset::NamesNoRule("billing/names-no-store".to_owned()));
    assert_eq!(
        said,
        [
            (
                "//".to_owned(),
                "ordy.toml".to_owned(),
                9,
                format!("{named:?}"),
                true
            ),
            (
                "billing/names-no-store".to_owned(),
                "shop/billing/ordy.toml".to_owned(),
                2,
                "over_limit".to_owned(),
                true
            ),
        ]
    );
}

/// A unit's own file sets aside its layer's rule up to the template's limit of layers, and no rule of another unit whose name its own begins.
///
/// Scenario: the template `part`, open, with the layers `api` over `domain`, a limit of one exception for each layer's rule and none for `reads`, gives each unit the forbid `apart` of what it names of `//shop/kernel.py`; it is applied to `shop/*`, and to `shop/sales` named `billing/x`; `billing/domain.py` imports `shop.billing.api`; `billing`'s local file excepts `layers/domain` at line 2, from `domain.py` to `api.py`, and `x/apart` at line 8.
///
/// Expected behavior:
/// - `billing/layers/domain` is kept, one import masked `design`, and no exception is past its limit;
/// - one finding of the declarations: of `//shop/billing`, at line 8, an exception that names `billing/x/apart`, which `billing`'s file may not set aside, though the template gives it to the unit `billing/x`.
#[test]
fn a_unit_s_file_sets_aside_its_layer_s_rule_up_to_its_limit_and_no_other_unit_s_rule() {
    let mut files = shop("x = 1\n");
    files.push(("shop/billing/api.py", "x = 1\n"));
    files.push(("shop/billing/domain.py", "import shop.billing.api\n"));
    let entry = |key: &str, line, value| Entry {
        key: key.to_owned(),
        line,
        value,
    };
    let form = Table {
        line: 7,
        entries: vec![
            text("id", 8, "apart"),
            text("from", 8, "."),
            text("to", 8, "//shop/kernel.py"),
            entry("direct", 8, Value::Boolean(true)),
        ],
    };
    let limits = Table {
        line: 6,
        entries: vec![entry("layers", 6, Value::Whole(1))],
    };
    let layers = Value::List(vec![
        (5, Value::Text("api".to_owned())),
        (5, Value::Text("domain".to_owned())),
    ]);
    let template = Table {
        line: 4,
        entries: vec![
            entry("open", 5, Value::Boolean(true)),
            entry("layers", 5, layers),
            entry("exceptions", 6, Value::Table(limits)),
            tables("forbid", 7, vec![form]),
        ],
    };
    let mut root = declaring(vec![
        rule(
            "units",
            1,
            vec![text("match", 2, "shop/*"), text("template", 2, "part")],
        ),
        rule(
            "units",
            10,
            vec![
                text("match", 11, "shop/sales"),
                text("name", 11, "billing/x"),
                text("template", 11, "part"),
            ],
        ),
    ]);
    root.entries.push(entry(
        "templates",
        3,
        Value::Table(Table {
            line: 3,
            entries: vec![entry("part", 4, Value::Table(template))],
        }),
    ));
    let local = top(vec![tables(
        "exceptions",
        2,
        vec![
            exception(2, "layers/domain", ("domain.py", "api.py"), "design"),
            exception(8, "x/apart", (".", "//shop/kernel.py"), "debt"),
        ],
    )]);

    let judged = checked(
        (&files, &files),
        root,
        &[("shop/billing/ordy.toml", "# billing\n", local)],
    );

    let rule = judged
        .rules
        .iter()
        .find(|rule| rule.id == "billing/layers/domain")
        .unwrap();
    assert_eq!(rule.verdict, Some(Verdict::Kept));
    assert_eq!(rule.masked, Some(Masked { design: 1, debt: 0 }));
    let named = Unset::NamesNoRule("billing/x/apart".to_owned());
    assert_eq!(
        told(&judged),
        [(
            "//shop/billing".to_owned(),
            "shop/billing/ordy.toml".to_owned(),
            8,
            Wrong::ExceptionMatchesNothing(named),
            true
        )]
    );
}
