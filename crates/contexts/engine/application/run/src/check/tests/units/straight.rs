// SPDX-License-Identifier: MIT OR Apache-2.0
//! An import that a change adds from a unit's layer straight into a layer above, which the base reached already through a file outside the unit, judged by a check: each breach that it loads new, named for that import and said so (7.17 of `docs/spec/rules.md`, 4.2 of `docs/spec/record.md`).

use super::super::declared::{asked, declaring};
use super::super::judged;
use super::layered;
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
