// SPDX-License-Identifier: MIT OR Apache-2.0
//! A draft's document, as the configuration spells each of its grants, and the drafts that do not hold, each refused with why.

use graph::{Builder, Certainty, Graph, Head, IMPORT_STATEMENT, Kind, Loads, Snapshot};
use rules::{Drafted, Needed};

use super::{drafted, held};
use crate::document::{Table, Value};

/// Returns the unit `name` at `path` that reads `reads` and publishes `publishes`.
fn unit(name: &str, path: &str, reads: &[Needed], publishes: &[&str]) -> Drafted {
    Drafted {
        name: name.to_owned(),
        path: path.to_owned(),
        reads: reads.iter().cloned().collect(),
        publishes: publishes.iter().map(|&child| child.to_owned()).collect(),
    }
}

/// Returns the `[[units]]` of `document`, each key with its texts.
fn said(document: &Table) -> Vec<Vec<(String, String)>> {
    let Some(Value::List(units)) = document.entry("units").map(|entry| entry.value.clone()) else {
        return Vec::new();
    };
    let text = |value: &Value| match value {
        Value::Text(text) => text.clone(),
        other => panic!("{other:?}"),
    };
    let unit = |(_, unit): &(u32, Value)| match unit {
        Value::Table(unit) => unit
            .entries
            .iter()
            .map(|entry| {
                let said = match &entry.value {
                    Value::List(texts) => texts
                        .iter()
                        .map(|(_, value)| text(value))
                        .collect::<Vec<_>>()
                        .join(", "),
                    value => text(value),
                };
                (entry.key.clone(), said)
            })
            .collect(),
        other => panic!("{other:?}"),
    };
    units.iter().map(unit).collect()
}

/// Returns a codebase in which `shop/cart.py` names `shop/sales/model.py`, certainly, and `shop/sales/model.py` names `shop/cart.py`, possibly.
fn codebase() -> Snapshot {
    let mut builder = Builder::default();
    for path in ["shop/cart.py", "shop/sales/model.py"] {
        builder.file(path, Kind::Source);
    }
    for (from, to, sure) in [
        ("shop/cart.py", "shop/sales/model.py", Certainty::Certain),
        ("shop/sales/model.py", "shop/cart.py", Certainty::Possible),
    ] {
        builder.edge(from, to, sure, Loads::AtImport, IMPORT_STATEMENT, None);
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns the draft of [`codebase`]: the cart and sales, each granted what it needs.
fn whole() -> [Drafted; 2] {
    let named = |name: &str| Needed::Unit(name.to_owned());
    [
        unit("cart", "shop/cart", &[named("sales")], &["shop/cart.py"]),
        unit(
            "sales",
            "shop/sales",
            &[named("cart")],
            &["shop/sales/model.py"],
        ),
    ]
}

/// Each grant is spelled as a configuration reads it, from the unit's folder where the text names the path there, and from the top where it does not.
///
/// Scenario: a module named by its whole path reads a unit and a file, and publishes its own file; and a folder publishes a folder, a file, and a folder whose name is a word of a selector; and a third unit is granted nothing.
///
/// Expected behavior:
/// - the first states its name, reads `//` the file and `unit:` the unit, whose name is quoted where a character of it ends a word, and publishes `//` its file;
/// - the second states no name, and publishes `api` and `types.py` from its folder, and `//shop/sales/self` from the top;
/// - the third states its match alone.
#[test]
fn each_grant_is_spelled_as_a_configuration_reads_it() {
    let reads = [
        Needed::Unit("sales".to_owned()),
        Needed::File("shop/__init__.py".to_owned()),
    ];
    let units = [
        unit("shop/cart", "shop/cart", &reads, &["shop/cart.py"]),
        unit(
            "sales",
            "shop/sales",
            &[],
            &["shop/sales/api", "shop/sales/self", "shop/sales/types.py"],
        ),
        unit("tax", "shop/tax", &[], &[]),
    ];

    let document = drafted(&units);

    let said = said(&document);
    let said: Vec<Vec<(&str, &str)>> = said
        .iter()
        .map(|unit| {
            let pairs = unit.iter();
            pairs.map(|(key, text)| (&**key, &**text)).collect()
        })
        .collect();
    assert_eq!(
        said,
        [
            vec![
                ("match", "//shop/cart"),
                ("name", "shop/cart"),
                ("reads", "//shop/__init__.py, unit:sales"),
                ("publishes", "//shop/cart.py"),
            ],
            vec![
                ("match", "//shop/sales"),
                ("publishes", "//shop/sales/self, api, types.py"),
            ],
            vec![("match", "//shop/tax")],
        ]
    );
}

/// A draft of no unit is a document that declares nothing.
///
/// Scenario: the document of no unit is made, and held on a codebase.
///
/// Expected behavior:
/// - it has no entry;
/// - it is held.
#[test]
fn a_draft_of_no_unit_declares_nothing() {
    let document = drafted(&[]);

    assert_eq!(document.entries, []);
    assert_eq!(held(&Graph::<Head>::of(&codebase()), &document), Ok(()));
}

/// A draft is held where a check would keep every rule of it, and refused with what fails where it would not.
///
/// Scenario: on a codebase of two units that name each other, one of them possibly, the whole draft is held, and then four faulty ones: without what the cart reads; without what it publishes, which an import that is possible alone needs; with a unit at a folder that is not there; and with two units of one name.
///
/// Expected behavior:
/// - the whole draft is held;
/// - the first is refused by `cart/reads`, and the second by `cart/publishes`, so that a possible breach refuses as a certain one does;
/// - the third is refused by the match that matches nothing, and the fourth by the name that two units have.
#[test]
fn a_draft_that_a_check_would_not_keep_is_refused_with_why() {
    let snapshot = codebase();
    let graph = Graph::<Head>::of(&snapshot);
    let [cart, sales] = whole();
    let faulty = |change: fn(&mut Drafted)| {
        let mut cart = cart.clone();
        change(&mut cart);
        held(&graph, &drafted(&[cart, sales.clone()]))
    };

    assert_eq!(faulty(|_| ()), Ok(()));
    let refused = |why: &str| Err(why.to_owned());
    assert_eq!(
        faulty(|cart| cart.reads.clear()),
        refused("the drafted rule `cart/reads` is not kept")
    );
    assert_eq!(
        faulty(|cart| cart.publishes.clear()),
        refused("the drafted rule `cart/publishes` is not kept")
    );
    assert_eq!(
        faulty(|cart| "shop/carts".clone_into(&mut cart.path)),
        refused("`//shop/carts` matches nothing")
    );
    assert_eq!(
        faulty(|cart| "sales".clone_into(&mut cart.name)),
        refused("two units are named `unit:sales`")
    );
}
