// SPDX-License-Identifier: MIT OR Apache-2.0
//! A working tree listed on several threads, which read its folders ahead:
//! on repositories drawn by the test, every listing is the one that one
//! thread makes, with or without a memory, and so is a refusal; and what
//! it read ahead serves no later request.

use ordy_tree_git::Repositories;
use ports::{Entry, Stamp, Tree, TreeError, TreePath, WorkingTrees};
use ports_suite::tree::{Folder, Prepared};

use crate::git::{add, commit, git, repository};
use crate::room::{Locked, room};

/// When the run that keeps a memory began, and when the next began: far
/// past every time that a test's folders hold, so that each stamp kept is
/// settled.
const LATER: i128 = i128::MAX / 4;

/// The threads that each drawn repository is listed on, beside one.
const MANY: [usize; 3] = [2, 3, 8];

/// Returns the next number that `state` draws, by xorshift, and moves it on.
fn drawn(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

/// Returns one of `choices`, which `state` draws, and moves it on.
fn one_of<'choice>(state: &mut u64, choices: &[&'choice str]) -> &'choice str {
    let count = u64::try_from(choices.len()).unwrap_or(u64::MAX);
    let at = usize::try_from(drawn(state) % count.max(1)).unwrap_or_default();
    choices.get(at).copied().unwrap_or_default()
}

/// The reason that each function here gives for a panic.
const WHY: &str = "what prepares a test fails as an assertion does";

/// Returns a repository named `name`, drawn from `seed`: 60 files, `.py`,
/// `.log` or `.txt`, in folders up to three deep, two in three recorded
/// and the rest not; a `.gitignore` that ignores `*.log` and `build/`; a
/// link; a nested repository recorded and one not; and the folder `build/`,
/// which holds `kept.py`, recorded all the same, and `out.txt`, which is
/// not.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn drawn_repository(name: &str, seed: u64) -> Folder {
    let folder = Folder::fresh(room(), name);
    let (home, top) = (folder.home(), folder.path());
    repository(home, top);
    let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut recorded = Prepared::new()
        .file(".gitignore", "*.log\nbuild/\n")
        .file("pkg/__init__.py", "\n")
        .link("pkg/l", "__init__.py")
        .nested("pkg/inner");
    let mut later = Prepared::new().nested("c/apart");
    for at in 0..60 {
        let mut path = String::new();
        let depth = one_of(&mut state, &["", "/", "//", "///"]).len();
        for _ in 0..depth {
            path.push_str(one_of(&mut state, &["a", "b", "c", "pkg"]));
            path.push('/');
        }
        let name = format!("f{at}.{}", one_of(&mut state, &["py", "log", "txt"]));
        path.push_str(&name);
        if one_of(&mut state, &["later", "recorded", "recorded"]) == "later" {
            later = later.file(path, "later = 1\n");
        } else {
            recorded = recorded.file(path, "recorded = 1\n");
        }
    }
    add(home, &recorded, top);
    std::fs::create_dir_all(top.join("build")).expect(WHY);
    std::fs::write(top.join("build/kept.py"), "kept = 1\n").expect(WHY);
    std::fs::write(top.join("build/out.txt"), "out\n").expect(WHY);
    let _ = git(home, top, &["add", "--force", "build/kept.py"]);
    let _ = commit(home, top, "drawn");
    add(home, &later, top);
    folder
}

/// Holds what a working tree gave of one listing: its entries, or its
/// refusal; the stamp of each entry; the rules that it read; and the
/// memory that it keeps.
#[derive(Debug, PartialEq, Eq)]
struct Listing {
    /// Its entries, or its refusal.
    entries: Result<Vec<Entry>, TreeError>,
    /// The stamp of each entry, in their order.
    stamps: Vec<Option<Stamp>>,
    /// The rules that it read.
    rules: Vec<u8>,
    /// The memory that it keeps, by a run that began at [`LATER`].
    memory: Option<Vec<u8>>,
}

/// Returns what a working tree of `folder` that lists on `threads` threads
/// gives of a listing, given `memory` where one is given, at [`LATER`].
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn listed_on(folder: &Folder, threads: usize, memory: Option<&[u8]>) -> Listing {
    let tree = Repositories::on(threads)
        .working_tree(folder.path())
        .expect(WHY);
    if let Some(memory) = memory {
        tree.recall(memory, LATER);
    }
    let entries = tree.entries();
    let stamps = entries
        .iter()
        .flatten()
        .map(|entry| tree.stamp(&entry.path))
        .collect();
    Listing {
        entries,
        stamps,
        rules: tree.rules_read(),
        memory: tree.memory(LATER),
    }
}

/// Returns the paths of what `listing` lists: none where it was refused.
fn paths(listing: &Listing) -> Vec<String> {
    listing
        .entries
        .iter()
        .flatten()
        .map(|entry| entry.path.to_string())
        .collect()
}

/// A working tree listed on several threads lists what one thread lists, with the same stamps, rules and memory.
///
/// Scenario: two repositories, each drawn from a seed of its own as `drawn_repository` says, are each listed by a working tree on one thread, and by one on 2, 3 and 8 threads.
///
/// Expected behavior:
/// - each listing on one thread lists `build/kept.py`, the recorded file beneath the ignored folder, and not `build/out.txt`;
/// - each listing on several threads gives the same entries, stamps, rules read and memory as the one on one thread.
#[test]
fn a_working_tree_listed_on_several_threads_lists_what_one_thread_lists() {
    for seed in 0..2 {
        let folder = drawn_repository(&format!("ahead-drawn-{seed}"), seed);
        let one = listed_on(&folder, 1, None);
        let listed = paths(&one);
        assert!(listed.contains(&"build/kept.py".to_owned()), "seed {seed}");
        assert!(!listed.contains(&"build/out.txt".to_owned()), "seed {seed}");
        for many in MANY {
            assert_eq!(
                listed_on(&folder, many, None),
                one,
                "seed {seed}, {many} threads"
            );
        }
    }
}

/// A working tree given a memory and listed on several threads lists what one given it on one thread lists.
///
/// Scenario: a drawn repository is listed on one thread, which keeps a memory; then `a/fresh.py` and `pkg/deeper/fresh.py` are written, and `pkg/__init__.py` is removed; then a working tree on one thread, and one on 8, are each given that memory and listed.
///
/// Expected behavior:
/// - the listing on one thread lists `a/fresh.py` and `pkg/deeper/fresh.py`, and not `pkg/__init__.py`;
/// - the listing on 8 threads gives the same entries, stamps, rules read and memory.
#[test]
fn a_working_tree_given_a_memory_and_listed_on_several_threads_lists_what_one_thread_lists() {
    let folder = drawn_repository("ahead-recalled", 7);
    let kept = listed_on(&folder, 1, None).memory.unwrap();
    let top = folder.path();
    std::fs::create_dir_all(top.join("a")).unwrap();
    std::fs::write(top.join("a/fresh.py"), "fresh = 1\n").unwrap();
    std::fs::create_dir_all(top.join("pkg/deeper")).unwrap();
    std::fs::write(top.join("pkg/deeper/fresh.py"), "fresh = 1\n").unwrap();
    std::fs::remove_file(top.join("pkg/__init__.py")).unwrap();

    let one = listed_on(&folder, 1, Some(&kept));
    let listed = paths(&one);

    assert!(listed.contains(&"a/fresh.py".to_owned()));
    assert!(listed.contains(&"pkg/deeper/fresh.py".to_owned()));
    assert!(!listed.contains(&"pkg/__init__.py".to_owned()));
    assert_eq!(listed_on(&folder, 8, Some(&kept)), one);
}

/// A working tree listed on several threads is refused as one thread is, where a folder that holds recorded files cannot be read.
///
/// Scenario: a drawn repository's folder `pkg`, which holds recorded files, is set to the mode `000`, and the repository is listed on one thread and on 2, 3 and 8.
///
/// Expected behavior:
/// - the listing on one thread is refused as unreadable;
/// - each listing on several threads gives the same refusal, and the same rules read.
#[test]
fn a_working_tree_listed_on_several_threads_is_refused_as_one_thread_is() {
    let folder = drawn_repository("ahead-refused", 11);
    let pkg = folder.path().join("pkg");
    let _locked = Locked::at(&pkg, 0o000).unwrap();

    let one = listed_on(&folder, 1, None);

    assert!(
        matches!(one.entries, Err(TreeError::Unreadable { .. })),
        "{:?}",
        one.entries
    );
    for many in MANY {
        assert_eq!(listed_on(&folder, many, None), one, "{many} threads");
    }
}

/// A folder of the index beneath one that a rule ignores, made a link after a listing on several threads, is passed no longer by a later read, as after a listing on one thread.
///
/// Scenario: a drawn repository, whose ignored folder `build` holds the recorded `build/deep/more.py`, is listed by a working tree on one thread and by one on 8; then `build/deep` is moved to `away`, outside `build`, and a link `build/deep` to it is put in its place; each tree is asked for the bytes of `build/deep/more.py`.
///
/// Expected behavior:
/// - the tree on one thread refuses them as no such file;
/// - the tree on 8 threads refuses them alike, and never reads them through the link.
#[test]
fn a_folder_beneath_an_ignored_one_made_a_link_after_a_listing_on_several_threads_is_passed_no_longer()
 {
    let folder = drawn_repository("ahead-ignored-linked", 5);
    let (home, top) = (folder.home(), folder.path());
    std::fs::create_dir_all(top.join("build/deep")).unwrap();
    std::fs::write(top.join("build/deep/more.py"), "more = 1\n").unwrap();
    let _ = git(home, top, &["add", "--force", "build/deep/more.py"]);
    let _ = commit(home, top, "more beneath an ignored folder");
    let on = |threads: usize| Repositories::on(threads).working_tree(top).unwrap();
    let (one, many) = (on(1), on(8));
    let _ = one.entries().unwrap();
    let _ = many.entries().unwrap();
    std::fs::rename(top.join("build/deep"), top.join("away")).unwrap();
    std::os::unix::fs::symlink("../away", top.join("build/deep")).unwrap();
    let path = TreePath::new("build/deep/more.py").unwrap();

    let (by_one, by_many) = (one.bytes(&path), many.bytes(&path));

    assert!(
        matches!(by_one, Err(TreeError::NoSuchFile { .. })),
        "{by_one:?}"
    );
    assert_eq!(by_many, by_one);
}
