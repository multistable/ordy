// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a later change is told of a migrated contract on a folder of the tree, where its base owes an import of that folder already.

use std::path::Path;

use super::result;
use crate::lines::{committed, git};
use crate::profile::{fresh, placed, ran};

/// A contract of each type that follows a route and keeps `pkg.high` from `tests`.
const CONTRACTS: &str = "[importlinter]
root_package = pkg
include_external_packages = True

[importlinter:contract:alone]
name = Alone
type = forbidden
source_modules = pkg
forbidden_modules = tests

[importlinter:contract:beside]
name = Beside
type = forbidden
source_modules = pkg
forbidden_modules =
    tests
    httpx

[importlinter:contract:layers]
name = Layers
type = layers
layers =
    tests
    pkg.high

[importlinter:contract:peers]
name = Peers
type = independence
modules =
    pkg.high
    tests
";

/// Returns, of each rule of `pkg` that `program` checks at `folder` against the revision recorded there, its id with how many breaches are new and how many owed, by the rules' order, under the exit code; or what it printed, where it is no result.
///
/// # Errors
///
/// Where the program cannot be started.
fn told(program: &str, folder: &Path, home: &Path) -> std::io::Result<(Option<i32>, Vec<String>)> {
    let printed = ran(
        program,
        &["check", "--base", "HEAD"],
        folder,
        &[("HOME", home)],
    )?;
    let rules = match result(&printed) {
        Ok(checked) => checked.pointer("/rules/rules").cloned(),
        Err(line) => return Ok((printed.status.code(), vec![line])),
    };
    let rules = rules.iter().filter_map(serde_json::Value::as_array);
    let said = rules.flatten().filter_map(|rule| {
        let id = rule.get("id")?.as_str()?.strip_prefix("pkg/")?;
        let (new, owed) = (
            rule.pointer("/new/certain")?,
            rule.pointer("/owed/certain")?,
        );
        Some(format!("{id} new {new} owed {owed}"))
    });
    Ok((printed.status.code(), said.collect()))
}

/// An import added inside a folder of the tree that a contract forbids is no new breach of its rule, whose base owes an import of the folder already: import-linter follows no route through an external package, and the rule none through the folder.
///
/// Scenario: `pkg/high.py` imports `tests/helpers.py`, which four contracts forbid, two `forbidden`, a `layers` and an `independence`; the program migrates them, and the revision is recorded with what it wrote; then `tests/helpers.py` imports `tests/other.py`; and then `pkg/high.py` imports `tests/other.py` too.
///
/// Expected behavior:
/// - each rule owes the one import, and the check exits `0`;
/// - it says the same once the import inside the folder is added;
/// - the import from `pkg/high.py` is one new breach of each rule, and the check exits `4`.
#[test]
fn an_import_added_inside_a_forbidden_folder_is_no_new_breach() {
    let program = env!("CARGO_BIN_EXE_ordy");
    let (folder, home) = fresh("migrated-owed").unwrap();
    let files = [
        (".importlinter", CONTRACTS),
        ("pkg/__init__.py", ""),
        ("pkg/high.py", "import tests.helpers\n"),
        ("tests/__init__.py", ""),
        ("tests/helpers.py", ""),
        ("tests/other.py", ""),
    ];
    let made = committed(&folder, &home, &files).unwrap();
    let migrated = ran(program, &["rules", "migrate"], &folder, &[("HOME", &home)]).unwrap();
    let recorded = git(&folder, &home, &["add", "-A"]).unwrap()
        && git(&folder, &home, &["commit", "-q", "-m", "rules"]).unwrap();

    let at_first = told(program, &folder, &home).unwrap();
    placed(&folder, "tests/helpers.py", "import tests.other\n").unwrap();
    let inside = told(program, &folder, &home).unwrap();
    let both = "import tests.helpers\nimport tests.other\n";
    placed(&folder, "pkg/high.py", both).unwrap();
    let across = told(program, &folder, &home).unwrap();

    assert!(made && recorded && migrated.status.success());
    let each = |counts: &str| {
        let rules = ["alone", "beside", "layers-pkg-high", "peers-pkg-high"];
        rules.map(|rule| format!("{rule} {counts}")).to_vec()
    };
    let owed = (Some(0), each("new 0 owed 1"));
    assert_eq!((at_first, inside), (owed.clone(), owed));
    assert_eq!(across, (Some(4), each("new 1 owed 1")));
}

/// The contract that forbids `tests` to `pkg.high`, with its import ignored as a debt.
const DEBT: &str = "[importlinter]
root_package = pkg
include_external_packages = True

[importlinter:contract:owed]
name = Owed
type = forbidden
source_modules = pkg.high
forbidden_modules = tests
ignore_imports =
    # debt: an old helper
    pkg.high -> tests
";

/// An ignored import of a folder of the tree, labelled a debt, is an accept of the folder: what is owed stays owed wherever the file imported moves in it, and may only shrink, so that a second import into the folder is new.
///
/// Scenario: `pkg/high.py` imports `tests/helpers.py`, which a contract forbids and ignores as a debt, where `tests` has an `__init__.py` and where it has none; the program migrates it, and the revision is recorded with what it wrote; then the file becomes `tests/support.py`; or then `pkg/high.py` imports `tests/other.py` too.
///
/// Expected behavior:
/// - the rule owes the one import, and the check exits `0`, before the file moves and after it;
/// - the second import is one new breach, and the check exits `4`.
#[test]
fn a_debt_on_a_folder_of_the_tree_follows_a_file_that_moves_in_it_and_takes_no_second_import() {
    let program = env!("CARGO_BIN_EXE_ordy");
    let helper = "def helped():\n    return \"by the tests' own helper\"\n";
    for own in [Some(("tests/__init__.py", "")), None] {
        let (folder, home) = fresh("migrated-debt").unwrap();
        let mut files = vec![
            (".importlinter", DEBT),
            ("pkg/__init__.py", ""),
            ("pkg/high.py", "import tests.helpers\n"),
            ("tests/helpers.py", helper),
            ("tests/other.py", ""),
        ];
        files.extend(own);
        let made = committed(&folder, &home, &files).unwrap();
        let migrated = ran(program, &["rules", "migrate"], &folder, &[("HOME", &home)]).unwrap();
        let recorded = git(&folder, &home, &["add", "-A"]).unwrap()
            && git(&folder, &home, &["commit", "-q", "-m", "rules"]).unwrap();

        let at_first = told(program, &folder, &home).unwrap();
        let both = "import tests.helpers\nimport tests.other\n";
        placed(&folder, "pkg/high.py", both).unwrap();
        let second = told(program, &folder, &home).unwrap();
        placed(&folder, "pkg/high.py", "import tests.support\n").unwrap();
        let moved = git(
            &folder,
            &home,
            &["mv", "tests/helpers.py", "tests/support.py"],
        );
        let after = told(program, &folder, &home).unwrap();

        assert!(made && recorded && migrated.status.success() && moved.unwrap());
        let owed = (Some(0), vec!["owed new 0 owed 1".to_owned()]);
        assert_eq!((at_first, after), (owed.clone(), owed), "{own:?}");
        assert_eq!(
            second,
            (Some(4), vec!["owed new 1 owed 1".to_owned()]),
            "{own:?}"
        );
    }
}
