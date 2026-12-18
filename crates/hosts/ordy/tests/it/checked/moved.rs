// SPDX-License-Identifier: MIT OR Apache-2.0
//! The moved contract of the case `docs/spec/cases/u03-moved-contracts.md`: its second layer run by the program over the history that it states, the contract checked, migrated and then judged by the rule that the migration wrote; the rule judged again where the tree names what the contract forbids; and the rules that a migration writes from patterns, judged by the program beside the contracts as the tree grows; and an exception and an accept that the migration writes, which a later change leaves with nothing to set aside.

use std::process::Output;

use formats::Outcome;
use toml::de::DeTable;

use super::{asked, recorded};
use crate::lines::committed;
use crate::profile::{fresh, placed, ran};
use crate::stated::{answered, at, block, made};

/// The case, as the tree holds it.
const CASE: &str = include_str!("../../../../../../docs/spec/cases/u03-moved-contracts.md");

/// The rule that the case's contract becomes, as a check names it.
const RULE: &str = "contexts/sdk";

/// Returns the verdict of [`RULE`] in the record that `printed` holds, with how many new breaches it has.
fn verdict(printed: &Output) -> Option<(formats::Verdict, u64)> {
    let record = recorded(printed).ok()?;
    let rule = record.rules.items().iter().find(|rule| rule.id == RULE)?;
    let new = rule.counts.as_ref()?.new;
    Some((rule.verdict, new.certain + new.possible))
}

/// Returns what the migration that `printed` answers wrote: each file, after how it was written; each rule of each contract; and how many things it left; or what it printed, where it is no result.
fn wrote(printed: &Output) -> Vec<String> {
    let line = String::from_utf8_lossy(&printed.stdout);
    let output = formats::Output::read(&line);
    let outcome = output.as_ref().ok().map(formats::Output::outcome);
    let Some(Outcome::Result { result, .. }) = outcome else {
        return vec![line.into_owned()];
    };
    let listed = |at: &str| result.pointer(at).and_then(|list| list.as_array());
    let files = listed("/written/files").into_iter().flatten();
    let contracts = listed("/contracts/contracts").into_iter().flatten();
    let rules = contracts.filter_map(|contract| contract.get("rules")?.as_array());
    let files = files.filter_map(|file| {
        let word = |key: &str| file.get(key)?.as_str();
        Some(format!("{} {}", word("how")?, word("file")?))
    });
    let rules = rules.flatten().filter_map(|rule| rule.as_str());
    let left = result
        .pointer("/left/total")
        .map(|left| format!("left {left}"));
    files
        .chain(rules.map(|rule| format!("rule {rule}")))
        .chain(left)
        .collect()
}

/// Each line of the case's second layer exits as the case states: the contract is kept where it stands, the migration writes it as one rule, and the rule is kept on the same tree; and, as the contract would, the rule is broken where a module that it judges names the library, and not by the script that the contract's graph does not hold.
///
/// Scenario: the case's second layer is read and made with `git`, and each of its command lines is run by the program, by the words that the case states; then `contexts/orders/application/checkout.py` names the library's client too, and the change is checked again in both readings.
///
/// Expected behavior:
/// - each line exits as the case states, `0`;
/// - the migration made `ordy.toml` and `contexts/ordy.toml`, its contract became the rule `contexts/sdk`, and it lists one thing, the script's folder, which the rule's universe leaves out;
/// - the check after it holds that rule, kept, with nothing new, though `contexts/orders/scripts/seed.py` names the library;
/// - once `checkout.py` names the library, the check exits `4`, the rule broken by one new breach, and the compatible reading exits `1`.
#[test]
fn the_moved_contract_is_kept_by_the_rule_that_the_migration_writes_and_broken_where_it_would_be() {
    let second = block(CASE, "toml layer-2");
    let second = DeTable::parse(&second).unwrap();
    let layer = second.get_ref();
    let history = at(layer, "history").unwrap().as_table().unwrap();
    let (folder, home) = fresh("moved-contracts").unwrap();
    let made = made((&folder, &home), history, at(layer, "tree").unwrap()).unwrap();

    let (wrong, answered) = answered((&folder, &home), layer).unwrap();
    let names = "from contexts.billing.infrastructure import gateway\nfrom sdk.pay import client\n";
    placed(&folder, "contexts/orders/application/checkout.py", names).unwrap();
    let again = |words: &[&str]| {
        let program = env!("CARGO_BIN_EXE_ordy");
        ran(program, words, &folder, &[("HOME", home.as_path())]).unwrap()
    };
    let (native, compatible) = (again(&["check"]), again(&["check", "--compat"]));

    assert!(made.iter().all(|made| *made), "{made:?}");
    assert_eq!(wrong, Vec::<String>::new());
    let printed = |asked: &[&str]| {
        let (_, printed) = answered.iter().find(|(words, _)| *words == asked).unwrap();
        printed
    };
    assert_eq!(
        wrote(printed(&["rules", "migrate"])),
        [
            "created ordy.toml",
            "created contexts/ordy.toml",
            "rule contexts/sdk",
            "left 1"
        ]
    );
    assert_eq!(
        verdict(printed(&["check"])),
        Some((formats::Verdict::Kept, 0))
    );
    assert_eq!(native.status.code(), Some(4));
    assert_eq!(verdict(&native), Some((formats::Verdict::Broken, 1)));
    assert_eq!(compatible.status.code(), Some(1));
}

/// The store whose contracts name its packages by patterns: two packages, each of a web module, a core and a database, one of which names the package `httpx`.
const STORE: [(&str, &str); 10] = [
    ("shop/__init__.py", ""),
    ("shop/billing/__init__.py", ""),
    ("shop/billing/web.py", "import shop.billing.core\n"),
    ("shop/billing/core.py", "import shop.billing.db\n"),
    ("shop/billing/db.py", "import httpx\n"),
    ("shop/orders/__init__.py", ""),
    ("shop/orders/web.py", "import shop.orders.core\n"),
    ("shop/orders/core.py", "import shop.orders.db\n"),
    ("shop/orders/db.py", ""),
    (".importlinter", CONTRACTS),
];

/// The store's contracts: the web names no database, each package is stacked, no package reaches another, and nothing reaches `httpx` but by an import that is ignored with no label.
const CONTRACTS: &str = "[importlinter]
root_package = shop
include_external_packages = True

[importlinter:contract:no-sql]
name = The web names no database
type = forbidden
source_modules =
    shop.*.web
forbidden_modules =
    shop.*.db
allow_indirect_imports = True

[importlinter:contract:stack]
name = Each package is stacked
type = layers
containers =
    shop.*
layers =
    web
    core
    db

[importlinter:contract:apart]
name = No package reaches another
type = independence
modules =
    shop.*

[importlinter:contract:offline]
name = Nothing reaches the network
type = forbidden
source_modules =
    shop
forbidden_modules =
    httpx
ignore_imports =
    shop.billing.db -> httpx
";

/// Returns the ids of what is broken in the list at `at` of the result that `printed` carries, less the rules that the program declares itself.
fn broken(printed: &Output, at: &str) -> Vec<String> {
    let line = String::from_utf8_lossy(&printed.stdout);
    let output = formats::Output::read(&line);
    let outcome = output.as_ref().ok().map(formats::Output::outcome);
    let Some(Outcome::Result { result, .. }) = outcome else {
        return vec![line.into_owned()];
    };
    let listed = result.pointer(at).and_then(|items| items.as_array());
    listed
        .into_iter()
        .flatten()
        .filter(|item| item.get("verdict").and_then(|word| word.as_str()) == Some("broken"))
        .filter_map(|item| item.get("id")?.as_str())
        .filter(|id| !id.starts_with("ordy/"))
        .map(str::to_owned)
        .collect()
}

/// The rules that the program writes from patterns judge a package that is added later as the contracts do, with no change to them.
///
/// Scenario: a store whose contracts name its packages by patterns, and ignore one import with no label, is migrated by the program, and what it wrote is recorded; then a package is added, clean; and then, one at a time, its web names its database, its database names its web, it names another package, and it names `httpx` itself.
///
/// Expected behavior:
/// - the migration lists two things, the patterns of the web and of the database, which name modules alone today, and declares the packages by one match and no path of theirs;
/// - the clean package breaks nothing in either reading;
/// - each import breaks one contract, and the rule that it became: the web's the first, the database's the stack, whose rule is the new package's own, the other package's the third, and the library's the last.
#[test]
fn the_rules_written_from_patterns_judge_a_package_added_later_as_the_contracts_do() {
    let (folder, home) = fresh("moved-patterns").unwrap();
    assert!(committed(&folder, &home, &STORE).unwrap());

    let migrated = asked(&folder, &home, &["rules", "migrate"]).unwrap();
    let written = std::fs::read_to_string(folder.join("ordy.toml")).unwrap();
    assert!(committed(&folder, &home, &[]).unwrap());
    let grown = |file: &str, text: &str| {
        let files = [
            ("shop/stock/__init__.py", ""),
            ("shop/stock/web.py", "import shop.stock.core\n"),
            ("shop/stock/core.py", "import shop.stock.db\n"),
            ("shop/stock/db.py", ""),
        ];
        for (path, held) in files {
            let text = if path == file { text } else { held };
            placed(&folder, path, text).unwrap();
        }
        let native = asked(&folder, &home, &["check", "--base", "HEAD"]).unwrap();
        let compatible = asked(&folder, &home, &["check", "--compat"]).unwrap();
        (
            broken(&native, "/rules/rules"),
            broken(&compatible, "/contracts"),
        )
    };

    assert_eq!(
        wrote(&migrated),
        [
            "created ordy.toml",
            "created shop/ordy.toml",
            "rule shop/no-sql",
            "rule shop/billing/layers/core",
            "rule shop/billing/layers/db",
            "rule shop/orders/layers/core",
            "rule shop/orders/layers/db",
            "rule apart",
            "rule shop/offline",
            "left 2"
        ]
    );
    assert!(
        written.contains("match = \"//shop/*\"") && !written.contains("//shop/orders"),
        "{written}"
    );
    let both = |rule: &str, contract: &str| (vec![rule.to_owned()], vec![contract.to_owned()]);
    assert_eq!(grown("", ""), (Vec::new(), Vec::new()));
    let web = "shop/stock/web.py";
    let db = "shop/stock/db.py";
    assert_eq!(
        grown(web, "import shop.stock.db\n"),
        both("shop/no-sql", "no-sql")
    );
    assert_eq!(
        grown(db, "import shop.stock.web\n"),
        both("shop/stock/layers/db", "stack")
    );
    assert_eq!(
        grown(web, "import shop.orders.core\n"),
        both("apart", "apart")
    );
    assert_eq!(grown(db, "import httpx\n"), both("shop/offline", "offline"));
}

/// A tree where `app.a` reaches `app.c` through `app.b`.
const ASIDE: [(&str, &str); 5] = [
    ("app/__init__.py", ""),
    ("app/a.py", "import app.b\n"),
    ("app/b.py", "import app.c\n"),
    ("app/c.py", ""),
    (".importlinter", ASIDES),
];

/// Two contracts that `app.a` never reaches `app.c`, each ignoring the import of `app.b` by `app.a`: with no label, and labelled `debt`.
const ASIDES: &str = "[importlinter]
root_package = app

[importlinter:contract:it]
name = A reaches no C
type = forbidden
source_modules =
    app.a
forbidden_modules =
    app.c
ignore_imports =
    app.a -> app.b

[importlinter:contract:owed]
name = A reaches no C, owed
type = forbidden
source_modules =
    app.a
forbidden_modules =
    app.c
ignore_imports =
    # debt: moves later
    app.a -> app.b
";

/// An exception or an accept that the migration writes sets aside the breaches of the tree as it stands, and once a change takes away the last of them, the check refuses it at its line and says to take it out, where import-linter keeps the contract.
///
/// Scenario: `app.a` reaches `app.c` through `app.b`, and two contracts forbid it, each ignoring the import of `app.b` by `app.a`, one with no label and one labelled `debt`; the tree is migrated, and what was written is recorded; then `app.b` stops importing `app.c`.
///
/// Expected behavior:
/// - the check after the migration exits `0`;
/// - after the change it exits `4`, refused by `exception_matches_nothing` of the rule `app/it` and `accept_matches_nothing` of `app/owed`, each at the line of its own table in `app/ordy.toml`, its `fix` saying to take it out;
/// - the compatible reading exits `0`, each contract kept.
#[test]
fn what_a_later_change_leaves_with_nothing_to_set_aside_refuses_the_check() {
    let (folder, home) = fresh("moved-asides").unwrap();
    assert!(committed(&folder, &home, &ASIDE).unwrap());
    let migrated = asked(&folder, &home, &["rules", "migrate"]).unwrap();
    assert!(committed(&folder, &home, &[]).unwrap());
    let before = asked(&folder, &home, &["check", "--base", "HEAD"]).unwrap();
    placed(&folder, "app/b.py", "").unwrap();

    let native = asked(&folder, &home, &["check", "--base", "HEAD"]).unwrap();
    let compatible = asked(&folder, &home, &["check", "--compat"]).unwrap();

    assert_eq!(migrated.status.code(), Some(0), "{migrated:?}");
    assert_eq!(before.status.code(), Some(0), "{before:?}");
    assert_eq!(native.status.code(), Some(4));
    let local = std::fs::read_to_string(folder.join("app/ordy.toml")).unwrap();
    let lines: Vec<&str> = local.lines().collect();
    let record = recorded(&native).unwrap();
    let told: Vec<(&str, &str, &str, bool)> = record
        .declarations
        .iter()
        .map(|found| {
            let line = usize::try_from(found.declared.line).unwrap();
            let table = lines.get(line - 1).copied().unwrap_or_default();
            (
                found.code.as_str(),
                found.says.as_str(),
                table,
                found.refuses,
            )
        })
        .collect();
    assert_eq!(
        told,
        [
            (
                "app/it",
                formats::EXCEPTION_MATCHES_NOTHING,
                "[[exceptions]]",
                true
            ),
            (
                "app/owed",
                formats::ACCEPT_MATCHES_NOTHING,
                "[[accept]]",
                true
            ),
        ],
        "{local}"
    );
    assert!(
        record
            .declarations
            .iter()
            .all(|found| found.fix.contains("out"))
    );
    assert_eq!(compatible.status.code(), Some(0));
    assert_eq!(broken(&compatible, "/contracts"), Vec::<String>::new());
}
