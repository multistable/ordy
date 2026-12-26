// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check of a change in its native reading, asked of clones that `git` made: a fresh clone, checked against its remote's default branch, uncommitted work that the check reads, work whose new cycle is possible alone, a file that the work moves, a clone whose remote records no default branch, and work that imports a module which its stub declares, and a slip beside it; in `called.rs`, a library that a call loads by its name; in `declared.rs`, the rules that a configuration declares; in `drafted.rs`, those that a draft writes; in `ends.rs`, clones whose files `git` writes with CRLF; in `first_hour.rs`, the first minute of a case, over the history that it states; in `followed.rs`, what stands at the top and a draft or a migration follows; in `moved.rs`, the case of a contract moved into a rule; in `pictured.rs`, the picture of the first page; in `renamed.rs`, a folder that `git mv` renames under a rule that follows it; and, in `written.rs`, each example of the page on writing rules.

use std::path::Path;
use std::process::Output;

use formats::{Outcome, Record};

use crate::lines::{committed, git};
use crate::profile::{fresh, placed, ran};

mod called;
mod declared;
mod drafted;
pub(crate) mod ends;
mod first_hour;
mod followed;
mod moved;
mod pictured;
mod renamed;
mod written;

/// The files of the repository that every clone below is made from: two modules that load each other at import, and two more, `c.py` importing `d.py`, which imports nothing.
const FILES: [(&str, &str); 4] = [
    ("a.py", "import b\n"),
    ("b.py", "import a\n"),
    ("c.py", "import d\n"),
    ("d.py", "x = 1\n"),
];

/// Makes, in a folder of its own named `name`, a repository of [`FILES`] on its branch `main` and a clone of it, `clone`, as the user whose home is `home`; returns the clone's folder and whether `git` made each.
///
/// # Errors
///
/// Where a folder or a file cannot be made, or `git` cannot be started.
fn cloned(name: &str) -> std::io::Result<(std::path::PathBuf, std::path::PathBuf, bool)> {
    let (room, home) = fresh(name)?;
    let made = git(
        &room,
        &home,
        &["init", "--quiet", "--initial-branch=main", "upstream"],
    )? && committed(&room.join("upstream"), &home, &FILES)?
        && git(&room, &home, &["clone", "--quiet", "upstream", "clone"])?;
    Ok((room.join("clone"), home, made))
}

/// Returns what the program printed when it was asked `words` in `folder`, as the user whose home is `home`.
///
/// # Errors
///
/// Where the program cannot be started.
fn asked(folder: &Path, home: &Path, words: &[&str]) -> std::io::Result<Output> {
    ran(env!("CARGO_BIN_EXE_ordy"), words, folder, &[("HOME", home)])
}

/// Returns the record that `printed` carries as its result, or what it printed where it carries none.
pub(crate) fn recorded(printed: &Output) -> Result<Record, String> {
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();
    let output = formats::Output::read(&line).map_err(|_| line.clone())?;
    match output.outcome() {
        Outcome::Result { result, .. } => {
            Record::read(&result.to_string()).map_err(|error| format!("{error:?}: {line}"))
        }
        Outcome::Refusal { .. } => Err(line),
    }
}

/// Returns the fingerprints of the new findings of `record`, in its `findings`, and of the owed ones that its `owed` names.
pub(crate) fn fingerprints(record: &Record) -> (Vec<Vec<String>>, Vec<Vec<String>>) {
    let owed = record.owed.as_ref().map_or(&[][..], |owed| owed.items());
    let of = |findings: &[formats::Finding]| {
        findings
            .iter()
            .map(|finding| finding.fingerprint.clone())
            .collect()
    };
    (of(record.findings.items()), of(owed))
}

/// A fresh clone is checked against its remote's default branch, whose merge base with `HEAD` is `HEAD` itself, so that nothing is new and the check exits `0`, however much the codebase owes.
///
/// Scenario: a repository holds `a.py` and `b.py`, which load each other at import, on its branch `main`; `git clone` makes a clone of it, which writes `refs/remotes/origin/HEAD`; the program is asked `check` in the clone, with no base named.
///
/// Expected behavior:
/// - the check exits `0`, with a result whose base is `origin/main`, from the remote's default branch, at the one commit that `HEAD` names, in a whole history;
/// - the files as they stand are read, and no configuration;
/// - the pair of `a.py` and `b.py` is owed, and nothing is new.
#[test]
fn a_fresh_clone_is_checked_against_its_remote_s_default_branch_and_exits_zero() {
    let (clone, home, made) = cloned("checked-fresh").unwrap();
    let head = ran("git", &["rev-parse", "HEAD"], &clone, &[("HOME", &home)]).unwrap();
    let head = String::from_utf8_lossy(&head.stdout).trim().to_owned();

    let printed = asked(&clone, &home, &["check"]).unwrap();
    let record = recorded(&printed).unwrap();

    assert!(made);
    assert_eq!(printed.status.code(), Some(0));
    let base = record.base.as_ref().unwrap();
    assert_eq!(
        (
            base.asked.as_str(),
            base.from,
            base.commits.as_slice(),
            base.shallow
        ),
        (
            "origin/main",
            formats::BaseFrom::Default,
            [head.clone()].as_slice(),
            false
        )
    );
    assert_eq!(
        (
            record.commit.as_str(),
            record.working,
            record.configuration.is_none()
        ),
        (head.as_str(), true, true)
    );
    assert_eq!(
        fingerprints(&record),
        (Vec::new(), vec![vec!["a.py".to_owned(), "b.py".to_owned()]])
    );
}

/// Work that no commit holds is the check's head: a change to a file of the working tree that closes a new cycle is a new breach, whose cause is the import that it adds, and the check exits `4`.
///
/// Scenario: in a fresh clone of the repository, `d.py`, which imports nothing in the one commit, is made to import `c.py`, which imports it, and is not recorded; the program is asked `check`, with no base named.
///
/// Expected behavior:
/// - the check exits `4`, with a result whose head is the working tree over the commit;
/// - the pair of `c.py` and `d.py` is new, its cause the one hop of its chain that `d.py`'s import gives, and the pair of `a.py` and `b.py` is owed.
#[test]
fn work_that_no_commit_holds_is_the_head_and_its_new_cycle_exits_four() {
    let (clone, home, made) = cloned("checked-work").unwrap();
    placed(&clone, "d.py", "import c\n").unwrap();

    let printed = asked(&clone, &home, &["check"]).unwrap();
    let record = recorded(&printed).unwrap();

    assert!(made);
    assert_eq!(printed.status.code(), Some(4));
    assert!(record.working);
    let pair = |first: &str, second: &str| vec![vec![first.to_owned(), second.to_owned()]];
    assert_eq!(
        fingerprints(&record),
        (pair("c.py", "d.py"), pair("a.py", "b.py"))
    );
    let new = &record.findings.items()[0];
    let caused: Vec<&str> = new
        .cause
        .as_deref()
        .unwrap_or_default()
        .iter()
        .filter_map(|place| new.chain.get(usize::try_from(*place).ok()?))
        .map(|hop| hop.file.as_str())
        .collect();
    assert_eq!(caused, ["d.py"]);
}

/// A new cycle that a possible edge closes is reported, and the check exits `0`: only a new certain breach, or a rule not judged, refuses the change (5.1 of `docs/spec/check.md`).
///
/// Scenario: in a fresh clone of the repository, work that no commit holds adds the package `shop`: its `__init__.py` binds the name `b`, `shop/a.py` writes `from shop import b`, which that name may answer without loading `shop/b.py`, and `shop/b.py` imports `shop.a`, so that their cycle is possible. The program is asked `check`, with no base named.
///
/// Expected behavior:
/// - the check exits `0`;
/// - the pair of `shop/a.py` and `shop/b.py` is new, its finding `possibly_broken` with its fix, and the pair of `a.py` and `b.py` is owed;
/// - the cycle rule counts one new possible breach and no new certain one.
#[test]
fn work_whose_new_cycle_a_possible_edge_closes_is_reported_and_exits_zero() {
    let (clone, home, made) = cloned("checked-possible").unwrap();
    for (path, text) in [
        ("shop/__init__.py", "b = 1\n"),
        ("shop/a.py", "from shop import b\n"),
        ("shop/b.py", "import shop.a\n"),
    ] {
        placed(&clone, path, text).unwrap();
    }

    let printed = asked(&clone, &home, &["check"]).unwrap();
    let record = recorded(&printed).unwrap();

    assert!(made);
    assert_eq!(printed.status.code(), Some(0));
    let pair = |first: &str, second: &str| vec![vec![first.to_owned(), second.to_owned()]];
    assert_eq!(
        fingerprints(&record),
        (pair("shop/a.py", "shop/b.py"), pair("a.py", "b.py"))
    );
    let new = &record.findings.items()[0];
    assert_eq!(
        (new.verdict, new.state, new.fix.is_some()),
        (formats::Verdict::PossiblyBroken, formats::State::New, true)
    );
    let cycle = record
        .rules
        .items()
        .iter()
        .find(|rule| rule.id == "ordy/no-cycle-at-import");
    let counts = cycle.and_then(|rule| rule.counts.as_ref()).unwrap();
    assert_eq!((counts.new.certain, counts.new.possible), (0, 1));
}

/// A file that the work moves keeps the breaches that it owed: the working tree's files are paired with the base's across the move that git finds, and the check exits `0`.
///
/// Scenario: in a fresh clone of the repository, `a.py` is moved to `e.py` with the same bytes, and `b.py` is made to import `e`; neither is recorded. The program is asked `check`, with no base named.
///
/// Expected behavior:
/// - the check exits `0`;
/// - the pair of `b.py` and `e.py` is owed, by the head's paths, and nothing is new or paid.
#[test]
fn a_file_that_the_work_moves_keeps_its_cycle_owed_and_exits_zero() {
    let (clone, home, made) = cloned("checked-moved").unwrap();
    std::fs::rename(clone.join("a.py"), clone.join("e.py")).unwrap();
    placed(&clone, "b.py", "import e\n").unwrap();

    let printed = asked(&clone, &home, &["check"]).unwrap();
    let record = recorded(&printed).unwrap();

    assert!(made);
    assert_eq!(printed.status.code(), Some(0));
    assert_eq!(
        fingerprints(&record),
        (Vec::new(), vec![vec!["b.py".to_owned(), "e.py".to_owned()]])
    );
    assert_eq!(record.paid.as_ref().map(formats::Shown::total), Some(0));
}

/// A clone whose remote records no default branch is refused `no_default_base`, and offered the check against the remote's `main`, which the history holds: no branch is guessed.
///
/// Scenario: in a fresh clone of the repository, `git remote set-head origin --delete` takes `refs/remotes/origin/HEAD` away, as a checkout in CI leaves none; the program is asked `check`, with no base named.
///
/// Expected behavior:
/// - the check exits `3`, refused `no_default_base`, its details naming the remote `origin`;
/// - its first next action is `ordy check --base origin/main`.
#[test]
fn a_clone_whose_remote_records_no_default_branch_is_refused_and_offered_its_main() {
    let (clone, home, made) = cloned("checked-headless").unwrap();
    let unset = git(&clone, &home, &["remote", "set-head", "origin", "--delete"]).unwrap();

    let printed = asked(&clone, &home, &["check"]).unwrap();
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();
    let output = formats::Output::read(&line).unwrap();

    assert!(made && unset);
    assert_eq!(printed.status.code(), Some(3));
    let Outcome::Refusal { refusal, .. } = output.outcome() else {
        panic!("a result where the refusal was expected: {line}");
    };
    assert_eq!(refusal.reason(), "no_default_base");
    assert_eq!(
        refusal
            .details()
            .get("remote")
            .and_then(|remote| remote.as_str()),
        Some("origin")
    );
    assert_eq!(
        output.next_actions()[0].command,
        "ordy check --base origin/main"
    );
}

/// An unread change of files at long paths names each, cut as far as the line's bound needs, as a text of the tree gives way (4.3 of `docs/spec/check.md`, 8.4 and 8.7 of `docs/spec/output.md`).
///
/// Scenario: a repository whose one revision holds `a.py`; its working tree adds ten files that are not UTF-8, each at a path of 247 characters and 727 bytes: a folder of `m`, a digit and 80 characters U+6F22, one of 80 U+5B57, then 80 U+8A9E and `.py`, each a name of Python's grammar of three bytes. Cut at 128 characters, each is 387 bytes, and ten of them pass the bound with the rest of the line; at 64, 195. The program is asked `check --base HEAD`.
///
/// Expected behavior:
/// - the check exits `6`, refused `unread_change`, its `count` `10`;
/// - `files` names the ten in the order of their paths, each its first 64 characters and `…`, joined by `, `, and `truncated` is `false`;
/// - the line that the program prints holds at most 4,096 bytes.
#[test]
fn an_unread_change_of_long_paths_names_each_cut_as_far_as_the_bound_needs() {
    let (folder, home) = fresh("checked-long-paths").unwrap();
    let made = committed(&folder, &home, &[("a.py", "")]).unwrap();
    let [first, second, third] =
        ['\u{6f22}', '\u{5b57}', '\u{8a9e}'].map(|letter| letter.to_string().repeat(80));
    let paths: Vec<String> = (0..10)
        .map(|digit| format!("m{digit}{first}/{second}/{third}.py"))
        .collect();
    for path in &paths {
        let file = placed(&folder, path, "").unwrap();
        std::fs::write(file, b"x = '\xff'\n").unwrap();
    }

    let printed = asked(&folder, &home, &["check", "--base", "HEAD"]).unwrap();
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();
    let output = formats::Output::read(&line).unwrap();

    assert!(made && paths.iter().all(|path| path.len() == 727));
    assert_eq!(printed.status.code(), Some(6));
    let Outcome::Refusal { refusal, .. } = output.outcome() else {
        panic!("a result where the refusal was expected: {line}");
    };
    assert_eq!(refusal.reason(), "unread_change");
    let detail = |key: &str| {
        refusal.details()[key]
            .as_str()
            .unwrap_or_default()
            .to_owned()
    };
    let named: Vec<String> = paths
        .iter()
        .map(|path| format!("{}…", path.chars().take(64).collect::<String>()))
        .collect();
    assert_eq!(detail("files"), named.join(", "));
    assert_eq!(refusal.details()["truncated"], false);
    assert_eq!(detail("count"), "10");
    assert!(printed.stdout.len() <= 4096, "{}", printed.stdout.len());
}

/// Work that imports a module which its stub declares, a module that a build compiles, is no missing import that the check refuses, and exits `0`; a slip beside the stub is refused, and exits `4` (2.90 of `docs/spec/graph.md`).
///
/// Scenario: in two fresh clones of the repository, work that no commit holds adds the package `fast`, its `__init__.py`, the stub `fast/_fast.pyi` of the module that a build makes, and `fast/other.py`, which writes `from fast._fast import go` in the first clone and `from fast._fastt import go` in the second. The program is asked `check` in each, with no base named.
///
/// Expected behavior:
/// - the first check exits `0`; the missing rule finds nothing new, and leaves one import undecided, into an extension module;
/// - the second exits `4`, its one new finding `fast/other.py`'s import of `fast._fastt.go`, and leaves nothing undecided.
#[test]
fn work_that_imports_a_module_which_its_stub_declares_exits_zero_and_a_slip_beside_it_four() {
    let checked = |name: &str, import: &str| {
        let (clone, home, made) = cloned(name).unwrap();
        for (path, text) in [
            ("fast/__init__.py", ""),
            ("fast/_fast.pyi", "def go() -> None: ...\n"),
            ("fast/other.py", import),
        ] {
            placed(&clone, path, text).unwrap();
        }
        let printed = asked(&clone, &home, &["check"]).unwrap();
        let record = recorded(&printed).unwrap();
        let missing = record
            .rules
            .items()
            .iter()
            .find(|rule| rule.id == "ordy/no-missing-import")
            .and_then(|rule| rule.undecided.as_ref())
            .map(|undecided| (undecided.total, undecided.extension_module));
        let new = fingerprints(&record).0;
        (made, printed.status.code(), new, missing)
    };

    let declared = checked("checked-declared", "from fast._fast import go\n");
    let slipped = checked("checked-slipped", "from fast._fastt import go\n");

    assert_eq!(
        declared,
        (true, Some(0), Vec::<Vec<String>>::new(), Some((1, 1)))
    );
    let slip = vec!["fast/other.py".to_owned(), "fast._fastt.go".to_owned()];
    assert_eq!(slipped, (true, Some(4), vec![slip], Some((0, 0))));
}
