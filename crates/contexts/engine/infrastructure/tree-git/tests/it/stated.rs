// SPDX-License-Identifier: MIT OR Apache-2.0
//! The exclude file that a repository's own configuration states: read
//! as git reads it where it is stated by a path from the working tree's
//! top that stays under the top, and before the repository's own
//! `info/exclude`; not read, and refusing nothing, where it is written
//! from the system's root, wherever that leads, where git reads it under
//! a home or under its own folder, and where its way leaves the top by a
//! `..` or by a link; so that no spelling of the repository's top changes
//! the answer; and nothing that the configuration includes is read.

use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};

use ports_suite::tree::{Folder, Prepared};

use crate::git::{add, checkout, git, listed_by_git, repository};
use crate::home::{at_home, listed, these};
use crate::room::{holding, room};

/// An exclude file that the repository's own configuration states inside the working tree is read as git reads it, however its path from the top is written, and before the repository's own `info/exclude`.
///
/// Scenario: a repository holds `scratch.tmp`, `kept.tmp` and `tools/ignore`, which names `*.tmp`, none recorded, and its own `info/exclude` names `!kept.tmp`. The members are two ways of writing that file's path from the top, each stated in turn as `core.excludesFile` by the repository's own configuration: `tools/ignore`; and `tools/../tools/./ignore`, which names it once its `.` and `..` are taken.
///
/// Expected behavior:
/// - under each, the tree's paths are `kept.tmp`, which the repository's own `info/exclude` takes back, and `tools/ignore`, with no `scratch.tmp`;
/// - under each, they are the ones that git itself lists as a user whose own files ignore nothing.
#[test]
fn a_stated_exclude_file_inside_the_working_tree_is_read_as_git_reads_it() {
    let files = Prepared::new()
        .file("scratch.tmp", "scratch\n")
        .file("kept.tmp", "kept\n")
        .file("tools/ignore", "*.tmp\n");
    let folder = holding("stated-inside", &files);
    let (home, top) = (folder.home(), folder.path());
    std::fs::write(top.join(".git/info/exclude"), "!kept.tmp\n").expect("the file is written");

    for stated in ["tools/ignore", "tools/../tools/./ignore"] {
        let _ = git(
            home,
            top,
            &["config", "--local", "core.excludesFile", stated],
        );

        let by_the_adapter = listed(top);

        assert_eq!(
            by_the_adapter,
            Ok(these(["kept.tmp", "tools/ignore"])),
            "{stated}"
        );
        assert_eq!(by_the_adapter, Ok(listed_by_git(home, top)), "{stated}");
    }
}

/// An exclude file that is stated by a path written from the system's root is not the repository's own, wherever the path leads: it is not read, and refuses nothing.
///
/// Scenario: the members are three repositories, each with `scratch.tmp` and `kept.py` in its working tree, unrecorded, and each of whose own configuration states, by its whole path, a file that names `*.tmp`: in the first, `tools/ignore` of its own working tree; in the second, whose own folder stands apart from its working tree, a file `rules` of that folder; in the third, a linked working tree, a file `rules` of the folder that it shares with its repository. The adapter and git itself, as a user whose own files ignore nothing, list each.
///
/// Expected behavior:
/// - git itself lists no `scratch.tmp` in any of the three: each stated file is one that git reads;
/// - the adapter lists `scratch.tmp` in each, with what else stands there, and refuses nothing.
#[test]
fn a_stated_exclude_file_written_from_the_root_is_not_read_wherever_it_leads() {
    let unrecorded = Prepared::new()
        .file("scratch.tmp", "scratch\n")
        .file("kept.py", "kept = True\n");
    let stating = |home: &Path, top: &Path, rules: &Path| {
        let words = ["config", "--local", "core.excludesFile"].map(OsStr::new);
        let _ = git(home, top, &[&words[..], &[rules.as_os_str()]].concat());
    };
    let within = holding(
        "stated-whole",
        &unrecorded.clone().file("tools/ignore", "*.tmp\n"),
    );
    stating(
        within.home(),
        within.path(),
        &within.path().join("tools/ignore"),
    );
    let apart = Folder::fresh(room(), "stated-whole-apart");
    let own = apart.home().join("own");
    let made = ["init", "--quiet", "--separate-git-dir"].map(OsStr::new);
    let _ = git(
        apart.home(),
        apart.path(),
        &[&made[..], &[own.as_os_str()]].concat(),
    );
    add(apart.home(), &unrecorded, apart.path());
    std::fs::write(own.join("rules"), "*.tmp\n").expect("the file is written");
    stating(apart.home(), apart.path(), &own.join("rules"));
    let shared = checkout(
        room(),
        "stated-whole-shared",
        &Prepared::new().file("a.py", "a = 1\n"),
    );
    let linked = Folder::fresh(room(), "stated-whole-linked");
    let adding = ["worktree", "add", "--quiet", "--detach"].map(OsStr::new);
    let words = [&adding[..], &[linked.path().as_os_str()]].concat();
    let _ = git(shared.home(), shared.path(), &words);
    let rules = shared.path().join(".git/rules");
    std::fs::write(&rules, "*.tmp\n").expect("the file is written");
    stating(shared.home(), shared.path(), &rules);
    add(shared.home(), &unrecorded, linked.path());

    let by_git = [
        listed_by_git(within.home(), within.path()),
        listed_by_git(apart.home(), apart.path()),
        listed_by_git(shared.home(), linked.path()),
    ];
    let by_the_adapter = [
        listed(within.path()),
        listed(apart.path()),
        listed(linked.path()),
    ];

    assert_eq!(
        by_git,
        [
            these(["kept.py", "tools/ignore"]),
            these(["kept.py"]),
            these(["a.py", "kept.py"])
        ]
    );
    assert_eq!(
        by_the_adapter,
        [
            Ok(these(["kept.py", "scratch.tmp", "tools/ignore"])),
            Ok(these(["kept.py", "scratch.tmp"])),
            Ok(these(["a.py", "kept.py", "scratch.tmp"])),
        ]
    );
}

/// One repository gives one listing however its top is spelled.
///
/// Scenario: a repository `real/r` holds `kept.py`, `scratch.tmp` and `tools/ignore`, which names `*.tmp`, none recorded, and its own configuration states `tools/ignore` as `core.excludesFile`; beside `real` stands a link `link` to it. The working tree is asked in five ways: by the top's own path; through the link; by a path that climbs from the folder in which the process stands and then names the top from the root; in another case of letters, where the disk gives the top under it; and as `.`, with the process standing in the top.
///
/// Expected behavior:
/// - asked each way, the tree's paths are `kept.py` and `tools/ignore`, with no `scratch.tmp`;
/// - they are the ones that git itself lists as a user whose own files ignore nothing.
#[test]
fn one_repository_gives_one_listing_however_its_top_is_spelled() {
    let folder = Folder::fresh(room(), "stated-spelled");
    let (home, real) = (folder.home(), folder.path().join("real"));
    let top = real.join("r");
    std::fs::create_dir_all(&top).expect("the folder is made");
    repository(home, &top);
    let files = Prepared::new()
        .file("kept.py", "kept = True\n")
        .file("scratch.tmp", "scratch\n")
        .file("tools/ignore", "*.tmp\n");
    add(home, &files, &top);
    let link = folder.path().join("link");
    std::os::unix::fs::symlink("real", &link).expect("the link is made");
    let stood = std::env::current_dir().expect("the process stands in a folder");
    let climbs = stood
        .components()
        .filter(|part| matches!(part, Component::Normal(_)))
        .map(|_| "..");
    let from_the_root = top.strip_prefix("/").expect("the room's path is absolute");
    let climbing = climbs.collect::<PathBuf>().join(from_the_root);
    let in_another_case = folder.path().join("REAL").join("R");
    let mut asked = vec![top.clone(), link.join("r"), climbing];
    if in_another_case.exists() {
        asked.push(in_another_case);
    }
    let held = these(["kept.py", "tools/ignore"]);

    let stating = ["config", "--local", "core.excludesFile", "tools/ignore"];
    let _ = git(home, &top, &stating);

    for asked in &asked {
        assert_eq!(listed(asked), Ok(held.clone()), "{}", asked.display());
    }
    std::env::set_current_dir(&top).expect("the process moves");
    let from_within = listed(Path::new("."));
    std::env::set_current_dir(&stood).expect("the process moves back");
    assert_eq!(from_within, Ok(held.clone()), ".");
    assert_eq!(listed_by_git(home, &top), held);
}

/// A linked working tree that is asked through a link reads the file that is stated by a path from its own top.
///
/// Scenario: a repository in which `a.py` and `tools/ignore`, which names `*.tmp`, are recorded has a linked working tree, and a link leads to that tree's top. The repository's own configuration, which the linked tree shares, states `tools/ignore` as `core.excludesFile`; `scratch.tmp` and `kept.py` are made in the linked tree, unrecorded, and its working tree is asked through the link.
///
/// Expected behavior:
/// - the tree's paths are `a.py`, `kept.py` and `tools/ignore`, with no `scratch.tmp`: the way starts at the linked tree's own top;
/// - they are the ones that git itself lists in the linked tree as a user whose own files ignore nothing.
#[test]
fn a_linked_working_tree_asked_through_a_link_reads_the_file_stated_from_its_own_top() {
    let recorded = Prepared::new()
        .file("a.py", "a = 1\n")
        .file("tools/ignore", "*.tmp\n");
    let folder = checkout(room(), "stated-linked", &recorded);
    let linked = Folder::fresh(room(), "stated-linked-tree");
    let home = folder.home();
    let adding = ["worktree", "add", "--quiet", "--detach"].map(OsStr::new);
    let words = [&adding[..], &[linked.path().as_os_str()]].concat();
    let _ = git(home, folder.path(), &words);
    let stating = ["config", "--local", "core.excludesFile", "tools/ignore"];
    let _ = git(home, folder.path(), &stating);
    let unrecorded = Prepared::new()
        .file("scratch.tmp", "scratch\n")
        .file("kept.py", "kept = True\n");
    add(home, &unrecorded, linked.path());
    let through = home.join("to-the-linked");
    std::os::unix::fs::symlink(linked.path(), &through).expect("the link is made");

    let by_the_adapter = listed(&through);

    assert_eq!(
        by_the_adapter,
        Ok(these(["a.py", "kept.py", "tools/ignore"]))
    );
    assert_eq!(by_the_adapter, Ok(listed_by_git(home, linked.path())));
}

/// An exclude file that the repository's own configuration states outside the repository is not read, however its path is written, and refuses nothing.
///
/// Scenario: a repository holds `kept.py` and `scratch.tmp`, none recorded, and three files that each name `*.tmp`, under folders of the working tree named `~`, `~root` and `%(prefix)`. Outside the repository, a file `ignore` of the home and a file `rules` beside it each name `*.tmp`. The members are five paths, each stated in turn as `core.excludesFile` by the repository's own configuration: `~/ignore`, which git reads under the home of whoever asks; the whole path of `rules`; a path from the top that leaves the repository by `..` and names `rules`; `~root/ignore`, under the home of a user by name; and `%(prefix)/ignore`, under the folder of a git program. Under the first three, git lists the working tree as the user of that home.
///
/// Expected behavior:
/// - under each, the repository is opened, and the tree's paths are all five files, `scratch.tmp` among them: no stated file is read, and no file of the working tree is taken for one;
/// - under each of the first three, git itself lists no `scratch.tmp`: the stated file is one that git reads.
#[test]
fn a_stated_exclude_file_outside_the_repository_is_not_read_and_refuses_nothing() {
    let files = ["kept.py", "scratch.tmp"]
        .iter()
        .fold(Prepared::new(), |files, path| files.file(path, "x = 1\n"));
    let files = ["~/ignore", "~root/ignore", "%(prefix)/ignore"]
        .iter()
        .fold(files, |files, path| files.file(path, "*.tmp\n"));
    let folder = holding("stated-outside", &files);
    let (home, top) = (folder.home(), folder.path());
    at_home(home, &[("ignore", "*.tmp\n"), ("beside/rules", "*.tmp\n")])
        .expect("the files are written");
    let whole = home.join("beside/rules");
    let whole = whole.to_str().expect("the room's path is text");
    let read_by_git = ["~/ignore", whole, "../stated-outside.home/beside/rules"];
    let all = [
        "%(prefix)/ignore",
        "kept.py",
        "scratch.tmp",
        "~/ignore",
        "~root/ignore",
    ];
    let without_the_scratch = ["%(prefix)/ignore", "kept.py", "~/ignore", "~root/ignore"];

    for stated in read_by_git
        .into_iter()
        .chain(["~root/ignore", "%(prefix)/ignore"])
    {
        let _ = git(
            home,
            top,
            &["config", "--local", "core.excludesFile", stated],
        );

        let by_the_adapter = listed(top);

        assert_eq!(by_the_adapter, Ok(these(all)), "{stated}");
        if read_by_git.contains(&stated) {
            assert_eq!(
                listed_by_git(home, top),
                these(without_the_scratch),
                "{stated}"
            );
        }
    }
}

/// Nothing that the repository's own configuration includes is read, a file outside the repository or one inside it.
///
/// Scenario: a repository holds `scratch.tmp` and `tools/ignore`, which names `*.tmp`, none recorded. Two files state `tools/ignore` as `core.excludesFile`: one outside the repository, and one in the repository's own folder. The members are those two files, each named in turn by its whole path as `include.path` of the repository's own configuration, which states no exclude file itself.
///
/// Expected behavior:
/// - under each, git itself lists `tools/ignore` alone: the include is one that git follows;
/// - under each, the tree's paths are `scratch.tmp` and `tools/ignore`, as if the include were not there.
#[test]
fn nothing_that_the_repository_s_own_configuration_includes_is_read() {
    let files = Prepared::new()
        .file("scratch.tmp", "scratch\n")
        .file("tools/ignore", "*.tmp\n");
    let folder = holding("stated-included", &files);
    let (home, top) = (folder.home(), folder.path());
    let stating = "[core]\n\texcludesFile = tools/ignore\n";
    at_home(home, &[("beside/more", stating)]).expect("the file is written");
    std::fs::write(top.join(".git/more"), stating).expect("the file is written");

    for included in [home.join("beside/more"), top.join(".git/more")] {
        let included = included.to_str().expect("the room's path is text");
        let _ = git(home, top, &["config", "--local", "include.path", included]);

        let by_the_adapter = listed(top);

        assert_eq!(
            listed_by_git(home, top),
            these(["tools/ignore"]),
            "{included}"
        );
        assert_eq!(
            by_the_adapter,
            Ok(these(["scratch.tmp", "tools/ignore"])),
            "{included}"
        );
    }
}

/// An exclude file that the repository's own configuration states as empty, or at a path where the system finds nothing, ignores nothing.
///
/// Scenario: a repository holds `scratch.tmp` and `tools/ignore`, which names `*.tmp`, none recorded. The members are five values, each stated in turn as `core.excludesFile` by the repository's own configuration: the empty one; `tools/not-there`, at which nothing stands; `nope/../tools/ignore`, which names `tools/ignore` in its text alone, no folder `nope` standing for the system to pass; `tools/` and a name of 300 letters, longer than any system names; and `tools/` and a name of 200 characters U+0085, 400 bytes, longer than a system names that counts a name's bytes, and at which nothing stands on one that counts its characters.
///
/// Expected behavior:
/// - under each, the repository is opened, and the tree's paths are `scratch.tmp` and `tools/ignore`;
/// - under each, they are the ones that git itself lists as a user whose own files ignore nothing.
#[test]
fn an_exclude_file_stated_as_empty_or_that_is_not_there_ignores_nothing() {
    let files = Prepared::new()
        .file("scratch.tmp", "scratch\n")
        .file("tools/ignore", "*.tmp\n");
    let folder = holding("stated-nothing", &files);
    let (home, top) = (folder.home(), folder.path());

    let letters = format!("tools/{}", "n".repeat(300));
    let bytes = format!("tools/{}", "\u{85}".repeat(200));
    for stated in [
        "",
        "tools/not-there",
        "nope/../tools/ignore",
        &letters,
        &bytes,
    ] {
        let _ = git(
            home,
            top,
            &["config", "--local", "core.excludesFile", stated],
        );

        let by_the_adapter = listed(top);

        assert_eq!(
            by_the_adapter,
            Ok(these(["scratch.tmp", "tools/ignore"])),
            "{stated}"
        );
        assert_eq!(by_the_adapter, Ok(listed_by_git(home, top)), "{stated}");
    }
}

/// A stated path under the mark of a file that need not be there is read as the path after the mark.
///
/// Scenario: a repository holds `scratch.tmp` and `tools/ignore`, which names `*.tmp`, none recorded, and its own configuration states `:(optional)tools/ignore` as `core.excludesFile`: the mark by which git, from the version that knows it, says that the file need not be there.
///
/// Expected behavior:
/// - the tree's one path is `tools/ignore`, with no `scratch.tmp`.
#[test]
fn a_stated_path_under_the_mark_of_an_optional_file_is_read_as_the_path_after_the_mark() {
    let files = Prepared::new()
        .file("scratch.tmp", "scratch\n")
        .file("tools/ignore", "*.tmp\n");
    let folder = holding("stated-optional", &files);
    let stated = [
        "config",
        "--local",
        "core.excludesFile",
        ":(optional)tools/ignore",
    ];
    let _ = git(folder.home(), folder.path(), &stated);

    let by_the_adapter = listed(folder.path());

    assert_eq!(by_the_adapter, Ok(these(["tools/ignore"])));
}

/// A stated path that a link leads out of the repository is outside, and is not read, where git reads through the link.
///
/// Scenario: a repository holds `scratch.tmp`, not recorded, and two links to a place outside the repository, where a file `rules` names `*.tmp`: `tools/out`, to the folder of that file, and `tools/rules`, to the file itself. The members are two paths, each stated in turn as `core.excludesFile` by the repository's own configuration: `tools/out/rules`, which passes the first link, and `tools/rules`, which is the second.
///
/// Expected behavior:
/// - under each, git itself lists the two links alone: the stated file is one that git reads;
/// - under each, the tree's paths are `scratch.tmp` and the two links: the file beyond the link is not read.
#[test]
fn a_stated_path_that_a_link_leads_out_of_the_repository_is_not_read() {
    let folder = Folder::fresh(room(), "stated-link");
    let (home, top) = (folder.home(), folder.path());
    at_home(home, &[("beside/rules", "*.tmp\n")]).expect("the file is written");
    let beside = home.join("beside");
    let (to_the_folder, to_the_file) = (beside.clone(), beside.join("rules"));
    let files = Prepared::new()
        .file("scratch.tmp", "scratch\n")
        .link(
            "tools/out",
            to_the_folder.to_str().expect("the room's path is text"),
        )
        .link(
            "tools/rules",
            to_the_file.to_str().expect("the room's path is text"),
        );
    repository(home, top);
    add(home, &files, top);

    for stated in ["tools/out/rules", "tools/rules"] {
        let _ = git(
            home,
            top,
            &["config", "--local", "core.excludesFile", stated],
        );

        let by_the_adapter = listed(top);

        assert_eq!(
            listed_by_git(home, top),
            these(["tools/out", "tools/rules"]),
            "{stated}"
        );
        assert_eq!(
            by_the_adapter,
            Ok(these(["scratch.tmp", "tools/out", "tools/rules"])),
            "{stated}"
        );
    }
}
