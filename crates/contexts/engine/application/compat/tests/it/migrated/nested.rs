// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a migration writes of a `forbidden` contract's pair of which one module holds the other, read as packages: the pair less the inner module, as import-linter 2.18 judges it, where the texts tell the inner module; and the contract left out, and said, where a pattern can name such pairs, one module of a package at a time.

use graph::Loads;
use ordy_compat::State;

use super::{File, judged, tree, written};

/// The shop: two packages, the first of a web module and a core, and a
/// database module.
const SHOP: [File; 7] = [
    ("shop/__init__.py", Some("shop")),
    ("shop/a/__init__.py", Some("shop.a")),
    ("shop/a/web.py", Some("shop.a.web")),
    ("shop/a/core.py", Some("shop.a.core")),
    ("shop/b/__init__.py", Some("shop.b")),
    ("shop/b/web.py", Some("shop.b.web")),
    ("shop/db.py", Some("shop.db")),
];

/// The words that open why a contract is left out where a pattern can name
/// a pair of which one module holds the other.
const INNER: &str = "No rule says it: import-linter 2.18 judges a pair of which one module stands inside the other less the inner one";

/// Returns a contract file of the forbidden contract `id` from `sources` to
/// `forbidden`, with `more` options, over the shop.
fn forbidden(id: &str, (sources, forbidden): (&str, &str), more: &str) -> String {
    format!(
        "[importlinter:contract:{id}]\nname = {id}\ntype = forbidden\nsource_modules =\n    {sources}\nforbidden_modules =\n    {forbidden}\n{more}\n"
    )
}

/// Returns the contract file of `contracts` over the shop.
fn file(contracts: &[String]) -> String {
    format!(
        "[importlinter]\nroot_packages =\n    shop\n\n{}",
        contracts.concat()
    )
}

/// Returns why each contract of `file` is not migrated on the shop, none
/// where it is.
fn left_out(file: &str) -> Vec<Option<String>> {
    let (_, _, migration) = judged(&tree(&SHOP, &[]), &["."], file);
    let state = |state: &State| match state {
        State::Migrated => None,
        State::NotMigrated(why) => Some(why.clone()),
    };
    migration
        .contracts
        .iter()
        .map(|it| state(&it.state))
        .collect()
}

/// A pair of which one module holds the other is written as the pair less the inner module, whichever side holds the other, so that an import within the outer module and out of the inner one breaks the rule as it breaks the contract.
///
/// Scenario: a contract that the package `a` never reaches its core, and one that its web module never reaches the package; first with no import, then with the web module importing the core.
///
/// Expected behavior:
/// - both contracts are kept with no import and broken with it, natively as in the compatible reading;
/// - each rule leaves the inner module out of the outer one.
#[test]
fn a_pair_of_which_one_module_holds_the_other_is_written_less_the_inner_one() {
    let file = file(&[
        forbidden("holds", ("shop.a", "shop.a.core"), ""),
        forbidden("within", ("shop.a.web", "shop.a"), ""),
    ]);
    let clean = tree(&SHOP, &[]);
    let crossed = tree(
        &SHOP,
        &[("shop/a/web.py", "shop/a/core.py", Loads::AtImport)],
    );

    let (compat, native, migration) = judged(&clean, &["."], &file);
    let (compat_crossed, native_crossed, _) = judged(&crossed, &["."], &file);

    assert_eq!((compat.clone(), native), (vec![Some(false); 2], compat));
    let both = vec![Some(true); 2];
    assert_eq!(
        (compat_crossed.clone(), native_crossed),
        (both, compat_crossed)
    );
    let local = written(&migration, "shop/a/ordy.toml");
    let from = r#"key: "from", line: 3, value: Text("\"//shop/a\" except \"//shop/a/core.py\"")"#;
    let to = r#"key: "to", line: 12, value: Text("\"//shop/a\" except \"//shop/a/web.py\"")"#;
    assert!(local.contains(from), "{local}");
    assert!(local.contains(to), "{local}");
}

/// A pattern that can name a module inside a package that the contract's other side names leaves the contract out, said, since each module that it names there is judged less itself and no one rule says that; read as modules, or beside a module of one file, it is migrated.
///
/// Scenario: a contract that the core modules of the shop's packages, `shop.*.core`, never reach the package `a`, which holds one; the same that the package `a` never reaches them; the first again as modules; and one that they never reach the database module.
///
/// Expected behavior:
/// - the first two are not migrated, each with why;
/// - the last two are migrated.
#[test]
fn a_pattern_that_can_name_a_module_inside_a_package_leaves_the_contract_out() {
    let file = file(&[
        forbidden("sources", ("shop.*.core", "shop.a"), ""),
        forbidden("targets", ("shop.a", "shop.*.core"), ""),
        forbidden(
            "modules",
            ("shop.*.core", "shop.a"),
            "as_packages = False\n",
        ),
        forbidden("module", ("shop.*.core", "shop.db"), ""),
    ]);

    let left = left_out(&file);

    let inner = |why: &Option<String>| why.as_ref().is_some_and(|why| why.starts_with(INNER));
    assert!(
        left.get(..2).is_some_and(|two| two.iter().all(inner)),
        "{left:?}"
    );
    assert_eq!(left.get(2..), Some(&[None, None][..]));
}

/// Two patterns whose modules on the tree hold a pair of which one holds the other leave the contract out, said, as no rule written module by module says each module less itself.
///
/// Scenario: a contract that the shop's children never reach any module of the shop, `shop.**`, which names the package `a` and its modules.
///
/// Expected behavior:
/// - the contract is not migrated, with why.
#[test]
fn two_patterns_whose_modules_nest_on_the_tree_leave_the_contract_out() {
    let file = file(&[forbidden("all", ("shop.*", "shop.**"), "")]);

    let left = left_out(&file);

    let inner = |why: &String| why.starts_with(INNER);
    assert!(
        matches!(left.as_slice(), [Some(why)] if inner(why)),
        "{left:?}"
    );
}
