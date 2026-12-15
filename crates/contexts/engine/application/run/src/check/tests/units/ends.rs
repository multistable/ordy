// SPDX-License-Identifier: MIT OR Apache-2.0
//! What counts as an end of a rule inside its unit (15.5 of `docs/spec/rules.md`): a set read with every possible edge at a positive place, holding no external package, and readable with no member in hand; an acyclic rule's members alone; and a subject of units held to the units inside its own on the base too.

use declarations::{Entry, Table, Value};
use ports::MemoryProjects;

use super::super::declared::{OWN, declaring, rule, set, text};
use super::super::{engine, history, judged};
use super::local::{checked, shop, told};
use super::texts;
use crate::check::{Judged, Wrong};

/// Returns whether `judged` tells the rule `id` `outside` its unit `unit`
/// and judges it on no graph.
fn outside(judged: &Judged, (id, unit): (&str, &str)) -> bool {
    let told = told(judged)
        .into_iter()
        .any(|found| found.0 == id && found.3 == Wrong::Outside(None, unit.to_owned()));
    let rule = judged.rules.iter().find(|rule| rule.id == id);
    told && rule.is_some_and(|rule| rule.verdict.is_none())
}

/// The vendors `pay`, `post` and `mail`, each a module `api.py`, of which
/// `post`'s imports `mail`'s.
const VENDORS: [(&str, &str); 4] = [
    ("vendors/__init__.py", ""),
    ("vendors/pay/api.py", "x = 1\n"),
    ("vendors/post/api.py", "from vendors.mail import api\n"),
    ("vendors/mail/api.py", "x = 1\n"),
];

/// A rule whose second set names `siblings(self)`, which no end can hold with no member in hand, speaks for its unit by its subject alone: one whose subject holds other units is `outside`, a local file's at its line and a template's once, and is judged on no graph, so that no breach of it has neither end in its unit.
///
/// Scenario: the open units of `vendors/*`, `pay`, `post` and `mail`, where `post` imports `mail`. First `pay`'s local file declares `peers`, a forbid from `units(//vendors)` to `siblings(self)`; then the match applies a template, open, that gives each unit the same forbid from `units(..)`.
///
/// Expected behavior:
/// - `pay/peers` is told `outside` its unit `pay`, at its line, and not judged;
/// - the template's rule is told `outside` once, of `//vendors/*`, and each of its instances is not judged.
#[test]
fn an_end_that_needs_a_member_lies_inside_no_unit() {
    let open = declaring(vec![rule(
        "units",
        1,
        vec![text("match", 2, "vendors/*"), set("open", 3)],
    )]);
    let peers = |from: &str| {
        let entries = vec![
            text("id", 2, "peers"),
            text("from", 3, from),
            text("to", 4, "siblings(self)"),
        ];
        rule("forbid", 1, entries)
    };
    let local = declaring(vec![peers("units(//vendors)")]);
    let (id, given) = (
        Entry {
            key: "id".to_owned(),
            line: 4,
            value: Value::Text("peers".to_owned()),
        },
        peers("units(..)").1,
    );
    let given = Table {
        line: 3,
        entries: [vec![id], given.entries.into_iter().skip(1).collect()].concat(),
    };
    let template = Table {
        line: 2,
        entries: vec![
            set("open", 2),
            Entry {
                key: "forbid".to_owned(),
                line: 3,
                value: Value::List(vec![(3, Value::Table(given))]),
            },
        ],
    };
    let templates = Table {
        line: 2,
        entries: vec![Entry {
            key: "t".to_owned(),
            line: 2,
            value: Value::Table(template),
        }],
    };
    let mut root = declaring(vec![rule(
        "units",
        7,
        vec![text("match", 8, "vendors/*"), text("template", 9, "t")],
    )]);
    root.entries.push(Entry {
        key: "templates".to_owned(),
        line: 2,
        value: Value::Table(templates),
    });

    let by_local = checked(
        &VENDORS,
        open,
        &[("vendors/pay/ordy.toml", "# peers\n", local)],
    )
    .unwrap();
    let by_template = checked(&VENDORS, root, &[]).unwrap();

    assert!(
        outside(&by_local, ("pay/peers", "pay")),
        "{:?}",
        by_local.declarations
    );
    let told: Vec<_> = told(&by_template)
        .into_iter()
        .filter(|found| matches!(found.3, Wrong::Outside(None, _)))
        .collect();
    assert_eq!(
        told.iter()
            .map(|found| (found.0.as_str(), found.2))
            .collect::<Vec<_>>(),
        [("//vendors/*", 3)]
    );
    for unit in ["pay", "post", "mail"] {
        let id = format!("{unit}/peers");
        let rule = by_template.rules.iter().find(|rule| rule.id == id);
        assert!(
            rule.is_some_and(|rule| rule.verdict.is_none()),
            "{id}: {rule:?}"
        );
    }
}

/// An end is read with every possible edge at a positive place: a subject that a possible edge widens past the unit is no end inside it.
///
/// Scenario: `billing`'s local file forbids `dependents(//shop/billing/ledger.py)` to load `//shop/sales`; `store/shelf.py` may load the ledger, through a name handed to `importlib.import_module` at import.
///
/// Expected behavior:
/// - the subject, read with the possible edge, holds `store/shelf.py` beside the ledger, so that the rule is `outside` its unit `billing` and is not judged; read with the certain edges alone, it would hold the ledger alone.
#[test]
fn an_end_is_read_with_every_possible_edge() {
    let mut files = shop("x = 1\n");
    if let Some(shelf) = files
        .iter_mut()
        .find(|(path, _)| *path == "shop/store/shelf.py")
    {
        shelf.1 = "import importlib\n\nLEDGER = importlib.import_module(\"shop.billing.ledger\")\n";
    }
    let root = declaring(vec![rule(
        "units",
        1,
        vec![text("match", 2, "shop/*"), set("open", 3)],
    )]);
    let forbid = rule(
        "forbid",
        1,
        vec![
            text("id", 2, "ledger-users-load-no-sales"),
            text("from", 3, "dependents(//shop/billing/ledger.py)"),
            text("to", 4, "//shop/sales"),
        ],
    );

    let judged = checked(
        &files,
        root,
        &[(
            "shop/billing/ordy.toml",
            "# ledger users\n",
            declaring(vec![forbid]),
        )],
    )
    .unwrap();

    assert!(
        outside(&judged, ("billing/ledger-users-load-no-sales", "billing")),
        "{:?}",
        judged.declarations
    );
}

/// An end that holds an external package lies inside no unit, whatever files it holds: a forbid of another unit's files to the unit and a package speaks of pairs with no end in the unit.
///
/// Scenario: `billing`'s local file forbids `//shop/sales` to name `. union ext:httpx`; `sales/order.py` imports `httpx`.
///
/// Expected behavior:
/// - the second set holds the package, so that the rule is `outside` its unit `billing` and is not judged.
#[test]
fn an_end_that_holds_an_external_package_lies_inside_no_unit() {
    let mut files = shop("x = 1\n");
    if let Some(order) = files
        .iter_mut()
        .find(|(path, _)| *path == "shop/sales/order.py")
    {
        order.1 = "import httpx\n";
    }
    let root = declaring(vec![rule(
        "units",
        1,
        vec![text("match", 2, "shop/*"), set("open", 3)],
    )]);
    let forbid = rule(
        "forbid",
        1,
        vec![
            text("id", 2, "sales-names-no-billing-or-client"),
            text("from", 3, "//shop/sales"),
            text("to", 4, ". union ext:httpx"),
            set("direct", 5),
        ],
    );

    let judged = checked(
        &files,
        root,
        &[(
            "shop/billing/ordy.toml",
            "# client\n",
            declaring(vec![forbid]),
        )],
    )
    .unwrap();

    assert!(
        outside(
            &judged,
            ("billing/sales-names-no-billing-or-client", "billing")
        ),
        "{:?}",
        judged.declarations
    );
}

/// An acyclic rule's members are its one end: a local acyclic rule of other units' files is `outside` its unit, and is not judged.
///
/// Scenario: `billing`'s local file declares `apart`, an acyclic rule of `//shop/sales union //shop/store`.
///
/// Expected behavior:
/// - `billing/apart` is told `outside` its unit `billing`, and is not judged.
#[test]
fn an_acyclic_rule_of_other_units_lies_outside() {
    let files = shop("x = 1\n");
    let root = declaring(vec![rule(
        "units",
        1,
        vec![text("match", 2, "shop/*"), set("open", 3)],
    )]);
    let acyclic = rule(
        "acyclic",
        1,
        vec![
            text("id", 2, "apart"),
            text("members", 3, "//shop/sales union //shop/store"),
        ],
    );

    let judged = checked(
        &files,
        root,
        &[(
            "shop/billing/ordy.toml",
            "# apart\n",
            declaring(vec![acyclic]),
        )],
    )
    .unwrap();

    assert!(
        outside(&judged, ("billing/apart", "billing")),
        "{:?}",
        judged.declarations
    );
}

/// A subject of units that lies inside the unit on the head is held to the units inside it on the base too: a unit that the set names on the base alone, outside the unit, is no member there.
///
/// Scenario: the open units of `shop/*` have the layer `api`; `billing`'s local file declares `apart`, an acyclic rule of the layers that import the kernel, `units(importers(//shop/kernel.py)) except (unit:billing union unit:sales)`. On the head only `billing/api` imports the kernel; on the base `sales/api` did too; on both `billing/api` and `sales/api` import each other.
///
/// Expected behavior:
/// - the members lie inside `billing` on the head, and are read on the base as the units inside it, so that `sales/api` is no member there: the base breaks the rule by nothing, and the head pays nothing of it.
#[test]
fn a_subject_of_units_is_held_to_its_unit_on_the_base_too() {
    let mut head = vec![
        ("shop/__init__.py", ""),
        ("shop/kernel.py", "x = 1\n"),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/api/__init__.py", ""),
        (
            "shop/billing/api/views.py",
            "import shop.kernel\nimport shop.sales.api.views\n",
        ),
        ("shop/sales/__init__.py", ""),
        ("shop/sales/api/__init__.py", ""),
        ("shop/sales/api/views.py", "import shop.billing.api.views\n"),
    ];
    let mut base = head.clone();
    if let Some(views) = base
        .iter_mut()
        .find(|(path, _)| *path == "shop/sales/api/views.py")
    {
        views.1 = "import shop.kernel\nimport shop.billing.api.views\n";
    }
    let root = declaring(vec![rule(
        "units",
        1,
        vec![
            text("match", 2, "shop/*"),
            texts("layers", 3, &["api"]),
            set("open", 4),
        ],
    )]);
    let members = "units(importers(//shop/kernel.py)) except (unit:billing union unit:sales)";
    let local = declaring(vec![rule(
        "acyclic",
        1,
        vec![text("id", 2, "apart"), text("members", 3, members)],
    )]);
    for files in [&mut base, &mut head] {
        files.extend([("ordy.toml", OWN), ("shop/billing/ordy.toml", "# apart\n")]);
    }
    let projects = MemoryProjects::new()
        .with_document(OWN.as_bytes(), &[], Ok(Some(root)))
        .with_document(b"# apart\n", &[], Ok(Some(local)));

    let judged = judged(&engine(&head, history(&base, &head), projects)).unwrap();

    assert!(
        judged.paid.iter().all(|paid| paid.code != "billing/apart"),
        "{:?}",
        judged.paid
    );
    let rule = judged.rules.iter().find(|rule| rule.id == "billing/apart");
    assert!(rule.is_some_and(|rule| rule.verdict.is_some()), "{rule:?}");
}
