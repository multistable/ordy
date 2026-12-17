// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each row of the migration's reading of a contract file, on a tree of the repository's own paths: each contract checked in the compatible reading and migrated, the migration read back as a check reads it and judged on the same graph, its verdict kept or its difference stated by cause, and what it writes for the row.

use graph::{Builder, Certainty, Graph, Head, InTurn, Kind, Loads, Snapshot};
use ordy_compat::{Cause, Given, Migration, State, Verdict, check, folded, migrate, options};

/// A file of a tree: its path, and its module where it has one.
type File = (&'static str, Option<&'static str>);

/// An import of a tree: the importing file, the imported file or
/// external package, and when it loads.
type Import = (&'static str, &'static str, Loads);

/// Returns the graph of `files` and `imports`, each import into a path that
/// is no file an import of that external package; a file whose name opens
/// with `test_` a test.
#[expect(
    clippy::unwrap_used,
    reason = "a tree that a test draws and that does not build fails the test, as an assertion does"
)]
fn tree(files: &[File], imports: &[Import]) -> Snapshot {
    let mut builder = Builder::default();
    for (path, module) in files {
        let test = path
            .rsplit('/')
            .next()
            .is_some_and(|name| name.starts_with("test_"));
        builder.file(path, if test { Kind::Test } else { Kind::Source });
        if let Some(module) = module {
            builder.module(path, module);
        }
    }
    for (from, to, loads) in imports {
        if files.iter().any(|(path, _)| path == to) {
            builder.edge(
                from,
                to,
                Certainty::Certain,
                *loads,
                "import statement",
                None,
            );
        } else {
            builder.external(from, to, *loads, None);
        }
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// What a contract file gives on a tree: each contract's verdict in the
/// compatible reading, broken or not and none where it is not judged; the
/// same folded from its native rules; and the migration.
type Judged = (Vec<Option<bool>>, Vec<Option<bool>>, Migration);

/// Returns what `file` gives on the tree of `snapshot`, whose roots stand
/// in `folders`.
#[expect(
    clippy::unwrap_used,
    reason = "a contract file that a test writes and that does not read fails the test, as an assertion does"
)]
fn judged(snapshot: &Snapshot, folders: &[&str], file: &str) -> Judged {
    let graph: Graph<'_, Head> = Graph::of(snapshot);
    let folders: Vec<String> = folders.iter().map(|folder| (*folder).to_owned()).collect();
    let given = Given::Ini(file.to_owned());
    let read = options(&given).unwrap().unwrap();
    let report = check(&graph, &folders, &read, &InTurn).unwrap();
    let compat = report
        .contracts
        .iter()
        .map(|checked| match checked.verdict {
            Verdict::Kept => Some(false),
            Verdict::Broken => Some(true),
            Verdict::NotJudged(_) => None,
        })
        .collect();
    let migration = migrate(&graph, &folders, &given).unwrap();
    let native = folded(&graph, &migration).unwrap();
    let native = native.iter().map(|folded| folded.broken).collect();
    (compat, native, migration)
}

/// Returns the document of `file` in `migration` as its debugging text, for
/// what a test looks for in it; empty where it writes no such file.
fn written(migration: &Migration, file: &str) -> String {
    migration
        .files
        .iter()
        .find(|written| written.file == file)
        .map_or_else(String::new, |written| format!("{:?}", written.document))
}

/// The tree of a payment library that the contexts may reach only through
/// billing's gateway, with a test inside a root, a test outside and a
/// script in a folder with no `__init__.py`.
const PAYMENTS: [File; 15] = [
    ("contexts/__init__.py", Some("contexts")),
    ("contexts/billing/__init__.py", Some("contexts.billing")),
    (
        "contexts/billing/domain/__init__.py",
        Some("contexts.billing.domain"),
    ),
    (
        "contexts/billing/domain/charge.py",
        Some("contexts.billing.domain.charge"),
    ),
    (
        "contexts/billing/infrastructure/__init__.py",
        Some("contexts.billing.infrastructure"),
    ),
    (
        "contexts/billing/infrastructure/gateway.py",
        Some("contexts.billing.infrastructure.gateway"),
    ),
    ("contexts/orders/__init__.py", Some("contexts.orders")),
    (
        "contexts/orders/application/__init__.py",
        Some("contexts.orders.application"),
    ),
    (
        "contexts/orders/application/checkout.py",
        Some("contexts.orders.application.checkout"),
    ),
    (
        "contexts/orders/application/test_totals.py",
        Some("contexts.orders.application.test_totals"),
    ),
    ("contexts/orders/scripts/seed.py", None),
    ("sdk/__init__.py", Some("sdk")),
    ("sdk/pay/__init__.py", Some("sdk.pay")),
    ("sdk/pay/client.py", Some("sdk.pay.client")),
    ("tests/test_checkout.py", None),
];

/// The imports of the payments' tree.
const PAYS: [Import; 7] = [
    (
        "contexts/billing/domain/charge.py",
        "sdk/pay/client.py",
        Loads::ForTypes,
    ),
    (
        "contexts/billing/infrastructure/gateway.py",
        "sdk/pay/client.py",
        Loads::AtImport,
    ),
    (
        "contexts/orders/application/checkout.py",
        "contexts/billing/infrastructure/gateway.py",
        Loads::AtImport,
    ),
    (
        "contexts/orders/application/test_totals.py",
        "contexts/orders/application/checkout.py",
        Loads::AtImport,
    ),
    (
        "contexts/orders/scripts/seed.py",
        "sdk/pay/client.py",
        Loads::AtImport,
    ),
    (
        "tests/test_checkout.py",
        "sdk/pay/client.py",
        Loads::AtImport,
    ),
    (
        "contexts/billing/infrastructure/gateway.py",
        "httpx",
        Loads::AtImport,
    ),
];

/// A `forbidden` contract keeps its verdict on names and on routes, in the universe of the modules that compat's walk names, up to the point that the file asks.
///
/// Scenario: the payments' tree, whose roots are `contexts` and `sdk`, read with `exclude_type_checking_imports`; a contract that the contexts never name the library, with indirect imports allowed, one that they never reach it, and one that names an external package, `httpx`, as a forbidden module.
///
/// Expected behavior:
/// - each keeps compat's verdict: kept on names, since what the domain names it names for types only and the script is no module; broken on routes, by the checkout through the gateway; broken on the external package;
/// - every rule names the universe of the two roots' folders less the script's folder, follows import statements up to `loaded`, and holds possible breaches;
/// - the forbid on names is `direct`, and the rules of the contexts stand in the local file of `contexts`, whose folder is an open unit.
#[test]
fn a_forbidden_contract_keeps_its_verdict_on_names_and_on_routes() {
    let snapshot = tree(&PAYMENTS, &PAYS);
    let file = "[importlinter]\nroot_packages =\n    contexts\n    sdk\nexclude_type_checking_imports = True\ninclude_external_packages = True\n\n[importlinter:contract:names]\nname = Names\ntype = forbidden\nsource_modules =\n    contexts.billing.domain\n    contexts.orders\nforbidden_modules =\n    sdk.pay\nallow_indirect_imports = True\n\n[importlinter:contract:routes]\nname = Routes\ntype = forbidden\nsource_modules =\n    contexts.orders\nforbidden_modules =\n    sdk.pay\n\n[importlinter:contract:outside]\nname = Outside\ntype = forbidden\nsource_modules =\n    contexts.billing\nforbidden_modules =\n    httpx\n";

    let (compat, native, migration) = judged(&snapshot, &["."], file);

    assert_eq!(compat, [Some(false), Some(true), Some(true)]);
    assert_eq!(native, compat);
    assert_eq!(
        migration.universe,
        "(\"//contexts\" union \"//sdk\") except \"//contexts/orders/scripts\""
    );
    assert_eq!(migration.when, "loaded");
    let local = written(&migration, "contexts/ordy.toml");
    assert!(local.contains("Boolean(true)"), "{local}");
    assert!(local.contains("Text(\"hold\")"), "{local}");
    let billing = written(&migration, "contexts/billing/ordy.toml");
    assert!(billing.contains("Text(\"ext:httpx\")"), "{billing}");
    assert!(written(&migration, "ordy.toml").contains("Text(\"contexts\")"));
}

/// A `protected` contract keeps its verdict, each protected module its own forbid on names from every file outside it and outside the allowed importers.
///
/// Scenario: the payments' tree; a contract that protects `sdk.pay` with the gateway's package allowed, and one that protects the package's own file alone, `as_packages = False`, with nothing allowed.
///
/// Expected behavior:
/// - the first is broken, as the domain names the client for types only; the second is kept, since no module names `sdk.pay`'s own file;
/// - each keeps compat's verdict, its rule a forbid on names in the local file of the library's package.
#[test]
fn a_protected_contract_keeps_its_verdict() {
    let snapshot = tree(&PAYMENTS, &PAYS);
    let file = "[importlinter]\nroot_packages =\n    contexts\n    sdk\n\n[importlinter:contract:only-billing]\nname = Only billing\ntype = protected\nprotected_modules =\n    sdk.pay\nallowed_importers =\n    contexts.billing.infrastructure\n\n[importlinter:contract:own]\nname = Own file\ntype = protected\nprotected_modules =\n    sdk.pay\nallowed_importers =\n    sdk\nas_packages = False\n";

    let (compat, native, migration) = judged(&snapshot, &["."], file);

    assert_eq!(native, compat);
    assert_eq!(compat, [Some(true), Some(false)]);
    let local = written(&migration, "sdk/pay/ordy.toml");
    assert!(local.contains("//sdk/pay/__init__.py"), "{local}");
}

/// The tree of a shop of three layers, `web`, `app` and `domain`, where the domain reaches the web by a route through a helper outside the layers.
const SHOP: [File; 8] = [
    ("src/shop/__init__.py", Some("shop")),
    ("src/shop/web.py", Some("shop.web")),
    ("src/shop/app/__init__.py", Some("shop.app")),
    ("src/shop/app/orders.py", Some("shop.app.orders")),
    ("src/shop/domain/__init__.py", Some("shop.domain")),
    (
        "src/shop/domain/test_rules.py",
        Some("shop.domain.test_rules"),
    ),
    ("src/shop/helpers.py", Some("shop.helpers")),
    ("src/shop/cli.py", Some("shop.cli")),
];

/// The imports of the shop.
const SHOPPING: [Import; 4] = [
    ("src/shop/web.py", "src/shop/app/orders.py", Loads::AtImport),
    (
        "src/shop/app/orders.py",
        "src/shop/domain/__init__.py",
        Loads::AtImport,
    ),
    (
        "src/shop/domain/__init__.py",
        "src/shop/helpers.py",
        Loads::AtImport,
    ),
    ("src/shop/helpers.py", "src/shop/web.py", Loads::Later),
];

/// A `layers` contract keeps its verdict as a unit's layers where it has a container, and as forbids where it has none or its container is taken; an `independence` contract as forbids.
///
/// Scenario: the shop, under `src`; a contract with the container `shop`, the layers `web`, `app`, `domain` and an optional `(admin)` that the tree lacks, exhaustive with `cli` and `helpers` excepted; the same layers named whole with no container; a second contract on the container `shop`; and `web` and `domain` independent.
///
/// Expected behavior:
/// - each keeps compat's verdict, each broken by the domain reaching the web through the helper;
/// - the first is a unit at `src/shop` with its layers and `exhaustive`, its optional layer left `optional_absent` and its universe left `universe_narrowed`; the second contract on the container, whose unit is taken, is written as forbids.
#[test]
fn a_layers_contract_keeps_its_verdict_as_a_unit_s_layers_or_as_forbids() {
    let snapshot = tree(&SHOP, &SHOPPING);
    let layers = "layers =\n    web\n    app\n    domain\n    (admin)\n";
    let file = format!(
        "[importlinter]\nroot_package = shop\n\n[importlinter:contract:united]\nname = United\ntype = layers\ncontainers =\n    shop\n{layers}exhaustive = True\nexhaustive_ignores =\n    cli\n    helpers\n\n[importlinter:contract:whole]\nname = Whole\ntype = layers\nlayers =\n    shop.web\n    shop.app\n    shop.domain\n\n[importlinter:contract:taken]\nname = Taken\ntype = layers\ncontainers =\n    shop\n{layers}\n[importlinter:contract:apart]\nname = Apart\ntype = independence\nmodules =\n    shop.web\n    shop.domain\n"
    );

    let (compat, native, migration) = judged(&snapshot, &["src"], &file);

    assert_eq!(compat, [Some(true); 4]);
    assert_eq!(native, compat);
    let causes: Vec<(Cause, &str)> = migration
        .left
        .iter()
        .map(|left| (left.cause, left.contract.as_str()))
        .collect();
    assert!(causes.contains(&(Cause::OptionalAbsent, "united")));
    assert!(causes.contains(&(Cause::UniverseNarrowed, "united")));
    let root = written(&migration, "ordy.toml");
    assert!(
        root.contains("Text(\"src/shop\")") && root.contains("exhaustive"),
        "{root}"
    );
    let united = migration
        .contracts
        .first()
        .map(|contract| contract.rules.clone());
    assert_eq!(
        united,
        Some(vec![
            "shop/layers/app".to_owned(),
            "shop/layers/domain".to_owned()
        ])
    );
}

/// An `acyclic_siblings` contract keeps its verdict as an acyclic rule over each generation's units, a route through a package's own file joining no two of its children.
///
/// Scenario: the shop, whose `domain` imports the helper and the helper the web, so that the children of `shop` form a cycle through `app`; and the same children with the domain's import gone, where the package's own `__init__.py` imports `web` and `domain` imports `shop` itself, a route between children through their package's file alone.
///
/// Expected behavior:
/// - the first is broken and the second kept, as compat judges them;
/// - the rule names the units of the children of `shop`, each open.
#[test]
fn an_acyclic_siblings_contract_keeps_its_verdict_over_units() {
    let file = "[importlinter]\nroot_package = shop\n\n[importlinter:contract:apart]\nname = Apart\ntype = acyclic_siblings\nancestors =\n    shop\ndepth = 0\n";
    let cyclic = tree(&SHOP, &SHOPPING);
    let through: [Import; 3] = [
        ("src/shop/__init__.py", "src/shop/web.py", Loads::AtImport),
        (
            "src/shop/domain/__init__.py",
            "src/shop/__init__.py",
            Loads::AtImport,
        ),
        (
            "src/shop/web.py",
            "src/shop/domain/__init__.py",
            Loads::AtImport,
        ),
    ];
    let acyclic = tree(&SHOP, &through);

    let (compat, native, migration) = judged(&cyclic, &["src"], file);
    let (compat_through, native_through, _) = judged(&acyclic, &["src"], file);

    assert_eq!(
        (compat.clone(), compat_through.clone()),
        (vec![Some(true)], vec![Some(false)])
    );
    assert_eq!((native, native_through), (compat, compat_through));
    let root = written(&migration, "ordy.toml");
    assert!(
        root.contains("unit:web") && root.contains("acyclic"),
        "{root}"
    );
}

/// Each ignored import is written by its label: an exception for design, the accepts of the breaches that it hides for debt and for none, and dropped where it masks no breach or matches no import, each verdict kept.
///
/// Scenario: the payments' tree; a contract that the orders never reach the library, broken by the checkout and its test through the gateway, with the gateway's import of the client ignored under `# allowed:`; the same under `# debt (owner: billing):`; the same with no label; and one with that import ignored as design and, under `warn`, an import that the tree does not hold and the domain's import of the client for types only, which no rule follows to a breach.
///
/// Expected behavior:
/// - every contract is kept, as compat keeps it;
/// - the first's ignore is an exception, which keeps its rule at the top, since its import has no end in the orders; the debt and the unlabelled one each the accepts of the two breaches that the import hides, the checkout's and its test's, named by their ends, in the orders' local file, the debt's owner `billing` from its note;
/// - the import that matches nothing is left `matches_no_import`, and the one that hides no breach `masks_no_breach`.
#[test]
fn each_ignored_import_is_written_by_its_label() {
    let snapshot = tree(&PAYMENTS, &PAYS);
    let contract = |id: &str, ignores: &str| {
        format!(
            "\n[importlinter:contract:{id}]\nname = {id}\ntype = forbidden\nsource_modules =\n    contexts.orders\nforbidden_modules =\n    sdk.pay\nignore_imports =\n{ignores}"
        )
    };
    let gateway = "contexts.billing.infrastructure.gateway -> sdk.pay.client";
    let file = [
        "[importlinter]\nroot_packages =\n    contexts\n    sdk\n".to_owned(),
        contract("design", &format!("    # allowed: the gateway speaks to the library\n    {gateway}\n")),
        contract("debt", &format!("    # debt (owner: billing): moves behind a port\n    #   next quarter\n    {gateway}\n")),
        contract("silent", &format!("    {gateway}\n")),
        contract("stale", &format!("    # design: the gateway\n    {gateway}\n    contexts.orders -> sdk.nothing\n    contexts.billing.domain.charge -> sdk.pay.client\nunmatched_ignore_imports_alerting = warn\n")),
    ]
    .concat();

    let (compat, native, migration) = judged(&snapshot, &["."], &file);

    assert_eq!(compat, [Some(false); 4]);
    assert_eq!(native, compat);
    assert_eq!(
        (migration.ignores.total, migration.ignores.exceptions),
        (6, 2)
    );
    assert_eq!(
        (migration.ignores.accepts, migration.ignores.dropped),
        (4, 2)
    );
    let causes: Vec<Cause> = migration.left.iter().map(|left| left.cause).collect();
    assert_eq!(causes, [Cause::MatchesNoImport, Cause::MasksNoBreach]);
    let written = written(&migration, "contexts/orders/ordy.toml");
    assert!(written.contains("Text(\"billing\")"), "{written}");
    assert!(
        written.contains("moves behind a port next quarter"),
        "{written}"
    );
    assert!(
        written.contains("//contexts/orders/application/checkout.py"),
        "{written}"
    );
}

/// A contract that the compatible reading does not judge is not migrated, with its reason, and the others are.
///
/// Scenario: the payments' tree; a contract of a custom type that `contract_types` names, one of a module that the tree lacks, and one that is judged.
///
/// Expected behavior:
/// - the first two are not migrated, each with compat's reason, and left `not_migrated`; the third is migrated.
#[test]
fn a_contract_that_compat_does_not_judge_is_not_migrated() {
    let snapshot = tree(&PAYMENTS, &PAYS);
    let file = "[importlinter]\nroot_packages =\n    contexts\n    sdk\ncontract_types =\n    conditional: plugins.Conditional\n\n[importlinter:contract:custom]\nname = Custom\ntype = conditional\n\n[importlinter:contract:ghost]\nname = Ghost\ntype = independence\nmodules =\n    sdk.ghost\n    sdk.pay\n\n[importlinter:contract:judged]\nname = Judged\ntype = independence\nmodules =\n    contexts.billing\n    contexts.orders\n";

    let (compat, native, migration) = judged(&snapshot, &["."], file);

    assert_eq!(native, compat);
    let states: Vec<bool> = migration
        .contracts
        .iter()
        .map(|contract| contract.state == State::Migrated)
        .collect();
    assert_eq!(states, [false, false, true]);
    let causes: Vec<Cause> = migration.left.iter().map(|left| left.cause).collect();
    assert_eq!(causes, [Cause::NotMigrated, Cause::NotMigrated]);
}
