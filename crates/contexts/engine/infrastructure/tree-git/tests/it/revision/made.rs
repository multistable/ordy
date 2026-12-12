// SPDX-License-Identifier: MIT OR Apache-2.0
//! When a commit was made, with `git` as the oracle: the committer's time that a commit records, whatever its zone.

use ordy_tree_git::Repository;
use ports::{Revisions, TreeError};
use ports_suite::tree::assert_dates;

use crate::git::{commit, git_fed};
use crate::room::of_one_file;

/// The adapter gives when each commit was made as git records its committer's time, and refuses a name that names none.
///
/// Scenario: on a repository of one commit, a second commit over the same tree is written whole by `git hash-object`, its committer's time `1700000000 +0500`; when it and `HEAD` were made is asked, and when `nope` was.
///
/// Expected behavior:
/// - each time is the one that `git show --format=%ct` gives, the written commit's `1700000000` whatever its zone;
/// - `nope` is refused as no revision;
/// - the adapter meets the suite's check of when a commit was made.
#[test]
fn the_adapter_gives_when_each_commit_was_made_as_git_records_it() {
    let folder = of_one_file("made");
    let (home, path) = (folder.home(), folder.path());
    let _ = commit(home, path, "first");
    let said = |words: &[&str], fed: &str| {
        String::from_utf8_lossy(&git_fed(home, path, words, fed))
            .trim()
            .to_owned()
    };
    let tree = said(&["rev-parse", "HEAD^{tree}"], "");
    let who = "A Test <test@example.invalid> 1700000000 +0500";
    let object = format!("tree {tree}\nauthor {who}\ncommitter {who}\n\ndated\n");
    let dated = said(&["hash-object", "-t", "commit", "-w", "--stdin"], &object);
    let names = [dated.as_str(), "HEAD"];

    let made = names.map(|name| Repository::open(path).map(|opened| opened.made(name)));

    let oracle = |name: &str| {
        said(&["show", "-s", "--format=%ct", name], "")
            .parse::<i64>()
            .ok()
    };
    assert_eq!(
        made.clone().map(|made| made.ok().and_then(Result::ok)),
        names.map(oracle)
    );
    assert_eq!(made[0], Ok(Ok(1_700_000_000)));
    let nope = Err(TreeError::NoSuchRevision {
        revision: "nope".to_owned(),
    });
    assert_eq!(
        Repository::open(path).map(|opened| opened.made("nope")),
        Ok(nope)
    );
    let opened = Repository::open(path).unwrap();
    assert_dates(&opened, &[(dated.as_str(), 1_700_000_000)], "nope");
}
