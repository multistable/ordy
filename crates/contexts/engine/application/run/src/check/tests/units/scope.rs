// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules that speak for one unit, a local file's or a template's, judged by a check: each held to its unit by the end of it that lies there, on the head and on the base, and one with no end there told `outside` and judged on no graph (15.5 of `docs/spec/rules.md`).

use declarations::{Entry, Table, Value};
use ports::MemoryProjects;

use super::super::declared::{OWN, declaring, rule, set, text};
use super::super::{engine, history, judged};
use super::local::{checked, shop, told};
use super::texts;
use crate::check::{Verdict, Wrong};

/// A local rule speaks of pairs with an end in its unit: one whose second set lies inside the unit is judged on it alone, and one with neither end inside is told `outside` and judged on no graph.
///
/// Scenario: the closed units of `shop/*` read `..`; `billing`'s local file declares `reached-from-sales-alone`, a forbid from every file of `shop` but `billing` and `sales` to `.`, and `beyond`, a forbid from `//shop/sales` to `//shop/store`; `store/shelf.py` and `sales/order.py` each import `shop.billing.ledger`, and `sales/order.py` imports `shop.store.shelf` too.
///
/// Expected behavior:
/// - `billing/reached-from-sales-alone` is broken by `shop/store/shelf.py` alone, by each file of `billing` that it reaches, its second set held to `billing`, owed, since the base holds the same files;
/// - `billing/beyond` is not judged, and one finding of the declarations tells it `outside` its unit `billing`, at its line, refusing.
#[test]
fn a_local_rule_judges_pairs_with_an_end_in_its_unit_and_no_other() {
    let files = [
        ("shop/__init__.py", ""),
        ("shop/sales/__init__.py", ""),
        (
            "shop/sales/order.py",
            "import shop.billing.ledger\nimport shop.store.shelf\n",
        ),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/ledger.py", "x = 1\n"),
        ("shop/store/__init__.py", ""),
        ("shop/store/shelf.py", "import shop.billing.ledger\n"),
    ];
    let root = declaring(vec![rule(
        "units",
        1,
        vec![
            text("match", 2, "shop/*"),
            texts("reads", 3, &[".."]),
            texts("publishes", 4, &["."]),
        ],
    )]);
    let alone = rule(
        "forbid",
        1,
        vec![
            text("id", 2, "reached-from-sales-alone"),
            text("from", 3, "//shop except (. union ../sales)"),
            text("to", 4, "."),
        ],
    );
    let beyond = rule(
        "forbid",
        5,
        vec![
            text("id", 6, "beyond"),
            text("from", 7, "//shop/sales"),
            text("to", 8, "//shop/store"),
        ],
    );
    let local = declaring(vec![alone, beyond]);

    let judged = checked(
        &files,
        root,
        &[("shop/billing/ordy.toml", "# billing rules\n", local)],
    )
    .unwrap();

    let mut breaches: Vec<(&str, &str)> = judged
        .owed
        .iter()
        .filter(|found| found.code.starts_with("billing/"))
        .map(|found| (found.code.as_str(), found.span.0.as_str()))
        .collect();
    breaches.dedup();
    assert_eq!(
        breaches,
        [("billing/reached-from-sales-alone", "shop/store/shelf.py")]
    );
    let beyond = judged.rules.iter().find(|rule| rule.id == "billing/beyond");
    assert!(
        beyond.is_some_and(|rule| rule.verdict.is_none() && rule.refused.is_some()),
        "{beyond:?}"
    );
    let outside = Wrong::Outside(None, "billing".to_owned());
    let file = "shop/billing/ordy.toml".to_owned();
    assert_eq!(
        told(&judged),
        [("billing/beyond".to_owned(), file, 5, outside, true)]
    );
}

/// A rule that a template gives is held to each unit apart: an instance of which neither end lies inside its unit is judged on no graph, told `outside` once, about the template, whatever the number of such instances, and one whose end lies inside is judged.
///
/// Scenario: the closed units of `shop/*` read `..` and apply a template that gives `beyond`, a forbid from `//shop/kernel.py` to `//shop/store/shelf.py`, at its line 3.
///
/// Expected behavior:
/// - one finding of the declarations: `outside`, of the template's code `//shop/*`, at line 3, refusing;
/// - the instances `billing/beyond` and `sales/beyond` are not judged, and `store/beyond`, whose second set lies inside `store`, is.
#[test]
fn a_template_s_rule_outside_its_units_is_told_once_and_judged_on_no_graph() {
    let files = shop("x = 1\n");
    let given = Table {
        line: 3,
        entries: vec![
            text("id", 4, "beyond"),
            text("from", 5, "//shop/kernel.py"),
            text("to", 6, "//shop/store/shelf.py"),
        ],
    };
    let template = Table {
        line: 2,
        entries: vec![
            texts("reads", 2, &[".."]),
            Entry {
                key: "forbid".to_owned(),
                line: 3,
                value: Value::List(vec![(3, Value::Table(given))]),
            },
        ],
    };
    let templates = Entry {
        key: "templates".to_owned(),
        line: 2,
        value: Value::Table(Table {
            line: 2,
            entries: vec![Entry {
                key: "context".to_owned(),
                line: 2,
                value: Value::Table(template),
            }],
        }),
    };
    let mut root = declaring(vec![rule(
        "units",
        7,
        vec![text("match", 8, "shop/*"), text("template", 9, "context")],
    )]);
    root.entries.push(templates);

    let judged = checked(&files, root, &[]).unwrap();

    let outside =
        |found: &&(String, String, u32, Wrong, bool)| matches!(found.3, Wrong::Outside(None, _));
    let told = told(&judged);
    let told: Vec<_> = told
        .iter()
        .filter(outside)
        .map(|found| (found.0.as_str(), found.2, found.4))
        .collect();
    assert_eq!(told, [("//shop/*", 3, true)]);
    for (unit, outside) in [("billing", true), ("sales", true), ("store", false)] {
        let id = format!("{unit}/beyond");
        let rule = judged.rules.iter().find(|rule| rule.id == id);
        assert!(
            rule.is_some_and(|rule| rule.verdict.is_none() == outside),
            "{id}: {rule:?}"
        );
    }
}

/// A local rule's end that lies inside its unit on the head is held to the unit on the base too: a member that its set names on the base alone, outside the unit, makes no breach there.
///
/// Scenario: `billing`'s local file forbids `importers(//shop/store)` to load `//shop/kernel.py`. On the head only `billing/ledger.py` imports the store and the kernel; on the base `sales/order.py` imported both too, and the change takes its imports out.
///
/// Expected behavior:
/// - the rule's subject lies inside `billing` on the head, and is read on the base as its files of `billing`, so that `sales/order.py` is no member there: the base's breaches are `billing/ledger.py`'s alone, owed, and the head pays none.
#[test]
fn a_local_rule_s_end_is_held_to_its_unit_on_the_base_too() {
    let imports = "import shop.store.shelf\nimport shop.kernel\n";
    let head = shop(imports);
    let mut base = shop(imports);
    if let Some(order) = base
        .iter_mut()
        .find(|(path, _)| *path == "shop/sales/order.py")
    {
        order.1 = imports;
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
            text("id", 2, "store-users-load-no-kernel"),
            text("from", 3, "importers(//shop/store)"),
            text("to", 4, "//shop/kernel.py"),
        ],
    );
    let local = declaring(vec![forbid]);
    let mut on_base: Vec<(&str, &str)> = base.clone();
    let mut on_head: Vec<(&str, &str)> = head.clone();
    for files in [&mut on_base, &mut on_head] {
        files.extend([
            ("ordy.toml", OWN),
            ("shop/billing/ordy.toml", "# store users\n"),
        ]);
    }
    let projects = MemoryProjects::new()
        .with_document(OWN.as_bytes(), &[], Ok(Some(root)))
        .with_document(b"# store users\n", &[], Ok(Some(local)));

    let judged = judged(&engine(&on_head, history(&on_base, &on_head), projects)).unwrap();

    let of = |found: &&crate::check::Finding| found.code == "billing/store-users-load-no-kernel";
    let owed: Vec<&str> = judged
        .owed
        .iter()
        .filter(of)
        .map(|found| found.span.0.as_str())
        .collect();
    assert_eq!(owed, ["shop/billing/ledger.py"]);
    assert!(
        judged
            .paid
            .iter()
            .all(|paid| paid.code != "billing/store-users-load-no-kernel"),
        "{:?}",
        judged.paid
    );
}

/// A local rule whose members are units is held to the units inside its own: an acyclic rule of `billing`'s layers judges them, unit by unit.
///
/// Scenario: the open units of `shop/*` have the layers `api` and `domain`; `billing`'s local file declares an acyclic rule of `unit:billing/api union unit:billing/domain`, whose two layers import each other.
///
/// Expected behavior:
/// - `billing/layers-stand-apart` is broken, by the pair of the two layers, owed.
#[test]
fn a_local_rule_of_units_is_judged_on_the_units_inside_its_own() {
    let files = [
        ("shop/__init__.py", ""),
        ("shop/billing/__init__.py", ""),
        ("shop/billing/api/__init__.py", ""),
        (
            "shop/billing/api/views.py",
            "import shop.billing.domain.model\n",
        ),
        ("shop/billing/domain/__init__.py", ""),
        (
            "shop/billing/domain/model.py",
            "import shop.billing.api.views\n",
        ),
    ];
    let root = declaring(vec![rule(
        "units",
        1,
        vec![
            text("match", 2, "shop/*"),
            texts("layers", 3, &["api", "domain"]),
            set("open", 4),
        ],
    )]);
    let acyclic = rule(
        "acyclic",
        1,
        vec![
            text("id", 2, "layers-stand-apart"),
            text("members", 3, "unit:billing/api union unit:billing/domain"),
        ],
    );
    let local = declaring(vec![acyclic]);

    let judged = checked(
        &files,
        root,
        &[("shop/billing/ordy.toml", "# apart\n", local)],
    )
    .unwrap();

    let pairs: Vec<&[String]> = judged
        .owed
        .iter()
        .filter(|found| found.code == "billing/layers-stand-apart")
        .map(|found| found.fingerprint.as_slice())
        .collect();
    assert_eq!(
        pairs,
        [["billing/api".to_owned(), "billing/domain".to_owned()].as_slice()]
    );
}

/// A local rule's second set that lies inside its unit on the head is held to the unit on the base too: a file that the set names on the base alone, outside the unit, is reached by no breach there.
///
/// Scenario: `billing`'s local file forbids `//shop/sales` to name `importers(//shop/kernel.py)`, with `direct = true`. On the head only `billing/ledger.py` imports the kernel; on the base `store/shelf.py` did too, and `sales/order.py` imports the shelf on both.
///
/// Expected behavior:
/// - the second set lies inside `billing` on the head, and is read on the base as its files of `billing`, so that the shelf is no file of it there: the base breaks the rule by nothing, and the head pays nothing of it.
#[test]
fn a_local_rule_s_second_set_is_held_to_its_unit_on_the_base_too() {
    let mut head = shop("import shop.kernel\n");
    if let Some(order) = head
        .iter_mut()
        .find(|(path, _)| *path == "shop/sales/order.py")
    {
        order.1 = "import shop.store.shelf\n";
    }
    let mut base = head.clone();
    if let Some(shelf) = base
        .iter_mut()
        .find(|(path, _)| *path == "shop/store/shelf.py")
    {
        shelf.1 = "import shop.kernel\n";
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
            text("id", 2, "sales-names-no-kernel-user"),
            text("from", 3, "//shop/sales"),
            text("to", 4, "importers(//shop/kernel.py)"),
            set("direct", 5),
        ],
    );
    let mut on_base: Vec<(&str, &str)> = base.clone();
    let mut on_head: Vec<(&str, &str)> = head.clone();
    for files in [&mut on_base, &mut on_head] {
        files.extend([
            ("ordy.toml", OWN),
            ("shop/billing/ordy.toml", "# kernel users\n"),
        ]);
    }
    let projects = MemoryProjects::new()
        .with_document(OWN.as_bytes(), &[], Ok(Some(root)))
        .with_document(b"# kernel users\n", &[], Ok(Some(declaring(vec![forbid]))));

    let judged = judged(&engine(&on_head, history(&on_base, &on_head), projects)).unwrap();

    let id = "billing/sales-names-no-kernel-user";
    assert!(
        judged.paid.iter().all(|paid| paid.code != id),
        "{:?}",
        judged.paid
    );
    let rule = judged.rules.iter().find(|rule| rule.id == id);
    assert_eq!(rule.and_then(|rule| rule.verdict), Some(Verdict::Kept));
}
