// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbidden module that import-linter does not see, once its contract is migrated: a check judges the rule that names it by its path, and finds no fault in what was written.

use super::{cases, migrated};

/// The rules that a migration writes of a contract on a module that import-linter does not see are rules that a check takes: one on what an import loads is broken by such an import, though the contract is kept, and nothing is written of what no import loads.
///
/// Scenario: each tree of `dead.cases`, a repository whose one revision holds its files, is migrated by the program, and what it wrote is judged by `ordy check`.
///
/// Expected behavior:
/// - on the first tree, whose folders with no `__init__.py` are imported, both contracts are migrated, and broken by their rules;
/// - on the third and the fourth, where a root package stands inside another, each is migrated too, and broken by its rule;
/// - on the second, none is migrated of those that forbid a file beside a module of its folder's name, a folder whose name is no identifier, a folder that is no package with `as_packages = False`, and a module that git ignores;
/// - the check finds no fault in what was written.
#[test]
fn a_rule_on_a_module_that_import_linter_does_not_see_is_one_that_a_check_takes() {
    let program = env!("CARGO_BIN_EXE_ordy");
    let recorded = cases(include_str!("../trees/dead.cases"));

    let found = recorded.iter().map(|case| migrated(case, program).unwrap());

    let nothing = ["beside", "dashed", "ignored", "own"].map(|id| format!("{id} not_migrated"));
    let wanted = [
        vec!["folder broken".to_owned(), "module broken".to_owned()],
        nothing.to_vec(),
        vec!["nested broken".to_owned()],
        vec!["barred broken".to_owned()],
    ];
    assert_eq!(found.collect::<Vec<_>>(), wanted);
}
