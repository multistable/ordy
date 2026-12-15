// SPDX-License-Identifier: MIT OR Apache-2.0
//! The way to a file of exclude rules, from a folder of the repository's:
//! it never leaves that folder, by a `..` or by a link, so that nothing
//! outside an untouched repository changes what it lists; its steps up
//! are counted against its steps down; a link's target is steps, and no
//! part of a path that the system is asked, so two links with long
//! targets, a deep path and a repository whose own path the system cannot
//! write out whole are each judged; a way that the system will not take
//! as a whole, through a wide name that stands, is refused; and the links
//! followed are as many as the system follows on one path, and one more
//! is the system not saying.

use std::os::unix::fs::symlink;
use std::path::Path;

use ports_suite::tree::Prepared;

use super::made::{KEPT, STATED, drafted, in_place_of_the_kept, refusal_at, state};
use crate::git::listed_by_git;
use crate::home::{at_home, listed, paths, these};
use crate::room::{FOLLOWED, LIMIT, holding, opened, past_the_limit, spelled, wide};

/// Puts at `link` a link to `target`, in place of whatever stands there.
fn leads(link: &Path, target: &Path) -> std::io::Result<()> {
    let _ = std::fs::remove_file(link);
    symlink(target, link)
}

/// A way that leaves the repository is outside, whatever it passes outside and wherever that leads back: swapping a link outside changes nothing that the repository lists.
///
/// Scenario: a repository holds `draft.bak`, `main.py` and `policy/hidden`, which names `*.bak`, none recorded. Outside it stands a link `back`, which leads to the repository's own top, or, once it is swapped, to another folder, whose `policy/hidden` names `main.py`. The members are four ways of naming a file of rules that pass that link: `core.excludesFile` stating, from the system's root, `policy/hidden` beneath `back`; `core.excludesFile` stating `policy/away/back/policy/hidden`, where `policy/away` is a link inside the repository whose target, written from the root, is the folder that holds `back`; the same through `policy/climb`, a link whose target climbs out of the repository by `..` to that folder; and, with nothing stated, the repository's own `info/exclude` as a link to `policy/hidden` beneath `back`. Under each, one opened repository gives its working tree before the swap and after it. Under the first member git itself lists the working tree before the swap.
///
/// Expected behavior:
/// - under the first member, before the swap, git itself lists no `draft.bak`: the way is one that git follows;
/// - under each member, both listings hold `draft.bak` and `main.py`, with `policy/hidden` and the two links of the repository: no file is read by a way that leaves, and the swap changes nothing.
#[test]
fn a_way_that_leaves_the_repository_is_outside_wherever_a_link_outside_leads_it_back() {
    let folder = drafted("way-leaves");
    let (home, top) = (folder.home(), folder.path());
    at_home(home, &[("apart/other/policy/hidden", "main.py\n")]).expect("the file is written");
    let apart = home.join("apart");
    let back = apart.join("back");
    let home_name = home.file_name().expect("the home has a name");
    symlink(&apart, top.join("policy/away")).expect("the link is made");
    let climbing = Path::new("../..").join(home_name).join("apart");
    symlink(climbing, top.join("policy/climb")).expect("the link is made");
    let whole = back.join("policy/hidden");
    let named: [(&str, Option<&str>); 4] = [
        ("from the root", whole.to_str()),
        (
            "by a link written from the root",
            Some("policy/away/back/policy/hidden"),
        ),
        (
            "by a link that climbs out",
            Some("policy/climb/back/policy/hidden"),
        ),
        ("info/exclude", None),
    ];
    let all = these([
        "draft.bak",
        "main.py",
        "policy/away",
        "policy/climb",
        "policy/hidden",
    ]);

    for (member, stated) in named {
        leads(&back, top).expect("the link is made");
        state(home, top, stated.unwrap_or_default());
        if stated.is_none() {
            let _ = in_place_of_the_kept(top, &|kept| {
                symlink(&whole, kept).expect("the link is made");
            });
        }
        let repository = opened(&folder).expect("the folder is a repository");
        let read = || repository.working_tree().and_then(|tree| paths(&tree));

        let by_git = listed_by_git(home, top);
        let before = read();
        leads(&back, &apart.join("other")).expect("the link is made");
        let after = read();

        if member == "from the root" {
            let without_the_draft = ["main.py", "policy/away", "policy/climb", "policy/hidden"];
            assert_eq!(by_git, these(without_the_draft));
        }
        assert_eq!(before, Ok(all.clone()), "{member}");
        assert_eq!(after, Ok(all.clone()), "{member}");
    }
}

/// A step up is counted against the steps down: one that lands on a folder under the top goes on, and one that would go above the top puts the way outside, though a file stands where it leads.
///
/// Scenario: a repository holds `draft.bak`, `main.py`, `policy/hidden`, which names `*.bak`, and `policy/deep/down/kept`, none recorded, with a link `policy/near` to `deep/down`; outside it, a file `apart/hidden` of its home names `*.bak` too. The members are five paths from the top, each stated in turn as `core.excludesFile`: `policy/deep/../hidden`, two steps down and one up; `policy/deep/down/../../hidden`, three down and two up; `policy/near/../../hidden`, which passes the link, three folders down, and then goes two up; `policy/deep/../../../` and then the home's name and `apart/hidden`, two down and three up; and `policy/../../` and then the same, one down and two up.
///
/// Expected behavior:
/// - under each of the first three, the tree's paths are `main.py`, `policy/deep/down/kept`, `policy/hidden` and the link, with no `draft.bak`: the way lands on `policy` and reads its file;
/// - under each of the last two, git itself lists no `draft.bak`, since a file stands where the path leads, and the tree's paths are all five, `draft.bak` among them: the way went above the top, and the file is not read.
#[test]
fn a_step_up_is_counted_against_the_steps_down_and_never_goes_above_the_top() {
    let files = Prepared::new()
        .file("draft.bak", "a draft\n")
        .file("main.py", "main = 1\n")
        .file("policy/hidden", "*.bak\n")
        .file("policy/deep/down/kept", "kept\n");
    let folder = holding("way-steps", &files);
    let (home, top) = (folder.home(), folder.path());
    at_home(home, &[("apart/hidden", "*.bak\n")]).expect("the file is written");
    let home_name = home.file_name().expect("the home has a name");
    let outside = format!("{}/apart/hidden", home_name.to_string_lossy());
    symlink("deep/down", top.join("policy/near")).expect("the link is made");
    let read = these([
        "main.py",
        "policy/deep/down/kept",
        "policy/hidden",
        "policy/near",
    ]);
    let all = these([
        "draft.bak",
        "main.py",
        "policy/deep/down/kept",
        "policy/hidden",
        "policy/near",
    ]);
    let landing = [
        "policy/deep/../hidden",
        "policy/deep/down/../../hidden",
        "policy/near/../../hidden",
    ];

    for stated in landing {
        state(home, top, stated);

        assert_eq!(listed(top), Ok(read.clone()), "{stated}");
    }
    for climbs in ["policy/deep/../../../", "policy/../../"] {
        let stated = format!("{climbs}{outside}");
        state(home, top, &stated);

        assert_eq!(listed_by_git(home, top), read, "{stated}");
        assert_eq!(listed(top), Ok(all.clone()), "{stated}");
    }
}

/// A file of rules reached through two links whose targets are long is read: a link's target is steps, and no part of a path that the system is asked.
///
/// Scenario: a repository holds `draft.bak`, `main.py` and `policy/goal/hidden`, which names `*.bak`, none recorded, with a folder in `policy` named with 100 letters. `policy/first` is a link whose target goes into that folder and back as many times as fill six tenths of what the system reads as one path, and then names `second/hidden`; `policy/second` is a link whose target does the same and then names `goal`. So each target alone is one that the system follows, and the two written one after the other pass its limit. The repository's own configuration states `policy/first` as `core.excludesFile`.
///
/// Expected behavior:
/// - the two targets together are longer than the system reads as one path;
/// - the tree's paths are `main.py`, the two links and `policy/goal/hidden`, with no `draft.bak`: the file is read, and nothing is refused;
/// - they are the ones that git itself lists as a user whose own files ignore nothing.
#[test]
fn a_file_of_rules_reached_through_two_links_with_long_targets_is_read() {
    let files = Prepared::new()
        .file("draft.bak", "a draft\n")
        .file("main.py", "main = 1\n")
        .file("policy/goal/hidden", "*.bak\n");
    let folder = holding("way-long-targets", &files);
    let (home, top) = (folder.home(), folder.path());
    let there_and_back = format!("{}/../", "w".repeat(100));
    std::fs::create_dir(top.join("policy").join("w".repeat(100))).expect("the folder is made");
    let turns = there_and_back.repeat(LIMIT * 6 / 10 / there_and_back.len());
    let (first, second) = (format!("{turns}second/hidden"), format!("{turns}goal"));
    symlink(&first, top.join("policy/first")).expect("the link is made");
    symlink(&second, top.join("policy/second")).expect("the link is made");
    state(home, top, "policy/first");

    let by_the_adapter = listed(top);

    assert!(first.len() + second.len() > LIMIT);
    assert_eq!(
        by_the_adapter,
        Ok(these([
            "main.py",
            "policy/first",
            "policy/goal/hidden",
            "policy/second"
        ]))
    );
    assert_eq!(by_the_adapter, Ok(listed_by_git(home, top)));
}

/// A file of rules at the end of as many links as the system follows on one path is read, and one link more is the system not saying.
///
/// Scenario: a repository holds `draft.bak`, `main.py` and `policy/hidden`, which names `*.bak`, none recorded. In its own folder stands a chain of links, `chain/l1` to `chain/l2` and so on, as many as the system follows on one path, the last of them to `policy/hidden`, written from its own folder. The working tree is asked by the path that the system resolves its top to, so that no link stands on the way to the top. The members are two paths, each stated in turn as `core.excludesFile`: `.git/chain/l1`, at the head of the chain; and `.git/chain/l0`, a link made before it, which leads to `l1`.
///
/// Expected behavior:
/// - from the head of the chain, the tree's paths are `main.py` and `policy/hidden`, with no `draft.bak`, and they are the ones that git itself lists;
/// - from one link before it, the working tree is refused as unreadable: the refusal opens with the stated exclude file, and says in the judgment's own words that the way passes more links than the system follows.
#[test]
fn a_file_of_rules_at_the_end_of_as_many_links_as_the_system_follows_is_read_and_one_more_refuses()
{
    let folder = drafted("way-links");
    let home = folder.home();
    let top = std::fs::canonicalize(folder.path()).expect("the top resolves");
    let chain = top.join(".git/chain");
    std::fs::create_dir(&chain).expect("the folder is made");
    for link in 1..FOLLOWED {
        let next = format!("l{}", link + 1);
        symlink(next, chain.join(format!("l{link}"))).expect("the link is made");
    }
    symlink("../../policy/hidden", chain.join(format!("l{FOLLOWED}"))).expect("the link is made");
    symlink("l1", chain.join("l0")).expect("the link is made");

    state(home, &top, ".git/chain/l1");
    let (at_the_bound, by_git) = (listed(&top), listed_by_git(home, &top));
    state(home, &top, ".git/chain/l0");
    let one_more = refusal_at(&top);

    assert_eq!(at_the_bound, Ok(these(["main.py", "policy/hidden"])));
    assert_eq!(at_the_bound, Ok(by_git));
    let why = format!(
        "the way to it passes more than {FOLLOWED} links, and the system follows no more on one path"
    );
    assert_eq!(one_more, Some((STATED.to_owned(), why)));
}

/// A stated file many folders deep, on a path that the system reads, is read: the judgment asks no path longer than the path of the place itself.
///
/// Scenario: a repository holds `draft.bak` and `main.py`, none recorded, and a file `hidden` that names `*.bak` at the end of a chain of folders, each named `d` and standing in the one before: as many as a fifth of what the system's limit of a path's length leaves after the top's own path, and sixteen more, so that the file's whole path stays under the limit, and would pass it with three bytes more for each folder. The repository's own configuration states that file as `core.excludesFile`, by its path from the top.
///
/// Expected behavior:
/// - the file's whole path is shorter than the system's limit, by 32 bytes or more;
/// - the tree's paths are that file and `main.py`, with no `draft.bak`: the file is read, and nothing is refused;
/// - they are the ones that git itself lists as a user whose own files ignore nothing.
#[test]
fn a_stated_file_many_folders_deep_on_a_path_that_the_system_reads_is_read() {
    let files = Prepared::new()
        .file("draft.bak", "a draft\n")
        .file("main.py", "main = 1\n");
    let folder = holding("way-deep", &files);
    let (home, top) = (folder.home(), folder.path());
    let deep = (LIMIT - top.as_os_str().len()) / 5 + 16;
    let stated = format!("{}hidden", "d/".repeat(deep));
    at_home(top, &[(stated.as_str(), "*.bak\n")]).expect("the file is written");
    state(home, top, &stated);
    let whole = top.join(&stated);

    let by_the_adapter = listed(top);

    assert!(whole.as_os_str().len() + 32 <= LIMIT, "{}", whole.display());
    assert_eq!(by_the_adapter, Ok(these([stated.as_str(), "main.py"])));
    assert_eq!(by_the_adapter, Ok(listed_by_git(home, top)));
}

/// A repository whose own path the system cannot write out whole is judged as any other: a way is asked from the top as it was given.
///
/// Scenario: a repository holds `draft.bak`, `main.py` and `policy/hidden`, which names `*.bak`, none recorded, and its own configuration states `policy/hidden` as `core.excludesFile`. It is moved to the end of a chain of folders, each named with 250 letters, so that its top's path as the system would resolve it passes the system's limit, and is reached by a short path through a link in each folder of the chain. Its working tree is listed by that short path.
///
/// Expected behavior:
/// - the system cannot resolve the top's path;
/// - the tree's paths are `main.py` and `policy/hidden`, with no `draft.bak`: the stated file is read, and nothing is refused.
#[test]
fn a_repository_whose_own_path_the_system_cannot_write_out_whole_is_judged_as_any_other() {
    let folder = drafted("way-past-the-limit");
    state(folder.home(), folder.path(), "policy/hidden");
    let chain = folder.home().join("chain");
    std::fs::create_dir(&chain).expect("the folder is made");
    let top = past_the_limit(&chain, folder.path()).expect("the repository is moved");

    let by_the_short_path = listed(&top);

    assert!(std::fs::canonicalize(&top).is_err());
    assert_eq!(by_the_short_path, Ok(these(["main.py", "policy/hidden"])));
}

/// A file of rules whose way, through a wide name that stands, passes the system's limit as a whole refuses the working tree in the system's words, and its rules are never taken for none.
///
/// Scenario: a repository holds `extra.py` and `main.py`, none recorded, and its own `info/exclude` names `extra.py`. That file is moved to the end of a chain of folders under a wide name, as many letters `é` as a name of the system holds, in the folder `far` of its own folder `info`, each named with 250 letters, until its path through them passes what the system reads as one path; a link in its place leads to it through a short link in each folder of the chain. The system is asked what stands at the wide name and at the file by the way's whole path, and the working tree is asked for.
///
/// Expected behavior:
/// - the wide name stands, a folder, and the system says that the way's whole path is too long;
/// - the working tree is refused as unreadable, by the repository's own `info/exclude`, in those words, and does not list `extra.py`.
#[test]
fn a_file_of_rules_whose_way_through_a_wide_name_passes_the_limit_refuses() {
    let files = Prepared::new()
        .file("extra.py", "extra = 1\n")
        .file("main.py", "main = 1\n");
    let folder = holding("way-wide-past-the-limit", &files);
    let info = folder.path().join(".git/info");
    std::fs::create_dir_all(&info).expect("the folder is made");
    std::fs::write(info.join("exclude"), "extra.py\n").expect("the rules are written");
    let named = info.join("far").join(wide());
    std::fs::create_dir_all(&named).expect("the folders are made");
    let reached = past_the_limit(&named, &info.join("exclude")).expect("the file is moved");
    let way = reached
        .strip_prefix(&info)
        .expect("the file stands in `info`");
    symlink(way, info.join("exclude")).expect("the link is made");
    let told = std::fs::metadata(info.join(spelled(way))).map(|_| ());

    let refusal = refusal_at(folder.path());

    assert!(named.is_dir(), "{}", named.display());
    let too_long = told.expect_err("the system reads no path that long");
    assert_eq!(too_long.kind(), std::io::ErrorKind::InvalidFilename);
    assert_eq!(refusal, Some((KEPT.to_owned(), too_long.to_string())));
}
