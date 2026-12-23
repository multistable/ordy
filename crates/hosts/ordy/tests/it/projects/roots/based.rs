// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots that a check reads a base under: the head's roots that hold a file of it, and then its own, each folder once, so that a change which adds `roots` does not turn the base's breaches new, and a root folder that it renames keeps its debt owed; `why --at` the base reads it under its own roots alone (2.9 of `docs/spec/check.md`).

use std::path::Path;

use serde_json::Value;

use super::{changed, told};
use crate::checked::{fingerprints, recorded};
use crate::profile::ran;

/// What a check answers: its exit, and the fingerprints of its new findings and of its owed ones, or what it printed where it records nothing.
type Checked = (
    Option<i32>,
    Result<(Vec<Vec<String>>, Vec<Vec<String>>), String>,
);

/// Returns what the program answers to `check --base HEAD~1 --at HEAD` in `folder`, as the user whose home is `home`.
///
/// # Errors
///
/// Where the program cannot be started.
fn checked(folder: &Path, home: &Path) -> std::io::Result<Checked> {
    let words = ["check", "--base", "HEAD~1", "--at", "HEAD"];
    let printed = ran(
        env!("CARGO_BIN_EXE_ordy"),
        &words,
        folder,
        &[("HOME", home)],
    )?;
    let record = recorded(&printed).map(|record| fingerprints(&record));
    Ok((printed.status.code(), record))
}

/// Returns `files` as the fingerprint of one finding.
fn print(files: &[&str]) -> Vec<String> {
    files.iter().map(|file| (*file).to_owned()).collect()
}

/// A change that adds `roots` owes the breach that its base holds under them: the base is read under the head's roots first, though `why --at` the base, which reads it under its own roots alone, finds no chain.
///
/// Scenario: a repository's first revision holds `src/pkg/a.py`, which imports `t`, and `lib/t.py`, with no configuration, so that `t` names no file of it; its second adds an `ordy.toml` of `roots = ["src", "lib"]` and a forbid from `src/pkg/a.py` to `lib/t.py`. The program is asked `check --base HEAD~1 --at HEAD`, and `why src/pkg/a.py --to lib/t.py --at HEAD~1`.
///
/// Expected behavior:
/// - the repository is made, with its two revisions;
/// - the check exits `0`, with no new finding and the rule's breach owed, from `src/pkg/a.py` to `lib/t.py`;
/// - `why` answers and exits `0`, with no witness.
#[test]
fn a_change_that_adds_roots_owes_the_breach_its_base_holds_under_them() {
    let rule = "roots = [\"src\", \"lib\"]\n[[forbid]]\nid = \"a-loads-no-t\"\nfrom = \"src/pkg/a.py\"\nto = \"lib/t.py\"\n";
    let base = [("src/pkg/a.py", "import t\n"), ("lib/t.py", "T = 1\n")];
    let (folder, home, made) =
        changed("based-added", &base, (&[("ordy.toml", rule)], &[])).unwrap();

    let (exit, record) = checked(&folder, &home).unwrap();
    let words = ["why", "src/pkg/a.py", "--to", "lib/t.py", "--at", "HEAD~1"];
    let (why, why_exit) = told(&words, &folder, &home).unwrap();

    assert!(made);
    assert_eq!(
        (exit, record),
        (
            Some(0),
            Ok((Vec::new(), vec![print(&["src/pkg/a.py", "lib/t.py"])]))
        )
    );
    assert_eq!(why_exit, Some(0), "{why:?}");
    let answered = why.as_ref().ok().and_then(Value::as_object);
    assert!(
        answered.is_some_and(|result| result.contains_key("to")),
        "{why:?}"
    );
    assert!(
        answered.is_some_and(|result| !result.contains_key("witness")),
        "{why:?}"
    );
}

/// A change that adds `roots` and nothing else owes a forbid's breach whose straight import only those roots let the program see: the base, read under them first, holds the breach and its straight hop (7.17 of `docs/spec/rules.md`).
///
/// Scenario: a repository's first revision holds `src/pkg/a.py`, which imports `t`, `lib/t.py`, and an `ordy.toml` that forbids `src/pkg/a.py` to reach `lib/t.py`, so that `t` names no file of it under the roots that it infers; its second writes `roots = ["src", "lib"]` at the top of that `ordy.toml`, and nothing else. The program is asked `check --base HEAD~1 --at HEAD`.
///
/// Expected behavior:
/// - the repository is made, with its two revisions;
/// - the check exits `0`, with no new finding and the rule's breach owed, from `src/pkg/a.py` straight to `lib/t.py`.
#[test]
fn a_change_that_adds_roots_alone_owes_a_straight_breach_of_its_base() {
    let rule = "[[forbid]]\nid = \"a-loads-no-t\"\nfrom = \"src/pkg/a.py\"\nto = \"lib/t.py\"\n";
    let base = [
        ("ordy.toml", rule),
        ("src/pkg/a.py", "import t\n"),
        ("lib/t.py", "T = 1\n"),
    ];
    let rooted = format!("roots = [\"src\", \"lib\"]\n{rule}");
    let written = [("ordy.toml", rooted.as_str())];
    let (folder, home, made) = changed("based-straight", &base, (&written, &[])).unwrap();

    let checked = checked(&folder, &home).unwrap();

    assert!(made);
    assert_eq!(
        checked,
        (
            Some(0),
            Ok((Vec::new(), vec![print(&["src/pkg/a.py", "lib/t.py"])]))
        )
    );
}

/// A change that moves its one root's folder, and gives the key `roots` its new name, owes the cycle that the base holds under its own root.
///
/// Scenario: a repository's first revision holds an `ordy.toml` of `roots = ["src2"]`, `src2/pkg/__init__.py`, and `src2/pkg/a.py` and `src2/pkg/b.py`, which import each other from `pkg`; its second moves the three files to `src`, and its `ordy.toml` holds `roots = ["src"]`. The program is asked `check --base HEAD~1 --at HEAD`.
///
/// Expected behavior:
/// - the repository is made, with its two revisions;
/// - the check exits `0`, with no new finding and the cycle of `src/pkg/a.py` and `src/pkg/b.py` owed.
#[test]
fn a_change_that_moves_its_root_s_folder_owes_the_cycle_of_its_base() {
    let files = |root: &str| {
        [
            (
                format!("{root}/pkg/__init__.py"),
                "\"\"\"The package.\"\"\"\n",
            ),
            (format!("{root}/pkg/a.py"), "from pkg import b\n"),
            (format!("{root}/pkg/b.py"), "from pkg import a\n"),
        ]
    };
    let (old, new) = (files("src2"), files("src"));
    let mut base: Vec<(&str, &str)> = old
        .iter()
        .map(|(file, text)| (file.as_str(), *text))
        .collect();
    base.push(("ordy.toml", "roots = [\"src2\"]\n"));
    let mut written: Vec<(&str, &str)> = new
        .iter()
        .map(|(file, text)| (file.as_str(), *text))
        .collect();
    written.push(("ordy.toml", "roots = [\"src\"]\n"));
    let removed: Vec<&str> = old.iter().map(|(file, _)| file.as_str()).collect();
    let (folder, home, made) = changed("based-moved", &base, (&written, &removed)).unwrap();

    let checked = checked(&folder, &home).unwrap();

    assert!(made);
    assert_eq!(
        checked,
        (
            Some(0),
            Ok((Vec::new(), vec![print(&["src/pkg/a.py", "src/pkg/b.py"])]))
        )
    );
}

/// A change that renames one of its two roots' folders, and gives the key `roots` its new name, owes the cycle that the base holds under its own roots, though the head's roots that hold a file of the base give none.
///
/// Scenario: a repository's first revision holds an `ordy.toml` of `roots = ["src", "lib"]`, `src/app.py`, which imports `t`, and `lib/t.py`, which imports `app`; its second moves `lib/t.py` to `lib2/t.py`, and its `ordy.toml` holds `roots = ["src", "lib2"]`. The program is asked `check --base HEAD~1 --at HEAD`.
///
/// Expected behavior:
/// - the repository is made, with its two revisions;
/// - the check exits `0`, with no new finding and the cycle of `lib2/t.py` and `src/app.py` owed.
#[test]
fn a_change_that_renames_one_of_two_roots_owes_the_cycle_of_its_base() {
    let base = [
        ("ordy.toml", "roots = [\"src\", \"lib\"]\n"),
        ("src/app.py", "import t\n"),
        ("lib/t.py", "import app\n"),
    ];
    let written = [
        ("ordy.toml", "roots = [\"src\", \"lib2\"]\n"),
        ("lib2/t.py", "import app\n"),
    ];
    let (folder, home, made) = changed("based-renamed", &base, (&written, &["lib/t.py"])).unwrap();

    let checked = checked(&folder, &home).unwrap();

    assert!(made);
    assert_eq!(
        checked,
        (
            Some(0),
            Ok((Vec::new(), vec![print(&["lib2/t.py", "src/app.py"])]))
        )
    );
}
