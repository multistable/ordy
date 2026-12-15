// SPDX-License-Identifier: MIT OR Apache-2.0
//! The routes that are no chain of a pair: those through another element of a `layers` contract, through a module outside the root packages, or by an ignored import, an import into an external package among them, each left out as the contract's rule leaves it out (3.7, 4.2, 4.3 and 5.1 of `docs/spec/compat.md`).

use ordy_compat::Verdict;

use super::{checked, listed, pair};

/// A route through another element of a `layers` contract is no chain of a pair, and makes no pair, as import-linter 2.15 judges it.
///
/// Scenario: in `shop`, `shop.low.x` imports `shop.high.a`, which imports `shop.mid.b`; a `layers` contract with `shop.high` above `shop.mid` above `shop.low`.
///
/// Expected behavior:
/// - the contract is broken by the pair from `shop.low` to `shop.high` alone, with the one chain `shop.low.x -> shop.high.a`;
/// - no pair runs from `shop.low` to `shop.mid`: its one route steps in `shop.high`, and `shop.high` may import `shop.mid`.
#[test]
fn a_route_through_another_layer_is_no_chain_of_a_pair() {
    let modules = [
        "shop",
        "shop.high",
        "shop.high.a",
        "shop.mid",
        "shop.mid.b",
        "shop.low",
        "shop.low.x",
    ];
    let imports = [("shop.low.x", "shop.high.a"), ("shop.high.a", "shop.mid.b")];
    let contracts = "\n[importlinter:contract:layers]\nname = layers\ntype = layers\nlayers =\n    shop.high\n    shop.mid\n    shop.low\n";

    let report = checked((&modules, &[]), &imports, contracts);

    assert_eq!(
        listed(&report),
        [pair(
            "layers",
            ("shop.low", "shop.high"),
            &["shop.low.x -> shop.high.a"],
        )]
    );
}

/// A route through a module outside the root packages is no chain, as import-linter 2.15 reads no import of such a module.
///
/// Scenario: in `shop`, `shop.a.x` imports `shop.b.x` and `other.m`, a module of the tree outside the root package `shop`, which imports `shop.b.x`; a `forbidden` contract from `shop.a` to `shop.b`.
///
/// Expected behavior:
/// - the contract is broken by the pair from `shop.a` to `shop.b` with the one chain `shop.a.x -> shop.b.x`, and not `shop.a.x -> other.m -> shop.b.x`, whose imports neither take.
#[test]
fn a_route_through_a_module_outside_the_root_packages_is_no_chain() {
    let modules = [
        "shop", "shop.a", "shop.a.x", "shop.b", "shop.b.x", "other", "other.m",
    ];
    let imports = [
        ("shop.a.x", "shop.b.x"),
        ("shop.a.x", "other.m"),
        ("other.m", "shop.b.x"),
    ];
    let contracts = "\n[importlinter:contract:forbidden]\nname = forbidden\ntype = forbidden\nsource_modules = shop.a\nforbidden_modules = shop.b\n";

    let report = checked((&modules, &[]), &imports, contracts);

    assert_eq!(
        listed(&report),
        [pair(
            "forbidden",
            ("shop.a", "shop.b"),
            &["shop.a.x -> shop.b.x"],
        )]
    );
}

/// An ignored import is no step of a chain, on a route shorter than the one listed as on any other.
///
/// Scenario: in `shop`, `shop.a.x` imports `shop.m`, which imports `shop.b.x`, and `shop.n`, which imports `shop.o`, which imports `shop.b.x`; a `forbidden` contract from `shop.a` to `shop.b` and a `layers` contract with `shop.b` above `shop.a`, each ignoring `shop.m -> shop.b.x`.
///
/// Expected behavior:
/// - each contract is broken by the pair from `shop.a` to `shop.b` with the one chain `shop.a.x -> shop.n -> shop.o -> shop.b.x`, and not `shop.a.x -> shop.m -> shop.b.x`, as import-linter 2.15 lists them.
#[test]
fn an_ignored_import_on_a_shorter_route_is_no_step_of_a_chain() {
    let modules = [
        "shop", "shop.a", "shop.a.x", "shop.m", "shop.n", "shop.o", "shop.b", "shop.b.x",
    ];
    let imports = [
        ("shop.a.x", "shop.m"),
        ("shop.m", "shop.b.x"),
        ("shop.a.x", "shop.n"),
        ("shop.n", "shop.o"),
        ("shop.o", "shop.b.x"),
    ];
    let contracts = "\n[importlinter:contract:forbidden]\nname = forbidden\ntype = forbidden\nsource_modules = shop.a\nforbidden_modules = shop.b\nignore_imports = shop.m -> shop.b.x\n\n[importlinter:contract:layers]\nname = layers\ntype = layers\nlayers =\n    shop.b\n    shop.a\nignore_imports = shop.m -> shop.b.x\n";

    let report = checked((&modules, &[]), &imports, contracts);

    let one = ["shop.a.x -> shop.n -> shop.o -> shop.b.x"];
    assert_eq!(
        listed(&report),
        [
            pair("forbidden", ("shop.a", "shop.b"), &one),
            pair("layers", ("shop.a", "shop.b"), &one),
        ]
    );
}

/// An ignored direct import into the imported module is no chain.
///
/// Scenario: in `shop`, `shop.a.x` imports `shop.b.x` and `shop.m`, which imports `shop.b.x`; a `forbidden` contract from `shop.a` to `shop.b` and a `layers` contract with `shop.b` above `shop.a`, each ignoring `shop.a.x -> shop.b.x`.
///
/// Expected behavior:
/// - each contract is broken by the pair from `shop.a` to `shop.b` with the one chain `shop.a.x -> shop.m -> shop.b.x`, and not `shop.a.x -> shop.b.x`, as import-linter 2.15 lists them.
#[test]
fn an_ignored_direct_import_is_no_chain() {
    let modules = ["shop", "shop.a", "shop.a.x", "shop.m", "shop.b", "shop.b.x"];
    let imports = [
        ("shop.a.x", "shop.b.x"),
        ("shop.a.x", "shop.m"),
        ("shop.m", "shop.b.x"),
    ];
    let contracts = "\n[importlinter:contract:forbidden]\nname = forbidden\ntype = forbidden\nsource_modules = shop.a\nforbidden_modules = shop.b\nignore_imports = shop.a.x -> shop.b.x\n\n[importlinter:contract:layers]\nname = layers\ntype = layers\nlayers =\n    shop.b\n    shop.a\nignore_imports = shop.a.x -> shop.b.x\n";

    let report = checked((&modules, &[]), &imports, contracts);

    let one = ["shop.a.x -> shop.m -> shop.b.x"];
    assert_eq!(
        listed(&report),
        [
            pair("forbidden", ("shop.a", "shop.b"), &one),
            pair("layers", ("shop.a", "shop.b"), &one),
        ]
    );
}

/// A pair joined by a direct import lists no route through another layer beside it.
///
/// Scenario: in `shop`, `shop.low.y` imports `shop.mid.b` and `shop.high.a`, which imports `shop.mid.b`; a `layers` contract with `shop.high` above `shop.mid` above `shop.low`.
///
/// Expected behavior:
/// - the contract is broken by the pair from `shop.low` to `shop.high`, with the chain `shop.low.y -> shop.high.a`, and the pair from `shop.low` to `shop.mid`, with the one chain `shop.low.y -> shop.mid.b`: not `shop.low.y -> shop.high.a -> shop.mid.b`, which shares no import with it but steps in `shop.high`; as import-linter 2.15 lists them.
#[test]
fn a_pair_joined_directly_lists_no_route_through_another_layer() {
    let modules = [
        "shop",
        "shop.high",
        "shop.high.a",
        "shop.mid",
        "shop.mid.b",
        "shop.low",
        "shop.low.y",
    ];
    let imports = [
        ("shop.low.y", "shop.mid.b"),
        ("shop.low.y", "shop.high.a"),
        ("shop.high.a", "shop.mid.b"),
    ];
    let contracts = "\n[importlinter:contract:layers]\nname = layers\ntype = layers\nlayers =\n    shop.high\n    shop.mid\n    shop.low\n";

    let report = checked((&modules, &[]), &imports, contracts);

    assert_eq!(
        listed(&report),
        [
            pair(
                "layers",
                ("shop.low", "shop.high"),
                &["shop.low.y -> shop.high.a"],
            ),
            pair(
                "layers",
                ("shop.low", "shop.mid"),
                &["shop.low.y -> shop.mid.b"]
            ),
        ]
    );
}

/// A shorter route through another layer is no chain of a pair, and the longer route around it is.
///
/// Scenario: in `shop`, `shop.low.x` imports `shop.high.a`, which imports `shop.mid.b`, and `shop.out.p`, which imports `shop.out.q`, which imports `shop.mid.b`; a `layers` contract with `shop.high` above `shop.mid` above `shop.low`.
///
/// Expected behavior:
/// - the contract is broken by the pair from `shop.low` to `shop.high`, with the chain `shop.low.x -> shop.high.a`, and by the pair from `shop.low` to `shop.mid`, with the one chain `shop.low.x -> shop.out.p -> shop.out.q -> shop.mid.b`, and not the shorter `shop.low.x -> shop.high.a -> shop.mid.b`, which steps in `shop.high`; as import-linter 2.15 lists them.
#[test]
fn a_shorter_route_through_another_layer_is_no_chain_of_a_pair() {
    let modules = [
        "shop",
        "shop.high",
        "shop.high.a",
        "shop.mid",
        "shop.mid.b",
        "shop.low",
        "shop.low.x",
        "shop.out",
        "shop.out.p",
        "shop.out.q",
    ];
    let imports = [
        ("shop.low.x", "shop.high.a"),
        ("shop.high.a", "shop.mid.b"),
        ("shop.low.x", "shop.out.p"),
        ("shop.out.p", "shop.out.q"),
        ("shop.out.q", "shop.mid.b"),
    ];
    let contracts = "\n[importlinter:contract:layers]\nname = layers\ntype = layers\nlayers =\n    shop.high\n    shop.mid\n    shop.low\n";

    let report = checked((&modules, &[]), &imports, contracts);

    assert_eq!(
        listed(&report),
        [
            pair(
                "layers",
                ("shop.low", "shop.high"),
                &["shop.low.x -> shop.high.a"],
            ),
            pair(
                "layers",
                ("shop.low", "shop.mid"),
                &["shop.low.x -> shop.out.p -> shop.out.q -> shop.mid.b"],
            ),
        ]
    );
}

/// An ignored import whose imported side has a wildcard leaves out each import into an external package that it names, and one without a wildcard the import into the package that it names alone.
///
/// Scenario: in `shop`, `shop.a.x` imports the external packages `requests` and `yaml`; two `forbidden` contracts from `shop.a` to `requests` and `yaml`, one ignoring `shop.a.x -> *` and the other `shop.a.x -> requests`.
///
/// Expected behavior:
/// - the first is kept, its ignored import leaving out 2 imports, `*` naming each external package of one part;
/// - the second is broken by the one pair from `shop.a` to `yaml`, with the chain `shop.a.x -> yaml`, its ignored import leaving out 1.
#[test]
fn an_ignored_import_leaves_out_the_imports_into_the_external_packages_that_it_names() {
    let modules = ["shop", "shop.a", "shop.a.x"];
    let externals = ["requests", "yaml"];
    let imports = [("shop.a.x", "requests"), ("shop.a.x", "yaml")];
    let forbidden = |id: &str, ignored: &str| {
        format!(
            "\n[importlinter:contract:{id}]\nname = {id}\ntype = forbidden\nsource_modules = shop.a\nforbidden_modules =\n    requests\n    yaml\nignore_imports = {ignored}\n"
        )
    };
    let contracts =
        forbidden("wild", "shop.a.x -> *") + &forbidden("plain", "shop.a.x -> requests");

    let report = checked((&modules, &externals), &imports, &contracts);

    let judged: Vec<(&str, &Verdict, usize)> = report
        .contracts
        .iter()
        .map(|contract| (contract.id.as_str(), &contract.verdict, contract.ignored))
        .collect();
    assert_eq!(
        judged,
        [("wild", &Verdict::Kept, 2), ("plain", &Verdict::Broken, 1)]
    );
    assert_eq!(
        listed(&report),
        [pair("plain", ("shop.a", "yaml"), &["shop.a.x -> yaml"])]
    );
}
