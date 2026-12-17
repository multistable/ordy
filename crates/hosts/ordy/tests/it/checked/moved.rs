// SPDX-License-Identifier: MIT OR Apache-2.0
//! The moved contract of the case `docs/spec/cases/u03-moved-contracts.md`: its second layer run by the program over the history that it states, the contract checked, migrated and then judged by the rule that the migration wrote; and the rule judged again where the tree names what the contract forbids.

use formats::{Outcome, Output};
use toml::de::DeTable;

use super::recorded;
use crate::profile::{fresh, placed, ran};
use crate::stated::{answered, at, block, made};

/// The case, as the tree holds it.
const CASE: &str = include_str!("../../../../../../docs/spec/cases/u03-moved-contracts.md");

/// The rule that the case's contract becomes, as a check names it.
const RULE: &str = "contexts/sdk";

/// Returns the verdict of [`RULE`] in the record that `printed` holds, with how many new breaches it has.
fn verdict(printed: &std::process::Output) -> Option<(formats::Verdict, u64)> {
    let record = recorded(printed).ok()?;
    let rule = record.rules.items().iter().find(|rule| rule.id == RULE)?;
    let new = rule.counts.as_ref()?.new;
    Some((rule.verdict, new.certain + new.possible))
}

/// Returns what the migration that `printed` answers wrote: each file, after how it was written; each rule of each contract; and how many things it left; or what it printed, where it is no result.
fn wrote(printed: &std::process::Output) -> Vec<String> {
    let line = String::from_utf8_lossy(&printed.stdout);
    let output = Output::read(&line);
    let Some(Outcome::Result { result, .. }) = output.as_ref().ok().map(Output::outcome) else {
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
/// - the migration made `ordy.toml` and `contexts/ordy.toml`, left nothing, and its contract became the rule `contexts/sdk`;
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
            "left 0"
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
