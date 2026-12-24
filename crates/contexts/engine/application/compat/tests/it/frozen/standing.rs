// SPDX-License-Identifier: MIT OR Apache-2.0
//! Contracts on an external package that the tree itself holds, outside the root packages, each migrated, where the rule names the package by its path (2.8 of `docs/spec/migrate.md`), and frozen back, where that package is a root package of the file: each has the verdict that it had, or its rules are listed with why (7.3 and 7.4 there).

use graph::{Graph, Head, TOP};
use ordy_compat::{Frozen, Given, Listing, freeze, migrate};

use super::declared::{document, forbid_of, listed, table, text, tree};
use super::judged::{frozen, held, read_from_the_top};

/// Each way in which a tree holds `tests`: the file that is imported, and
/// the files that it holds, each with its module, none of one that no import
/// can name.
const HELD: [(&str, &[(&str, &str)]); 3] = [
    (
        "tests/helpers.py",
        &[
            ("tests/__init__.py", "tests"),
            ("tests/helpers.py", "tests.helpers"),
            ("tests/some-data/make.py", ""),
        ],
    ),
    ("tests/helpers.py", &[("tests/helpers.py", "tests.helpers")]),
    ("tests.py", &[("tests.py", "tests")]),
];

/// The options of a contract of each form that keeps `pkg.a` from `tests`, but the one that forbids an external package beside it.
const CONTRACTS: [&str; 6] = [
    "type = forbidden\nsource_modules =\n    pkg.a\nforbidden_modules =\n    tests\n",
    "type = forbidden\nsource_modules =\n    pkg.a\nforbidden_modules =\n    tests\nallow_indirect_imports = True\n",
    "type = layers\nlayers =\n    pkg.b\n    tests\n    pkg.a\n",
    "type = independence\nmodules =\n    pkg.a\n    tests\n",
    "type = independence\nmodules =\n    pkg.a\n    pkg.c\n    tests\n",
    "type = protected\nprotected_modules =\n    tests\nallowed_importers =\n    pkg.b\n",
];

/// The contract that forbids `tests` and an external package.
const BESIDE: &str =
    "type = forbidden\nsource_modules =\n    pkg.a\nforbidden_modules =\n    httpx\n    tests\n";

/// Returns the contract file whose one contract, `one`, is `contract`, and what its rules, migrated on `graph`, are frozen to there.
#[expect(
    clippy::unwrap_used,
    reason = "a file that a test writes and that does not migrate fails the test, as an assertion does"
)]
fn refrozen(graph: &Graph<'_, Head>, contract: &str) -> (String, Frozen) {
    let given = format!(
        "[importlinter]\nroot_packages =\n    pkg\ninclude_external_packages = True\n\n[importlinter:contract:one]\nname = one\n{contract}"
    );
    let migration = migrate(graph, &[TOP.to_owned()], &Given::Ini(given.clone())).unwrap();
    (given, freeze(graph, &super::declared(&migration)))
}

/// Returns the verdict of the contract file whose one contract is `contract`, that of the file that its rules, migrated on `graph`, are frozen to there, and what is listed of them.
fn round(graph: &Graph<'_, Head>, contract: &str) -> (String, Option<String>, Vec<&'static str>) {
    let (given, frozen) = refrozen(graph, contract);
    let verdict = |text: &str| {
        let read = read_from_the_top(graph, text);
        read.into_iter().map(|(_, verdict)| verdict).collect()
    };
    let held = (!frozen.contracts.is_empty()).then(|| verdict(&frozen.text));
    let listed = listed(&frozen).into_iter().map(|(_, how)| how).collect();
    (verdict(&given), held, listed)
}

/// A contract on a package of the tree outside the root packages has, frozen back, the verdict that it had, and one that the file cannot say is left out, with why.
///
/// Scenario: `pkg.b` imports `tests`, a package with an `__init__.py`, a folder without one, and a module; a contract of each form keeps `pkg.a` from it, on the tree where `pkg.a` imports it too and on the one where it does not; and one forbids `httpx` and `tests` both. Each is migrated and frozen back.
///
/// Expected behavior:
/// - each contract is broken on the first tree and kept on the second;
/// - where `tests` is a folder, each has the same verdict frozen, and nothing is listed;
/// - where it is a module of one file, which is no root package, each rule is left out;
/// - so is the rule of `httpx` and `tests`, wherever `tests` stands.
#[test]
fn a_contract_on_a_package_of_the_tree_has_its_verdict_frozen_or_is_left_out() {
    let pkg = ["pkg", "pkg.a", "pkg.b", "pkg.c"];
    let paths = ["pkg/__init__.py", "pkg/a.py", "pkg/b.py", "pkg/c.py"];
    for (imported, more) in HELD {
        let files: Vec<(&str, &str)> = paths.into_iter().zip(pkg).chain(more.to_vec()).collect();
        let allowed = ("pkg/b.py", imported);
        for (imports, verdict) in [
            (vec![allowed, ("pkg/a.py", imported)], "broken"),
            (vec![allowed], "kept"),
        ] {
            let snapshot = tree(&files, &imports);
            let graph = Graph::<Head>::of(&snapshot);
            for contract in CONTRACTS {
                let (before, after, listed) = round(&graph, contract);

                assert_eq!(before, verdict, "{contract}");
                if imported == "tests.py" {
                    assert_eq!(after, None, "{contract}");
                    assert!(listed.iter().all(|how| *how == "left_out") && !listed.is_empty());
                } else {
                    assert_eq!(
                        (after.as_deref(), listed),
                        (Some(verdict), vec![]),
                        "{contract}"
                    );
                }
            }
            let (before, after, listed) = round(&graph, BESIDE);
            assert_eq!(
                (before.as_str(), after, listed),
                (verdict, None, vec!["left_out"])
            );
        }
    }
}

/// A contract on a folder of the tree that import-linter reads only in part, once the folder is a root package of the file, is listed narrowed, whatever its type: it reads nothing of a subfolder with no `__init__.py` in a package, whose files it finds imported where the package is an external one.
///
/// Scenario: `tests`, a package whose subfolder `unit` has no `__init__.py`; `pkg.a` and `pkg.b` import `tests/unit/helpers.py`; a contract of each form keeps `pkg.a` from `tests`, each migrated and frozen back.
///
/// Expected behavior:
/// - each contract is broken;
/// - its rules, frozen, are each listed narrowed and nothing else, with a why that names `tests/unit`;
/// - a rule from `pkg.a` to `tests` whose universe leaves `tests/unit` out is not listed.
#[test]
fn a_contract_on_a_folder_that_is_read_in_part_is_listed_narrowed() {
    let files = [
        ("pkg/__init__.py", "pkg"),
        ("pkg/a.py", "pkg.a"),
        ("pkg/b.py", "pkg.b"),
        ("pkg/c.py", "pkg.c"),
        ("tests/__init__.py", "tests"),
        ("tests/unit/helpers.py", "tests.unit.helpers"),
    ];
    let helpers = "tests/unit/helpers.py";
    let snapshot = tree(&files, &[("pkg/a.py", helpers), ("pkg/b.py", helpers)]);
    let graph = Graph::<Head>::of(&snapshot);
    for contract in CONTRACTS {
        let (given, frozen) = refrozen(&graph, contract);

        let verdicts = read_from_the_top(&graph, &given);
        assert!(
            verdicts.iter().all(|(_, verdict)| verdict == "broken"),
            "{contract}"
        );
        assert!(
            !frozen.contracts.is_empty() && !frozen.listed.is_empty(),
            "{contract}"
        );
        for one in &frozen.listed {
            assert_eq!(one.listing, Listing::Narrowed, "{contract}: {}", one.why);
            assert!(one.why.contains("`tests/unit`"), "{contract}: {}", one.why);
        }
    }
    let mut less = held();
    less.retain(|(key, _)| *key != "universe");
    less.push((
        "universe",
        text("//pkg union (//tests except //tests/unit)"),
    ));
    let less = forbid_of("it", 1, ("//pkg/a.py", "//tests"), &less);
    let less = frozen(&graph, &document(&[less], &[]));
    assert_eq!((less.contracts.len(), listed(&less)), (1, vec![]));
}

/// A rule that starts from a module of one file is left out, and costs the file no other rule: import-linter refuses the whole file for a root package that is no package.
///
/// Scenario: on `shop`, beside a module `run.py`, the forbid `back` from `run.py` to `shop/a.py`, which names no universe; and the forbid `within` from `shop/a.py` to `shop/b.py`.
///
/// Expected behavior:
/// - the file holds the contract `within` alone, its one root package `shop`;
/// - `back` is left out, for the root package `run`.
#[test]
fn a_rule_that_starts_from_a_module_of_one_file_costs_the_file_no_other() {
    let files = [
        ("shop/__init__.py", "shop"),
        ("shop/a.py", "shop.a"),
        ("shop/b.py", "shop.b"),
        ("run.py", "run"),
    ];
    let snapshot = tree(&files, &[]);
    let graph = Graph::<Head>::of(&snapshot);
    let ends = |id, from, to| [("id", text(id)), ("from", text(from)), ("to", text(to))];
    let mut within = held();
    within.extend(ends("within", "//shop/a.py", "//shop/b.py"));
    let mut back = held();
    back.retain(|(key, _)| *key != "universe");
    back.extend(ends("back", "//run.py", "//shop/a.py"));
    let forbids = [("forbid", table(1, &back)), ("forbid", table(9, &within))];

    let frozen = frozen(&graph, &document(&forbids, &[]));

    assert!(
        frozen.text.contains("root_packages =\n    shop\n\n"),
        "{}",
        frozen.text
    );
    let ids: Vec<&str> = frozen
        .contracts
        .iter()
        .map(|held| held.id.as_str())
        .collect();
    assert_eq!(ids, ["within"]);
    let out: Vec<_> = frozen
        .listed
        .iter()
        .filter(|listed| listed.id == "back")
        .collect();
    let [out] = out.as_slice() else {
        panic!("{:?}", frozen.listed);
    };
    assert_eq!(out.listing.word(), "left_out");
    assert!(out.why.contains("`run`"), "{}", out.why);
}

/// A contract whose rule judges the root package alone is listed widened where another's folder is a root package of the file, since import-linter follows a route through it.
///
/// Scenario: `pkg.a` imports `tests.helpers`, which imports `httpx`; one contract forbids `tests` to `pkg.b`, one `httpx` to `pkg`, and one the same with indirect imports allowed; the three migrated and frozen back.
///
/// Expected behavior:
/// - each is kept, since import-linter follows no route through an external package;
/// - frozen, the second is broken, and is listed widened, naming `tests`; the others are kept, and nothing else is listed.
#[test]
fn a_contract_that_reaches_through_another_s_folder_is_listed_widened() {
    let mut files = vec![
        ("pkg/__init__.py", "pkg"),
        ("pkg/a.py", "pkg.a"),
        ("pkg/b.py", "pkg.b"),
    ];
    files.extend(HELD[0].1);
    let imports = [
        ("pkg/a.py", "tests/helpers.py"),
        ("tests/helpers.py", "ext:httpx"),
    ];
    let snapshot = tree(&files, &imports);
    let graph = Graph::<Head>::of(&snapshot);
    let contract = |id: &str, from: &str, to: &str, more: &str| {
        format!(
            "\n[importlinter:contract:{id}]\nname = {id}\ntype = forbidden\nsource_modules = {from}\nforbidden_modules = {to}\n{more}"
        )
    };
    let given = [
        "[importlinter]\nroot_package = pkg\ninclude_external_packages = True\n".to_owned(),
        contract("folder", "pkg.b", "tests", ""),
        contract("beyond", "pkg", "httpx", ""),
        contract("direct", "pkg", "httpx", "allow_indirect_imports = True\n"),
    ]
    .concat();
    let migration = migrate(&graph, &[TOP.to_owned()], &Given::Ini(given.clone())).unwrap();

    let frozen = freeze(&graph, &super::declared(&migration));

    let each = |text: &str, id: &str| {
        let mut read = read_from_the_top(&graph, text).into_iter();
        read.find_map(|(held, verdict)| (held == id).then_some(verdict))
    };
    let ids = ["folder", "beyond", "direct"];
    let kept = Some("kept".to_owned());
    assert_eq!(
        ids.map(|id| each(&given, id)),
        [kept.clone(), kept.clone(), kept.clone()]
    );
    let broken = Some("broken".to_owned());
    assert_eq!(
        ids.map(|id| each(&frozen.text, id)),
        [kept.clone(), broken, kept]
    );
    assert_eq!(listed(&frozen), [("pkg/beyond".to_owned(), "widened")]);
    let why = frozen
        .listed
        .first()
        .map(|listed| listed.why.contains("`tests`"));
    assert_eq!(why, Some(true));
}
