// SPDX-License-Identifier: MIT OR Apache-2.0
//! The chains of a pair, which share no import: the shortest route from the importing module to the imported one with no step in either, and of the shortest the first; then the same without that route's imports; until none is left; listed in the order of their modules (4.2, 4.3 and 5.1 of `docs/spec/compat.md`).

use graph::{Graph, Head};
use ordy_compat::{Given, InTurn, Report, check_modules, options};

use super::cases::{Listed, built};

mod left_out;

/// Returns the report of the contracts `contracts`, written in the INI form below a session whose root package is `shop` and which reads external packages, on the graph of `modules`, whose names stand for the external packages `externals`, and of `imports`.
#[expect(
    clippy::unwrap_used,
    reason = "contracts that do not read, or a check that refuses them, fail the test, as an assertion does: only the tests write them"
)]
fn checked(
    (modules, externals): (&[&str], &[&str]),
    imports: &[(&str, &str)],
    contracts: &str,
) -> Report {
    let listed = Listed {
        modules: modules.iter().map(|name| (*name).to_owned()).collect(),
        externals: externals.iter().map(|name| (*name).to_owned()).collect(),
        imports: imports
            .iter()
            .map(|(from, to)| ((*from).to_owned(), (*to).to_owned()))
            .collect(),
    };
    let snapshot = built(&listed);
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let text = format!(
        "[importlinter]\nroot_package = shop\ninclude_external_packages = True\n{contracts}"
    );
    let read = options(&Given::Ini(text)).unwrap().unwrap();
    check_modules(&graph, &read, &InTurn).unwrap()
}

/// Returns each pair of each contract of `report`, in order, by its contract's id, its importer and its imported, with its chains, each written as its modules joined by ` -> `.
fn listed(report: &Report) -> Vec<(String, String, String, Vec<String>)> {
    report
        .contracts
        .iter()
        .flat_map(|contract| {
            contract.pairs.iter().map(|pair| {
                (
                    contract.id.clone(),
                    pair.importer.clone(),
                    pair.imported.clone(),
                    pair.chains.iter().map(|chain| chain.join(" -> ")).collect(),
                )
            })
        })
        .collect()
}

/// Returns the pair of `id`, from `from` to `to`, with `chains`, as [`listed`] gives it.
fn pair(
    id: &str,
    (from, to): (&str, &str),
    chains: &[&str],
) -> (String, String, String, Vec<String>) {
    (
        id.to_owned(),
        from.to_owned(),
        to.to_owned(),
        chains.iter().map(|chain| (*chain).to_owned()).collect(),
    )
}

/// A route that the importing module's own files lead into, and that goes on through the imported module's files, is listed once, from the file that crosses to the file that it crosses into.
///
/// Scenario: in `shop`, `shop.low` holds four modules, `m1` to `m3` each importing `m0`, and `m0` imports `shop.high.k0`; `shop.high` holds three, each importing the next, `k2` importing `k0`; a `forbidden` contract from `shop.low` to `shop.high`, and a `layers` contract with `shop.high` above `shop.low`.
///
/// Expected behavior:
/// - each contract is broken by the one pair from `shop.low` to `shop.high`;
/// - each pair has one chain, `shop.low.m0 -> shop.high.k0`: every route from `m1`, `m2` or `m3` takes a step in `m0`, and every route to `k1` or `k2` a step in `k0`, as import-linter 2.15 lists them too.
#[test]
fn a_route_that_the_importing_module_s_own_files_lead_into_is_listed_once() {
    let modules = [
        "shop",
        "shop.low",
        "shop.low.m0",
        "shop.low.m1",
        "shop.low.m2",
        "shop.low.m3",
        "shop.high",
        "shop.high.k0",
        "shop.high.k1",
        "shop.high.k2",
    ];
    let imports = [
        ("shop.low.m1", "shop.low.m0"),
        ("shop.low.m2", "shop.low.m0"),
        ("shop.low.m3", "shop.low.m0"),
        ("shop.low.m0", "shop.high.k0"),
        ("shop.high.k0", "shop.high.k1"),
        ("shop.high.k1", "shop.high.k2"),
        ("shop.high.k2", "shop.high.k0"),
    ];
    let contracts = "\n[importlinter:contract:forbidden]\nname = forbidden\ntype = forbidden\nsource_modules = shop.low\nforbidden_modules = shop.high\n\n[importlinter:contract:layers]\nname = layers\ntype = layers\nlayers =\n    shop.high\n    shop.low\n";

    let report = checked((&modules, &[]), &imports, contracts);

    let chain = ["shop.low.m0 -> shop.high.k0"];
    assert_eq!(
        listed(&report),
        [
            pair("forbidden", ("shop.low", "shop.high"), &chain),
            pair("layers", ("shop.low", "shop.high"), &chain),
        ]
    );
}

/// Routes through one module outside both share no import: once a chain is listed, its imports are taken out, and the next is the first of the shortest that is left.
///
/// Scenario: in `shop`, `shop.a.x` and `shop.a.y` each import `shop.m`, which imports `shop.b.x`, `shop.b.y` and the external package `requests`; a `forbidden` contract from `shop.a` to `shop.b`, one from `shop.a` to `requests`, and an `independence` contract of `shop.a` and `shop.b`.
///
/// Expected behavior:
/// - the first contract and the third are broken by the pair from `shop.a` to `shop.b`, each with two chains: `shop.a.x -> shop.m -> shop.b.x`, the first of the four shortest, by the order of their files; then, its two imports taken out, `shop.a.y -> shop.m -> shop.b.y`; then none, as every import from `shop.a` is taken;
/// - the second is broken by the pair from `shop.a` to `requests`, with one chain, `shop.a.x -> shop.m -> requests`, since every other route takes the import into `requests`;
/// - import-linter 2.15 lists two chains for `forbidden` too, but may pair the files the other way, `shop.a.x -> shop.m -> shop.b.y` and `shop.a.y -> shop.m -> shop.b.x`, as the first of equal chains that it finds is not fixed; for `independence` it lists one route, its four ends grouped, as 5.1 says.
#[test]
fn routes_through_one_module_outside_both_share_no_import() {
    let modules = [
        "shop", "shop.a", "shop.a.x", "shop.a.y", "shop.m", "shop.b", "shop.b.x", "shop.b.y",
    ];
    let imports = [
        ("shop.a.x", "shop.m"),
        ("shop.a.y", "shop.m"),
        ("shop.m", "shop.b.x"),
        ("shop.m", "shop.b.y"),
        ("shop.m", "requests"),
    ];
    let contracts = "\n[importlinter:contract:forbidden]\nname = forbidden\ntype = forbidden\nsource_modules = shop.a\nforbidden_modules = shop.b\n\n[importlinter:contract:outside]\nname = outside\ntype = forbidden\nsource_modules = shop.a\nforbidden_modules = requests\n\n[importlinter:contract:independence]\nname = independence\ntype = independence\nmodules =\n    shop.a\n    shop.b\n";

    let report = checked((&modules, &["requests"]), &imports, contracts);

    let two = [
        "shop.a.x -> shop.m -> shop.b.x",
        "shop.a.y -> shop.m -> shop.b.y",
    ];
    assert_eq!(
        listed(&report),
        [
            pair("forbidden", ("shop.a", "shop.b"), &two),
            pair(
                "outside",
                ("shop.a", "requests"),
                &["shop.a.x -> shop.m -> requests"],
            ),
            pair("independence", ("shop.a", "shop.b"), &two),
        ]
    );
}

/// Routes that part after an import that they share are one chain: once it is listed, the import is taken out, and no route is left that starts with it.
///
/// Scenario: in `shop`, `shop.a.x` imports `shop.m`, which imports `shop.n` and `shop.o`; `shop.n` imports `shop.b.x` and `shop.o` imports `shop.b.y`; a `forbidden` contract from `shop.a` to `shop.b` and a `layers` contract with `shop.b` above `shop.a`.
///
/// Expected behavior:
/// - each contract is broken by the pair from `shop.a` to `shop.b` with the one chain `shop.a.x -> shop.m -> shop.n -> shop.b.x`, the first of the two shortest, by the order of their files, and not also `shop.a.x -> shop.m -> shop.o -> shop.b.y`, which takes its first import again;
/// - import-linter 2.15 lists one chain for each too, but through `shop.n` in some runs and through `shop.o` in others.
#[test]
fn routes_that_part_after_an_import_that_they_share_are_one_chain() {
    let modules = [
        "shop", "shop.a", "shop.a.x", "shop.m", "shop.n", "shop.o", "shop.b", "shop.b.x",
        "shop.b.y",
    ];
    let imports = [
        ("shop.a.x", "shop.m"),
        ("shop.m", "shop.n"),
        ("shop.m", "shop.o"),
        ("shop.n", "shop.b.x"),
        ("shop.o", "shop.b.y"),
    ];
    let contracts = "\n[importlinter:contract:forbidden]\nname = forbidden\ntype = forbidden\nsource_modules = shop.a\nforbidden_modules = shop.b\n\n[importlinter:contract:layers]\nname = layers\ntype = layers\nlayers =\n    shop.b\n    shop.a\n";

    let report = checked((&modules, &[]), &imports, contracts);

    let one = ["shop.a.x -> shop.m -> shop.n -> shop.b.x"];
    assert_eq!(
        listed(&report),
        [
            pair("forbidden", ("shop.a", "shop.b"), &one),
            pair("layers", ("shop.a", "shop.b"), &one),
        ]
    );
}

/// A pair's direct imports are each a chain, the shortest, and a longer route is a chain where no import of it is taken; the chains are listed in the order of their modules.
///
/// Scenario: in `shop`, `shop.a.x` imports `shop.b.x`, `shop.a.y` and `shop.m`; `shop.m` imports `shop.b.x` and `shop.n`, which imports `shop.b.y`; `shop.a.y` imports `shop.b.y`; a `forbidden` contract from `shop.a` to `shop.b`, and the same with `allow_indirect_imports = True`.
///
/// Expected behavior:
/// - the first is broken by the pair from `shop.a` to `shop.b` with three chains, in the order of their modules: `shop.a.x -> shop.b.x`, `shop.a.x -> shop.m -> shop.b.x` and `shop.a.y -> shop.b.y`: the two direct imports, and the route whose imports neither takes; not `shop.a.x -> shop.m -> shop.n -> shop.b.y`, whose first import that route took, nor a route through `shop.a.y`, which steps in `shop.a`; as import-linter 2.15 lists them;
/// - the second is broken by the same pair with the two imports alone, `shop.a.x -> shop.b.x` and `shop.a.y -> shop.b.y`.
#[test]
fn a_pair_of_files_joined_directly_is_listed_by_its_import_alone() {
    let modules = [
        "shop", "shop.a", "shop.a.x", "shop.a.y", "shop.m", "shop.n", "shop.b", "shop.b.x",
        "shop.b.y",
    ];
    let imports = [
        ("shop.a.x", "shop.b.x"),
        ("shop.a.x", "shop.a.y"),
        ("shop.a.x", "shop.m"),
        ("shop.m", "shop.b.x"),
        ("shop.m", "shop.n"),
        ("shop.n", "shop.b.y"),
        ("shop.a.y", "shop.b.y"),
    ];
    let contracts = "\n[importlinter:contract:reaching]\nname = reaching\ntype = forbidden\nsource_modules = shop.a\nforbidden_modules = shop.b\n\n[importlinter:contract:naming]\nname = naming\ntype = forbidden\nsource_modules = shop.a\nforbidden_modules = shop.b\nallow_indirect_imports = True\n";

    let report = checked((&modules, &[]), &imports, contracts);

    assert_eq!(
        listed(&report),
        [
            pair(
                "reaching",
                ("shop.a", "shop.b"),
                &[
                    "shop.a.x -> shop.b.x",
                    "shop.a.x -> shop.m -> shop.b.x",
                    "shop.a.y -> shop.b.y",
                ],
            ),
            pair(
                "naming",
                ("shop.a", "shop.b"),
                &["shop.a.x -> shop.b.x", "shop.a.y -> shop.b.y"],
            ),
        ]
    );
}

/// Where every file of one module imports every file of another, each import is a chain, as import-linter 2.15 lists them.
///
/// Scenario: in `shop`, each of the 100 modules of `shop.low` imports each of the 20 of `shop.high`; a `forbidden` contract from `shop.low` to `shop.high`, and a `layers` contract with `shop.high` above `shop.low`.
///
/// Expected behavior:
/// - each contract is broken by the one pair from `shop.low` to `shop.high`;
/// - each pair has 2,000 chains, the imports themselves, one for each module of `shop.low` and module of `shop.high`, and no other.
#[test]
fn every_pair_of_files_of_two_modules_joined_is_listed() {
    let low: Vec<String> = (0..100).map(|at| format!("shop.low.m{at:03}")).collect();
    let high: Vec<String> = (0..20).map(|at| format!("shop.high.k{at:02}")).collect();
    let mut modules = vec!["shop", "shop.low", "shop.high"];
    modules.extend(low.iter().chain(&high).map(String::as_str));
    let imports: Vec<(&str, &str)> = low
        .iter()
        .flat_map(|from| high.iter().map(move |to| (from.as_str(), to.as_str())))
        .collect();
    let contracts = "\n[importlinter:contract:forbidden]\nname = forbidden\ntype = forbidden\nsource_modules = shop.low\nforbidden_modules = shop.high\n\n[importlinter:contract:layers]\nname = layers\ntype = layers\nlayers =\n    shop.high\n    shop.low\n";

    let report = checked((&modules, &[]), &imports, contracts);

    let every: Vec<String> = imports
        .iter()
        .map(|(from, to)| format!("{from} -> {to}"))
        .collect();
    let every: Vec<&str> = every.iter().map(String::as_str).collect();
    assert_eq!(
        listed(&report),
        [
            pair("forbidden", ("shop.low", "shop.high"), &every),
            pair("layers", ("shop.low", "shop.high"), &every),
        ]
    );
}

/// Where every route goes through one module outside both, each import out of it is one chain.
///
/// Scenario: in `shop`, each of the 100 modules of `shop.low` imports `shop.mid`, which imports each of the 20 of `shop.high`; a `forbidden` contract from `shop.low` to `shop.high`, and a `layers` contract with `shop.high` above `shop.low`.
///
/// Expected behavior:
/// - each contract is broken by the one pair from `shop.low` to `shop.high`;
/// - each pair has 20 chains, the first module of `shop.low` through `shop.mid` to the first of `shop.high`, the second to the second, and so on to the twentieth: each takes one import out of `shop.mid`, and none is left after the twentieth;
/// - import-linter 2.15 lists 20 chains for `forbidden` too, each to another module of `shop.high`, from modules of `shop.low` that it does not fix; for `layers` it lists one route, its 100 first modules and 20 last grouped.
#[test]
fn routes_through_one_module_give_a_chain_for_each_import_out_of_it() {
    let low: Vec<String> = (0..100).map(|at| format!("shop.low.m{at:03}")).collect();
    let high: Vec<String> = (0..20).map(|at| format!("shop.high.k{at:02}")).collect();
    let mut modules = vec!["shop", "shop.low", "shop.high", "shop.mid"];
    modules.extend(low.iter().chain(&high).map(String::as_str));
    let imports: Vec<(&str, &str)> = low
        .iter()
        .map(|from| (from.as_str(), "shop.mid"))
        .chain(high.iter().map(|to| ("shop.mid", to.as_str())))
        .collect();
    let contracts = "\n[importlinter:contract:forbidden]\nname = forbidden\ntype = forbidden\nsource_modules = shop.low\nforbidden_modules = shop.high\n\n[importlinter:contract:layers]\nname = layers\ntype = layers\nlayers =\n    shop.high\n    shop.low\n";

    let report = checked((&modules, &[]), &imports, contracts);

    let twenty: Vec<String> = low
        .iter()
        .zip(&high)
        .map(|(from, to)| format!("{from} -> shop.mid -> {to}"))
        .collect();
    let twenty: Vec<&str> = twenty.iter().map(String::as_str).collect();
    assert_eq!(
        listed(&report),
        [
            pair("forbidden", ("shop.low", "shop.high"), &twenty),
            pair("layers", ("shop.low", "shop.high"), &twenty),
        ]
    );
}

/// A cycle that every module of one side reaches through one import is one chain, and its pair's breaches end where its routes enter the cycle: a `forbidden` contract's forbid for a pair avoids the forbidden module's files, as a layer's forbid avoids the layers above it, so that a route that goes on through them is no breach.
///
/// Scenario: in `shop`, each of the 600 modules of `shop.low` but the first imports the first, `shop.low.m000`, which imports `shop.high.k000`; each of the 600 modules of `shop.high` imports the next, the last the first; a `forbidden` contract from `shop.low` to `shop.high`, and a `layers` contract with `shop.high` above `shop.low`.
///
/// Expected behavior:
/// - each contract is broken by the one pair from `shop.low` to `shop.high`, with the one chain `shop.low.m000 -> shop.high.k000`, as import-linter 2.15 lists it;
/// - the check ends at once: judged without the set to avoid, the `forbidden` contract would have a breach for each of the 360,000 pairs of files.
#[test]
fn a_cycle_that_one_side_reaches_through_one_import_is_one_chain() {
    let low: Vec<String> = (0..600).map(|at| format!("shop.low.m{at:03}")).collect();
    let high: Vec<String> = (0..600).map(|at| format!("shop.high.k{at:03}")).collect();
    let mut modules = vec!["shop", "shop.low", "shop.high"];
    modules.extend(low.iter().chain(&high).map(String::as_str));
    let mut imports: Vec<(&str, &str)> = low
        .iter()
        .skip(1)
        .map(|from| (from.as_str(), "shop.low.m000"))
        .collect();
    imports.push(("shop.low.m000", "shop.high.k000"));
    imports.extend(
        high.iter()
            .zip(high.iter().cycle().skip(1))
            .map(|(from, to)| (from.as_str(), to.as_str())),
    );
    let contracts = "\n[importlinter:contract:forbidden]\nname = forbidden\ntype = forbidden\nsource_modules = shop.low\nforbidden_modules = shop.high\n\n[importlinter:contract:layers]\nname = layers\ntype = layers\nlayers =\n    shop.high\n    shop.low\n";

    let report = checked((&modules, &[]), &imports, contracts);

    let one = ["shop.low.m000 -> shop.high.k000"];
    assert_eq!(
        listed(&report),
        [
            pair("forbidden", ("shop.low", "shop.high"), &one),
            pair("layers", ("shop.low", "shop.high"), &one),
        ]
    );
}

/// A pair with a chain for each of many imports is listed from one search for each length of route, and not one for each chain.
///
/// Scenario: in `shop`, `shop.low.x` imports each of the 1,500 modules of `shop.mid`, each of which imports its own module of `shop.high`; a `forbidden` contract from `shop.low` to `shop.high`, and a `layers` contract with `shop.high` above `shop.low`.
///
/// Expected behavior:
/// - each contract is broken by the one pair from `shop.low` to `shop.high`, with 1,500 chains, `shop.low.x` through each module of `shop.mid` to its own of `shop.high`, as import-linter 2.15 lists them;
/// - the check ends at once: a search for each chain, with the imports of those before it taken out, would walk the 1,500 imports of `shop.low.x` 1,500 times.
#[test]
fn a_pair_of_many_chains_is_listed_from_one_search_for_each_length() {
    let mid: Vec<String> = (0..1500).map(|at| format!("shop.mid.p{at:04}")).collect();
    let high: Vec<String> = (0..1500).map(|at| format!("shop.high.k{at:04}")).collect();
    let mut modules = vec!["shop", "shop.low", "shop.low.x", "shop.mid", "shop.high"];
    modules.extend(mid.iter().chain(&high).map(String::as_str));
    let imports: Vec<(&str, &str)> = mid
        .iter()
        .map(|to| ("shop.low.x", to.as_str()))
        .chain(
            mid.iter()
                .zip(&high)
                .map(|(from, to)| (from.as_str(), to.as_str())),
        )
        .collect();
    let contracts = "\n[importlinter:contract:forbidden]\nname = forbidden\ntype = forbidden\nsource_modules = shop.low\nforbidden_modules = shop.high\n\n[importlinter:contract:layers]\nname = layers\ntype = layers\nlayers =\n    shop.high\n    shop.low\n";

    let report = checked((&modules, &[]), &imports, contracts);

    let each: Vec<String> = mid
        .iter()
        .zip(&high)
        .map(|(through, to)| format!("shop.low.x -> {through} -> {to}"))
        .collect();
    let each: Vec<&str> = each.iter().map(String::as_str).collect();
    assert_eq!(
        listed(&report),
        [
            pair("forbidden", ("shop.low", "shop.high"), &each),
            pair("layers", ("shop.low", "shop.high"), &each),
        ]
    );
}
