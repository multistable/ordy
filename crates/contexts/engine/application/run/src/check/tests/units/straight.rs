// SPDX-License-Identifier: MIT OR Apache-2.0
//! An import that a change adds from a unit's layer straight into a layer above, which the base reached already through a file outside the unit, judged by a check: each breach that it loads new, named for that import and said so; a straight hop that a declaration gives too, shown by its import statement; and a missing import that an exception masks, no straight hop (7.17 of `docs/spec/rules.md`, 4.2 of `docs/spec/record.md`).

use super::super::declared::{asked, declaring, rule, set, text};
use super::super::judged;
use super::asides::exception;
use super::{layered, texts};
use crate::check::Verdict;

/// A unit's layer that already loaded one above it through a file outside the unit breaks its rule anew where the change adds an import from the layer straight into the one above: each breach is new, and its finding is named for that import alone.
///
/// Scenario: `shop/sales` has the layers `api` and `domain`. On the base, `domain/order.py` imports `glue`, a module outside `shop`, which imports `shop.sales.api.routes`; the head adds that import to `domain/order.py` itself, at its line 2.
///
/// Expected behavior:
/// - the rule `sales/layers/domain` is broken by two new breaches and none owed: `api/routes.py` and its package's `__init__.py`, which the new import loads;
/// - each of their findings has one hop as its chain, from `domain/order.py` at line 2, which is its cause, and its span is there;
/// - its line says that `domain/order.py` could load the file before and imports it straight now.
#[test]
fn an_import_straight_into_a_layer_above_already_reached_is_new_and_named_for_itself() {
    let clean: [(&str, &str); 6] = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/api/__init__.py", ""),
        ("shop/sales/api/routes.py", "x = 1\n"),
        ("shop/sales/domain/__init__.py", ""),
        ("glue.py", "import shop.sales.api.routes\n"),
    ];
    let through = ("shop/sales/domain/order.py", "import glue\n");
    let straight = (
        "shop/sales/domain/order.py",
        "import glue\nimport shop.sales.api.routes\n",
    );
    let with = |file| [clean.as_slice(), &[file]].concat();

    let judged = judged(&asked(
        (&with(through), &with(straight)),
        declaring(vec![layered(3)]),
    ))
    .unwrap();

    let rule = judged
        .rules
        .iter()
        .find(|rule| rule.id == "sales/layers/domain")
        .map(|rule| (rule.verdict, rule.new.certain, rule.owed.certain));
    let found: Vec<_> = judged
        .new
        .iter()
        .filter(|finding| finding.code == "sales/layers/domain")
        .map(|finding| {
            let chain: Vec<_> = finding
                .chain
                .iter()
                .map(|hop| (hop.file.as_str(), hop.line, hop.imports.as_str()))
                .collect();
            let line = finding.message.clone();
            (chain, finding.cause.clone(), finding.span.clone(), line)
        })
        .collect();
    let at = ("shop/sales/domain/order.py".to_owned(), Some(2));
    let line = |reached: &str| {
        format!(
            "shop/sales/domain/order.py could load {reached} before, and now imports it straight."
        )
    };
    assert_eq!(rule, Some((Some(Verdict::Broken), 2, 0)));
    assert_eq!(
        found,
        [
            (
                vec![(
                    "shop/sales/domain/order.py",
                    Some(2),
                    "shop/sales/api/__init__.py"
                )],
                Some(vec![0]),
                at.clone(),
                line("shop/sales/api/__init__.py")
            ),
            (
                vec![(
                    "shop/sales/domain/order.py",
                    Some(2),
                    "shop/sales/api/routes.py"
                )],
                Some(vec![0]),
                at,
                line("shop/sales/api/routes.py")
            ),
        ]
    );
}

/// A straight hop that both a declaration and an import statement give, the rule following both, is shown by the import statement, at its line.
///
/// Scenario: the forbid `sales-no-core` from `shop/sales` to `shop/billing/core.py`, on the edges by an import statement and by a declaration. On the base, `sales/a.py` imports `shop.helpers.h`, which imports `shop.billing.core`, so the breach is owed; the head adds to `a.py` a declaration that it loads `shop.billing.core`, at line 1, and the import of it, at line 3, so that two edges, by a declaration and by an import statement, join `a.py` to `core.py`.
///
/// Expected behavior:
/// - the one new breach of the rule has one hop as its chain, by the import statement at line 3 of `a.py`, and its span there, though the declaration's line comes first and its mechanism's label sorts first.
#[test]
fn a_straight_hop_that_a_declaration_gives_too_is_shown_by_its_import_statement() {
    let files: [(&str, &str); 6] = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/helpers/__init__.py", ""),
        ("shop/helpers/h.py", "import shop.billing.core\n"),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/core.py", "x = 1\n"),
    ];
    let through = ("shop/sales/a.py", "\nimport shop.helpers.h\n");
    let straight = (
        "shop/sales/a.py",
        "# ordy: loads(shop.billing.core)\nimport shop.helpers.h\nimport shop.billing.core\n",
    );
    let with = |file| [files.as_slice(), &[file]].concat();
    let forbid = rule(
        "forbid",
        1,
        vec![
            text("id", 2, "sales-no-core"),
            text("from", 3, "shop/sales"),
            text("to", 4, "shop/billing/core.py"),
            texts("mechanisms", 5, &["import statement", "declared"]),
        ],
    );

    let judged = judged(&asked(
        (&with(through), &with(straight)),
        declaring(vec![forbid]),
    ))
    .unwrap();

    let shown: Vec<_> = judged
        .new
        .iter()
        .filter(|finding| finding.code == "sales-no-core")
        .map(|finding| {
            let hops: Vec<_> = finding
                .chain
                .iter()
                .map(|hop| {
                    (
                        hop.file.as_str(),
                        hop.line,
                        hop.mechanism.as_str(),
                        hop.imports.as_str(),
                    )
                })
                .collect();
            (hops, finding.span.clone())
        })
        .collect();
    let at = (
        vec![(
            "shop/sales/a.py",
            Some(3),
            "import statement",
            "shop/billing/core.py",
        )],
        ("shop/sales/a.py".to_owned(), Some(3)),
    );
    assert_eq!(shown, [at]);
}

/// A missing import that an exception masks is no straight hop: the unit's breach of the missing name stays owed.
///
/// Scenario: the open units of `shop/*`, and the forbid `sales-no-gone` with `direct = true` from `units(//shop/sales)` to `missing:shop.billing.gone`, with an exception of it from `//shop/sales/m.py` to the same name. On the base, `sales/a.py` writes `import shop.billing.gone`, which names no module; the head adds the same import to `sales/m.py`.
///
/// Expected behavior:
/// - the rule counts one breach owed and none new.
#[test]
fn a_missing_import_that_an_exception_masks_is_no_straight_hop() {
    let files: [(&str, &str); 4] = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/a.py", "import shop.billing.gone\n"),
        ("shop/billing/__init__.py", ""),
    ];
    let quiet = ("shop/sales/m.py", "x = 1\n");
    let written = ("shop/sales/m.py", "import shop.billing.gone\n");
    let with = |file| [files.as_slice(), &[file]].concat();
    let gone = "missing:shop.billing.gone";
    let forbid = rule(
        "forbid",
        4,
        vec![
            text("id", 5, "sales-no-gone"),
            text("from", 6, "units(//shop/sales)"),
            text("to", 7, gone),
            set("direct", 8),
        ],
    );
    let root = declaring(vec![
        rule("units", 1, vec![text("match", 2, "shop/*"), set("open", 3)]),
        forbid,
        (
            "exceptions",
            exception(10, "sales-no-gone", ("//shop/sales/m.py", gone)),
        ),
    ]);

    let judged = judged(&asked((&with(quiet), &with(written)), root)).unwrap();

    let rule = judged.rules.iter().find(|rule| rule.id == "sales-no-gone");
    let counted = rule.map(|rule| (rule.new.certain, rule.owed.certain));
    assert_eq!(counted, Some((0, 1)));
}
