// SPDX-License-Identifier: MIT OR Apache-2.0
//! The units of a draft, their names, and what each reads and publishes, for each case that `docs/spec/init.md` states.

use graph::{Builder, Certainty, Graph, Head, IMPORT_STATEMENT, Kind, Loads, Snapshot};

use super::{Drafted, Needed, draft};

/// Returns a builder of the source files `files`, each with its module name and the packages above it, or an empty one for a file that has none, and the import statements `edges`, each certain and at import.
fn builder(files: &[(&str, &str)], edges: &[(&str, &str)]) -> Builder {
    let mut builder = Builder::default();
    for (path, module) in files {
        builder.file(path, Kind::Source);
        if !module.is_empty() {
            builder.module(path, module);
        }
        for (dot, _) in module.match_indices('.') {
            builder.package(module.get(..dot).unwrap_or_default());
        }
    }
    for (from, to) in edges {
        let (sure, loads) = (Certainty::Certain, Loads::AtImport);
        builder.edge(from, to, sure, loads, IMPORT_STATEMENT, None);
    }
    builder
}

/// Returns the draft of the codebase that `builder` was given.
fn drafted(builder: Builder) -> Vec<Drafted> {
    let snapshot = Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap();
    draft(&Graph::<Head>::of(&snapshot))
}

/// Returns each of `units` as its name, its path, its reads and what it publishes, each list joined by commas.
fn said(units: &[Drafted]) -> Vec<[String; 4]> {
    let unit = |unit: &Drafted| {
        let reads = unit.reads.iter().map(|needed| match needed {
            Needed::Unit(name) => format!("unit {name}"),
            Needed::File(path) => path.clone(),
        });
        let publishes: Vec<String> = unit.publishes.iter().cloned().collect();
        [
            unit.name.clone(),
            unit.path.clone(),
            reads.collect::<Vec<_>>().join(", "),
            publishes.join(", "),
        ]
    };
    units.iter().map(unit).collect()
}

/// Where a codebase has several root packages, they are the units, whatever stands in them.
///
/// Scenario: the packages `billing` and `shop` stand under the root `src`, each with a folder and a module, and the module `manage` at the top, another root.
///
/// Expected behavior:
/// - the units are `manage`, `src/billing` and `src/shop`, in that order, each named by its last part, and granted nothing.
#[test]
fn several_root_packages_are_the_units() {
    let files = [
        ("manage.py", "manage"),
        ("src/billing/__init__.py", "billing"),
        ("src/billing/api/pay.py", "billing.api.pay"),
        ("src/shop/__init__.py", "shop"),
        ("src/shop/cart.py", "shop.cart"),
    ];

    let units = drafted(builder(&files, &[]));

    assert_eq!(
        said(&units),
        [
            ["manage", "manage", "", ""],
            ["billing", "src/billing", "", ""],
            ["shop", "src/shop", "", ""],
        ]
    );
}

/// Where a codebase has one root package, its children are the units, and its own `__init__.py` is in none of them: a unit that names it reads the file itself.
///
/// Scenario: `shop` holds the folder `sales`, and the modules `cart` and `money`; `shop/__init__.py` names the cart, the cart a file of sales, and sales money and `shop/__init__.py`.
///
/// Expected behavior:
/// - the units are `cart`, `money` and `sales`, and none is at `shop`;
/// - the cart reads the unit `sales` and publishes its own file;
/// - money reads nothing and publishes its own file;
/// - sales reads the unit `money` and the file `shop/__init__.py`, and publishes the folder that holds the file named.
#[test]
fn the_children_of_one_root_package_are_the_units() {
    let files = [
        ("shop/__init__.py", "shop"),
        ("shop/cart.py", "shop.cart"),
        ("shop/money.py", "shop.money"),
        ("shop/sales/__init__.py", "shop.sales"),
        ("shop/sales/api/orders.py", "shop.sales.api.orders"),
        ("shop/sales/model.py", "shop.sales.model"),
    ];
    let edges = [
        ("shop/__init__.py", "shop/cart.py"),
        ("shop/cart.py", "shop/sales/api/orders.py"),
        ("shop/sales/api/orders.py", "shop/sales/model.py"),
        ("shop/sales/model.py", "shop/money.py"),
        ("shop/sales/model.py", "shop/__init__.py"),
    ];

    let units = drafted(builder(&files, &edges));

    assert_eq!(
        said(&units),
        [
            ["cart", "shop/cart", "unit sales", "shop/cart.py"],
            ["money", "shop/money", "", "shop/money.py"],
            [
                "sales",
                "shop/sales",
                "unit money, shop/__init__.py",
                "shop/sales/api"
            ],
        ]
    );
}

/// Where each level holds one package, the units are the first level that holds two, however deep.
///
/// Scenario: `acme` holds `shop` alone, which holds the folder `sales` and the module `cart`.
///
/// Expected behavior:
/// - the units are `acme/shop/cart` and `acme/shop/sales`.
#[test]
fn a_package_with_one_child_gives_its_childs_children() {
    let files = [
        ("acme/__init__.py", "acme"),
        ("acme/shop/__init__.py", "acme.shop"),
        ("acme/shop/cart.py", "acme.shop.cart"),
        ("acme/shop/sales/orders.py", "acme.shop.sales.orders"),
    ];

    let units = drafted(builder(&files, &[]));

    assert_eq!(
        said(&units),
        [
            ["cart", "acme/shop/cart", "", ""],
            ["sales", "acme/shop/sales", "", ""],
        ]
    );
}

/// A codebase with no level of two drafts no unit.
///
/// Scenario: a codebase of no file; one of one module; one of a package of one module; and one of two files that no import names.
///
/// Expected behavior:
/// - none of the four drafts a unit.
#[test]
fn a_codebase_of_one_module_drafts_no_unit() {
    let codebases: [&[(&str, &str)]; 4] = [
        &[],
        &[("shop.py", "shop")],
        &[("shop/__init__.py", "shop"), ("shop/cart.py", "shop.cart")],
        &[("my-scripts/run.py", ""), ("my-tools/run.py", "")],
    ];

    for files in codebases {
        assert_eq!(drafted(builder(files, &[])), [], "{files:?}");
    }
}

/// A folder and a module at one path are one unit, which publishes what of each is named.
///
/// Scenario: `shop/sales.py` stands beside the folder `shop/sales`, and the cart names a file of each.
///
/// Expected behavior:
/// - the units are the cart and one `sales`, which publishes the module's own file and the folder's.
#[test]
fn a_folder_and_a_module_at_one_path_are_one_unit() {
    let files = [
        ("shop/cart.py", "shop.cart"),
        ("shop/sales.py", "shop.sales"),
        ("shop/sales/model.py", "shop.sales.model"),
    ];
    let edges = [
        ("shop/cart.py", "shop/sales.py"),
        ("shop/cart.py", "shop/sales/model.py"),
    ];

    let units = drafted(builder(&files, &edges));

    assert_eq!(
        said(&units),
        [
            ["cart", "shop/cart", "unit sales", ""],
            [
                "sales",
                "shop/sales",
                "",
                "shop/sales.py, shop/sales/model.py"
            ],
        ]
    );
}

/// Units whose paths end in the same part are named by their whole paths, and the others by their last part.
///
/// Scenario: two projects each hold a root package `shop`, and one of them a package `billing` that names the other's shop.
///
/// Expected behavior:
/// - the two are named `one/shop` and `two/shop`, and `billing` by its last part;
/// - billing reads the unit by the name it has.
#[test]
fn units_that_share_their_last_part_are_named_by_their_paths() {
    let files = [
        ("one/billing/__init__.py", "billing"),
        ("one/shop/__init__.py", "shop"),
        ("two/shop/__init__.py", "shop"),
    ];
    let edges = [("one/billing/__init__.py", "two/shop/__init__.py")];

    let units = drafted(builder(&files, &edges));

    assert_eq!(
        said(&units),
        [
            ["billing", "one/billing", "unit two/shop", ""],
            ["one/shop", "one/shop", "", ""],
            ["two/shop", "two/shop", "", "two/shop/__init__.py"],
        ]
    );
}

/// What a file needs is read from every import statement between source files, and from nothing else.
///
/// Scenario: the cart names sales by a possible import for types only; money names sales by a string alone; and a test file of the cart names money.
///
/// Expected behavior:
/// - the cart reads `sales`, which publishes the file named;
/// - money reads nothing, and publishes nothing.
#[test]
fn every_import_statement_of_a_source_file_is_granted_and_nothing_else() {
    let files = [
        ("shop/cart/lines.py", "shop.cart.lines"),
        ("shop/money.py", "shop.money"),
        ("shop/sales/model.py", "shop.sales.model"),
    ];
    let mut codebase = builder(&files, &[]);
    codebase.edge(
        "shop/cart/lines.py",
        "shop/sales/model.py",
        Certainty::Possible,
        Loads::ForTypes,
        IMPORT_STATEMENT,
        None,
    );
    codebase.edge(
        "shop/money.py",
        "shop/sales/model.py",
        Certainty::Certain,
        Loads::AtImport,
        "literal argument",
        None,
    );
    codebase.file("shop/cart/test_lines.py", Kind::Test);
    codebase.module("shop/cart/test_lines.py", "shop.cart.test_lines");
    codebase.edge(
        "shop/cart/test_lines.py",
        "shop/money.py",
        Certainty::Certain,
        Loads::AtImport,
        IMPORT_STATEMENT,
        None,
    );

    let units = drafted(codebase);

    assert_eq!(
        said(&units),
        [
            ["cart", "shop/cart", "unit sales", ""],
            ["money", "shop/money", "", ""],
            ["sales", "shop/sales", "", "shop/sales/model.py"],
        ]
    );
}

/// Where a root stands inside a root package, the units nest, and a file is of the smallest that holds it.
///
/// Scenario: `shop/plugins` is a root beneath the root package `shop`, and holds the package `stripe`; `billing`, a root package, names a file of stripe, and stripe one of shop.
///
/// Expected behavior:
/// - the units are `billing`, `shop` and `shop/plugins/stripe`;
/// - billing reads `stripe`, the smallest unit that holds the file named, which publishes it, as `shop` publishes the folder that holds it;
/// - stripe reads `shop`, and shop, which holds both files, reads nothing for it and publishes to stripe the file named.
#[test]
fn a_file_is_of_the_smallest_unit_that_holds_it() {
    let files = [
        ("billing/__init__.py", "billing"),
        ("shop/__init__.py", "shop"),
        ("shop/hooks.py", "shop.hooks"),
        ("shop/plugins/stripe/pay.py", "stripe.pay"),
    ];
    let edges = [
        ("billing/__init__.py", "shop/plugins/stripe/pay.py"),
        ("shop/plugins/stripe/pay.py", "shop/hooks.py"),
    ];

    let units = drafted(builder(&files, &edges));

    assert_eq!(
        said(&units),
        [
            ["billing", "billing", "unit stripe", ""],
            ["shop", "shop", "", "shop/plugins"],
            [
                "stripe",
                "shop/plugins/stripe",
                "unit shop",
                "shop/plugins/stripe/pay.py"
            ],
        ]
    );
}
