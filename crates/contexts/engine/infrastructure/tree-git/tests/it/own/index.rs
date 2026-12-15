// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a working tree's index stands, judged before the library opens
//! it, and what an index that is not there or cannot be read gives.

use std::os::unix::fs::symlink;

use ports_suite::tree::Folder;

use crate::git::{git, listed_by_git, states};
use crate::home::{listed, these};
use crate::own::made::{
    INDEX, LEAVES, NO_INDEX, UNREAD, led_out, linked, refusal_at, refused, tracking,
};
use crate::room::{FOLLOWED, Locked, past_the_limit, spelled, wide};

/// An index that is not there tracks nothing: every file of the working tree is then untracked, as for git.
///
/// Scenario: the members are two repositories, each with a rule that names `*.log`, a tracked `kept.log` that the rule names, and an untracked `new.py` and `noise.log`. The first's index is removed; the second's is replaced by a link that leads to no file. Each working tree is listed, and git itself lists the first, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - each lists `.gitignore`, `a.py` and `new.py`, and no `kept.log`, which only the index kept listed;
/// - git lists the first so too.
#[test]
fn an_index_that_is_not_there_tracks_nothing() {
    let removed = tracking("own-index-removed");
    let dangling = tracking("own-index-dangling");
    std::fs::remove_file(removed.path().join(".git/index")).expect("the index is removed");
    std::fs::remove_file(dangling.path().join(".git/index")).expect("the index is removed");
    symlink("no-such-file", dangling.path().join(".git/index")).expect("the link is made");

    let (of_the_first, of_the_second) = (listed(removed.path()), listed(dangling.path()));

    let untracked = these([".gitignore", "a.py", "new.py"]);
    assert_eq!(of_the_first, Ok(untracked.clone()));
    assert_eq!(of_the_second, Ok(untracked));
    assert_eq!(
        of_the_first,
        Ok(listed_by_git(removed.home(), removed.path()))
    );
}

/// An index whose way leaves the repository's own folder refuses the working tree by the file's name, wherever the way leads.
///
/// Scenario: the members are two repositories as above, each with its index moved and a link in its place. The first's index stands outside the repository, and the link is written by its whole path. The second's stands at the working tree's top, and the link climbs to it from the repository's own folder. Each working tree is asked for.
///
/// Expected behavior:
/// - each is refused as unreadable, by the repository's index, whose way leaves the repository's own folder.
#[test]
fn an_index_whose_way_leaves_the_repository_s_own_folder_refuses_the_working_tree() {
    let outside = tracking("own-index-outside");
    let climbing = tracking("own-index-climbing");
    led_out(outside.home(), &outside.path().join(".git/index"), "index")
        .expect("the index is moved and linked");
    let at_the_top = climbing.path().join("kept-index");
    std::fs::rename(climbing.path().join(".git/index"), at_the_top).expect("the index is moved");
    symlink("../kept-index", climbing.path().join(".git/index")).expect("the link is made");

    let refusals = [refusal_at(outside.path()), refusal_at(climbing.path())];

    assert_eq!(
        refusals,
        [Some(refused(INDEX, LEAVES)), Some(refused(INDEX, LEAVES))]
    );
}

/// An index that a link leads to under the repository's own folder is read.
///
/// Scenario: a repository as above has its index moved to the folder `kept` of its own folder, with a link in its place that is written from that folder. Its working tree is listed, and git itself lists it, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - the listing holds `kept.log`, which the index alone keeps listed, with `.gitignore`, `a.py` and `new.py`;
/// - git lists the same.
#[test]
fn an_index_that_a_link_leads_to_under_the_repository_s_own_folder_is_read() {
    let folder = tracking("own-index-inside");
    let own = folder.path().join(".git");
    std::fs::create_dir(own.join("kept")).expect("the folder is made");
    std::fs::rename(own.join("index"), own.join("kept/index")).expect("the index is moved");
    symlink("kept/index", own.join("index")).expect("the link is made");

    let by_the_adapter = listed(folder.path());

    assert_eq!(
        by_the_adapter,
        Ok(these([".gitignore", "a.py", "kept.log", "new.py"]))
    );
    assert_eq!(
        by_the_adapter,
        Ok(listed_by_git(folder.home(), folder.path()))
    );
}

/// The library's own key that names another index changes nothing: the index is read where git reads it, whatever the key states.
///
/// Scenario: a repository as above keeps, in the folder `kept` of its own folder, a copy of its index made before `kept.log` was tracked. Its configuration states the library's key for a working tree's index, which git does not have, in turn: with the copy, by a path from the repository's own folder; with nothing, an empty value; and with the name of a file that is not there. After each the working tree is listed, and git lists it, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - under each of the three the tree lists `.gitignore`, `a.py`, `kept.log` and `new.py`: what the file `index` of the repository's own folder tracks, and never what the copy does;
/// - git lists the same under each.
#[test]
fn the_library_s_key_for_another_index_changes_nothing() {
    let folder = tracking("own-index-stated");
    let (home, top) = (folder.home(), folder.path());
    let own = top.join(".git");
    let _ = git(home, top, &["rm", "--quiet", "--cached", "kept.log"]);
    std::fs::create_dir(own.join("kept")).expect("the folder is made");
    std::fs::copy(own.join("index"), own.join("kept/other")).expect("the index is copied");
    let _ = git(home, top, &["add", "--force", "kept.log"]);
    let under = |stated: &str| {
        let stating = ["config", "--local", "gitoxide.core.indexFile", stated];
        let _ = git(home, top, &stating);
        (listed(top), listed_by_git(home, top))
    };

    let answers = ["kept/other", "", "no-such-file"].map(under);

    let by_its_index = these([".gitignore", "a.py", "kept.log", "new.py"]);
    for (by_the_adapter, by_git) in answers {
        assert_eq!(by_the_adapter, Ok(by_its_index.clone()));
        assert_eq!(by_git, by_its_index);
    }
}

/// An index that cannot be read refuses the working tree in the system's words or in the adapter's, and never in words that hold a piece of it.
///
/// Scenario: the members are four repositories as above. The first's index is replaced by a letter, which is no index. The second's is replaced by a folder. The third's may be read by nobody while it is asked. The fourth's last byte, the end of the checksum that it states, is changed. Each working tree is asked for, and the system itself is asked for the bytes of the second's and of the third's.
///
/// Expected behavior:
/// - the first is refused as unreadable, by the repository's index, as holding no index in git's form, and nothing of the letter is said;
/// - the second and the third are refused so, each with the words in which the system refuses the test the bytes;
/// - the fourth is refused so, with no more than that the library does not read it.
#[test]
fn an_index_that_cannot_be_read_refuses_the_working_tree_in_words_that_hold_nothing_of_it() {
    let [letter, a_folder, closed, changed] = ["letter", "folder", "closed", "changed"]
        .map(|name| tracking(&format!("own-index-{name}")));
    let index = |of: &Folder| of.path().join(".git/index");
    std::fs::write(index(&letter), "Dear friend,\nthis is no index.\n").expect("it is written");
    std::fs::remove_file(index(&a_folder)).expect("the index is removed");
    std::fs::create_dir(index(&a_folder)).expect("the folder is made");
    let mut bytes = std::fs::read(index(&changed)).expect("the index is read");
    if let Some(last) = bytes.last_mut() {
        *last ^= 0x55;
    }
    std::fs::write(index(&changed), bytes).expect("the index is written");

    let its_index = index(&closed);
    let (not_read, without_reading) = {
        let _closed = Locked::at(&its_index, 0o000).expect("the file's mode is set");
        (
            std::fs::read(&its_index).map(|_| ()),
            refusal_at(closed.path()),
        )
    };
    let no_bytes_of_a_folder = std::fs::read(index(&a_folder)).map(|_| ());
    let refusals = [letter.path(), a_folder.path(), changed.path()].map(refusal_at);

    let no_permission = not_read.expect_err("the test's user cannot read the file");
    let of_a_folder = no_bytes_of_a_folder.expect_err("a folder has no bytes to give");
    assert_eq!(
        refusals,
        [
            Some(refused(INDEX, NO_INDEX)),
            Some(refused(INDEX, &of_a_folder.to_string())),
            Some(refused(INDEX, UNREAD)),
        ]
    );
    assert_eq!(
        without_reading,
        Some(refused(INDEX, &no_permission.to_string()))
    );
}

/// An index whose way the system will not place refuses the working tree by the file's name, in the words of whatever would not place it, and not as one whose way leaves.
///
/// Scenario: a repository as above has its index replaced by a link that names itself, so that the way to the index passes more links than the system follows on one path. Its working tree is asked for.
///
/// Expected behavior:
/// - the working tree is refused as unreadable, by the repository's index, as a way that passes more links than the system follows.
#[test]
fn an_index_whose_way_the_system_will_not_place_refuses_in_the_words_of_what_refused() {
    let folder = tracking("own-index-looped");
    let index = folder.path().join(".git/index");
    std::fs::remove_file(&index).expect("the index is removed");
    symlink("index", &index).expect("the link is made");

    let refusal = refusal_at(folder.path());

    let too_many = format!(
        "the way to it passes more than {FOLLOWED} links, and the system follows no more on one path"
    );
    assert_eq!(refusal, Some(refused(INDEX, &too_many)));
}

/// An index whose way passes the system's limit as a whole refuses the working tree in the system's words, and is never taken for an index that is not there.
///
/// Scenario: a repository as above has its index moved to the end of a chain of folders under a wide name, as many letters `é` as a name of the system holds, in the folder `far` of its own folder, each named with 250 letters, until the index's path through them passes what the system reads as one path; a link in its place leads to it through a short link in each folder of the chain. The system is asked what stands at the wide name and at the index by the way's whole path, and the working tree is asked for.
///
/// Expected behavior:
/// - the wide name stands, a folder, and the system says that the way's whole path is too long;
/// - the working tree is refused as unreadable, by the repository's index, in those words, and is not listed without `kept.log`, which the index alone keeps listed.
#[test]
fn an_index_whose_way_passes_the_system_s_limit_as_a_whole_refuses_the_working_tree() {
    let folder = tracking("own-index-past-the-limit");
    let own = folder.path().join(".git");
    let named = own.join("far").join(wide());
    std::fs::create_dir_all(&named).expect("the folders are made");
    let reached = past_the_limit(&named, &own.join("index")).expect("the index is moved");
    let way = reached
        .strip_prefix(&own)
        .expect("the index stands in its own folder");
    symlink(way, own.join("index")).expect("the link is made");
    let told = std::fs::metadata(own.join(spelled(way))).map(|_| ());

    let refusal = refusal_at(folder.path());

    assert!(named.is_dir(), "{}", named.display());
    let too_long = told.expect_err("the system reads no path that long");
    assert_eq!(too_long.kind(), std::io::ErrorKind::InvalidFilename);
    assert_eq!(refusal, Some(refused(INDEX, &too_long.to_string())));
}

/// A linked working tree is read by its own index, and not by that of the repository's main working tree.
///
/// Scenario: a repository as above, whose main working tree tracks `kept.log`, is given a linked working tree outside it, which checks out `.gitignore` and `a.py`. In the linked tree, `seen.log` is written and tracked, though the rule names it, and `new.py` and `noise.log` are written and left untracked. The linked working tree is listed, and git lists it, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - the linked tree lists `.gitignore`, `a.py`, `new.py` and `seen.log`, which its own index alone keeps listed;
/// - git lists the same.
#[test]
fn a_linked_working_tree_is_read_by_its_own_index() {
    let folder = tracking("own-index-linked");
    let (tree, _) = linked(&folder);
    for (file, text) in [
        ("seen.log", "seen\n"),
        ("new.py", "new = 1\n"),
        ("noise.log", "noise\n"),
    ] {
        std::fs::write(tree.join(file), text).expect("the file is written");
    }
    let _ = git(folder.home(), &tree, &["add", "--force", "seen.log"]);

    let by_the_adapter = listed(&tree);

    assert_eq!(
        by_the_adapter,
        Ok(these([".gitignore", "a.py", "new.py", "seen.log"]))
    );
    assert_eq!(by_the_adapter, Ok(listed_by_git(folder.home(), &tree)));
}

/// An index whose bytes are not those that its checksum was made of refuses the working tree, where git lists by it.
///
/// Scenario: the members are three repositories as above. The first's index is cut by its last byte. In the second's, one byte of the time that its first entry records is changed. The third's last byte, the end of the checksum that it states, is changed, and its own configuration switches the checksum of an index off. Git lists each, as a user whose own files ignore nothing, and each working tree is then asked for.
///
/// Expected behavior:
/// - git lists `.gitignore`, `a.py`, `kept.log` and `new.py` in each;
/// - each working tree is refused as unreadable, by the repository's index.
#[test]
fn an_index_whose_bytes_are_not_those_of_its_checksum_is_refused_where_git_lists_by_it() {
    let [cut, within, unchecked] =
        ["cut", "within", "unchecked"].map(|name| tracking(&format!("own-index-{name}")));
    let index = |of: &Folder| of.path().join(".git/index");
    let held = |of: &Folder| std::fs::read(index(of)).expect("the index is read");
    let mut shorter = held(&cut);
    let _ = shorter.pop();
    let mut of_another_time = held(&within);
    // The header holds twelve bytes, and an entry opens with its time.
    if let Some(of_a_time) = of_another_time.get_mut(12) {
        *of_a_time ^= 0x55;
    }
    let mut of_another_sum = held(&unchecked);
    if let Some(last) = of_another_sum.last_mut() {
        *last ^= 0x55;
    }
    let members = [&cut, &within, &unchecked];
    for (member, bytes) in members
        .into_iter()
        .zip([shorter, of_another_time, of_another_sum])
    {
        std::fs::write(index(member), bytes).expect("the index is written");
    }
    states(unchecked.path(), "[index]\n\tskipHash = true\n");

    let by_git = members.map(|member| listed_by_git(member.home(), member.path()));
    let refused_by = members.map(|member| refusal_at(member.path()).map(|(what, _)| what));

    let tracked = these([".gitignore", "a.py", "kept.log", "new.py"]);
    assert_eq!(by_git, [tracked.clone(), tracked.clone(), tracked]);
    assert_eq!(refused_by, [INDEX; 3].map(|what| Some(what.to_owned())));
}

/// Returns the bytes of an index that names the null id as its shared
/// index, made of `index`, the bytes of an index that names none: its
/// entries and extensions, then the extension `link` with twenty zeros,
/// then `sum`, the checksum that the index states of itself, or twenty
/// zeros where `sum` is none.
fn naming_no_shared_index(index: &[u8], sum: Option<&[u8]>) -> Vec<u8> {
    let sealed = index.len().saturating_sub(20);
    let mut bytes = index.get(..sealed).unwrap_or_default().to_vec();
    bytes.extend_from_slice(b"link");
    bytes.extend_from_slice(&20_u32.to_be_bytes());
    bytes.extend_from_slice(&[0; 20]);
    bytes.extend_from_slice(sum.unwrap_or(&[0; 20]));
    bytes
}

/// An index that names the null id as its shared index is read by the index alone, as git reads it, and is held to the checksum that it states.
///
/// Scenario: the members are three repositories as above, each of whose index is given the extension that names a shared index, with the null id. The first's states no checksum of itself. The second's states the checksum of its bytes, which the test makes. The third's keeps the checksum that it stated before the extension was added, which is no longer that of its bytes. Git lists each, as a user whose own files ignore nothing, and each working tree is then listed.
///
/// Expected behavior:
/// - git lists `.gitignore`, `a.py`, `kept.log` and `new.py` in each;
/// - the first and the second working tree list the same;
/// - the third is refused as unreadable, by the repository's index, which the library does not read.
#[test]
fn an_index_that_names_the_null_id_as_its_shared_index_is_read_by_the_index_alone() {
    let [unsealed, sealed, stale] =
        ["unsealed", "sealed", "stale"].map(|name| tracking(&format!("own-index-null-{name}")));
    let index = |of: &Folder| of.path().join(".git/index");
    let held = |of: &Folder| std::fs::read(index(of)).expect("the index is read");
    let with_no_sum = naming_no_shared_index(&held(&unsealed), None);
    let with_its_sum = {
        let named = naming_no_shared_index(&held(&sealed), None);
        let body = named.get(..named.len() - 20).unwrap_or_default();
        let mut hasher = gix::hash::hasher(gix::hash::Kind::Sha1);
        hasher.update(body);
        let sum = hasher.try_finalize().expect("the checksum is made");
        [body, sum.as_bytes()].concat()
    };
    let before = held(&stale);
    let with_a_stale_sum = naming_no_shared_index(&before, before.get(before.len() - 20..));
    let members = [&unsealed, &sealed, &stale];
    for (member, bytes) in members
        .into_iter()
        .zip([with_no_sum, with_its_sum, with_a_stale_sum])
    {
        std::fs::write(index(member), bytes).expect("the index is written");
    }

    let by_git = members.map(|member| listed_by_git(member.home(), member.path()));
    let by_the_adapter = [&unsealed, &sealed].map(|member| listed(member.path()));
    let refused_by = refusal_at(stale.path());

    let tracked = these([".gitignore", "a.py", "kept.log", "new.py"]);
    assert_eq!(by_git, [tracked.clone(), tracked.clone(), tracked.clone()]);
    assert_eq!(by_the_adapter, [Ok(tracked.clone()), Ok(tracked)]);
    assert_eq!(refused_by, Some(refused(INDEX, UNREAD)));
}
