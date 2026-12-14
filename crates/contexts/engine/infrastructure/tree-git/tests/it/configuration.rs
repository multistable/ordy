// SPDX-License-Identifier: MIT OR Apache-2.0
//! The repository's own configuration, judged before the library opens
//! anything, by a way that starts at the folder that holds it: a
//! `config`, or a `config.worktree` that is read, refuses the repository
//! where its way leaves that folder, where the system will not place it,
//! where it cannot be read and where it holds no configuration, each by
//! the file's name and in words that hold nothing of the file; whatever
//! layout the repository has; one that a link leads to under that
//! folder is read as git reads it; and one that a link names past the
//! system's limit is as none.

use std::ffi::OsStr;
use std::os::unix::fs::symlink;
use std::path::Path;

use ports::TreeError;
use ports_suite::tree::{Folder, Prepared};

use crate::git::{commit, git, listed_by_git, states};
use crate::home::{at_home, listed, these};
use crate::room::{
    FOLLOWED, Locked, apart, asked, holding, of_one_file, past_the_limit, room, spelled,
};

/// Why a configuration whose way leaves the folder that holds it refuses.
const LEAVES: &str =
    "the way to it leaves the folder that holds it, and no file reached so is read";

/// Why a file that holds no configuration refuses.
const NONE: &str = "what it holds is no configuration in git's form";

/// What a configuration states that gives a working tree one of its own.
const OF_ITS_OWN: &str = "[extensions]\n\tworktreeConfig = true\n";

/// Returns the refusal of a repository whose file `name` is not its own
/// to read, for `why`.
fn refusal(name: &str, why: &str) -> Result<(), TreeError> {
    Err(TreeError::Unreadable {
        what: format!("The repository's own `{name}`"),
        why: why.to_owned(),
    })
}

/// Returns a linked working tree named `name` of the repository `of`, in
/// which what stands in it is recorded first, for the tree to check out.
fn linked(of: &Folder, name: &str) -> Folder {
    let tree = Folder::fresh(room(), name);
    let _ = commit(of.home(), of.path(), "what the linked tree checks out");
    let adding = ["worktree", "add", "--quiet", "--detach"].map(OsStr::new);
    let words = [&adding[..], &[tree.path().as_os_str()]].concat();
    let _ = git(of.home(), of.path(), &words);
    tree
}

/// Puts, in place of the file `file` of the folder `own`, a link to a
/// file of that name in the folder `apart` of `home`, outside the
/// repository: a file that holds `text`, or, where none is given, the
/// file itself, moved there.
fn leads_out(own: &Path, home: &Path, file: &str, text: Option<&str>) -> std::io::Result<()> {
    let apart = home.join("apart");
    std::fs::create_dir_all(&apart)?;
    match text {
        Some(text) => {
            let _ = std::fs::remove_file(own.join(file));
            std::fs::write(apart.join(file), text)?;
        }
        None => std::fs::rename(own.join(file), apart.join(file))?,
    }
    symlink(apart.join(file), own.join(file))
}

/// A repository whose own configuration a link leads out of it is refused by the file's name, and nothing of the file is told; a `config.worktree` that nobody reads refuses nothing.
///
/// Scenario: the members are four repositories, each of which holds `main.py`, with one file of its own folder replaced by a link to a file outside the repository. The first's `config` leads to its own former configuration, moved outside. The second's `config` leads to a letter, which is no configuration. The third's `config` states that a working tree has a configuration of its own, and its `config.worktree` leads to a file outside that states an exclude file. The fourth's `config.worktree` leads to the same, and its `config` states no such thing, so that nobody reads the file. Each is opened; git itself, as a user whose own files ignore nothing, lists the first; and the fourth's working tree is listed.
///
/// Expected behavior:
/// - each of the four links is made;
/// - git itself lists the first's `main.py`: the link is one that git reads through;
/// - the first and the second are each refused as unreadable: the refusal opens with the repository's own `config` and says that the way to it leaves the folder that holds it, in exactly those words;
/// - the third is refused so, by its own `config.worktree`;
/// - the fourth is opened, and its one path is `main.py`.
#[test]
fn a_repository_whose_own_configuration_a_link_leads_out_of_it_is_refused_by_the_file_s_name() {
    let moved = of_one_file("configuration-moved");
    let letter = of_one_file("configuration-letter");
    let second = of_one_file("configuration-second");
    let unread = of_one_file("configuration-unread");
    states(second.path(), OF_ITS_OWN);
    let stating = Some("[core]\n\texcludesFile = main.py\n");
    let no_configuration = Some("Dear friend,\nthis is no configuration.\n");
    let own = |folder: &Folder| folder.path().join(".git");
    let led_out = [
        leads_out(&own(&moved), moved.home(), "config", None),
        leads_out(&own(&letter), letter.home(), "config", no_configuration),
        leads_out(&own(&second), second.home(), "config.worktree", stating),
        leads_out(&own(&unread), unread.home(), "config.worktree", stating),
    ];

    let by_git = listed_by_git(moved.home(), moved.path());
    let refused = [&moved, &letter, &second].map(|folder| asked(folder.path()));
    let unread = listed(unread.path());

    assert!(led_out.iter().all(Result::is_ok), "{led_out:?}");
    assert_eq!(by_git, these(["main.py"]));
    assert_eq!(
        refused,
        [
            refusal("config", LEAVES),
            refusal("config", LEAVES),
            refusal("config.worktree", LEAVES),
        ]
    );
    assert_eq!(unread, Ok(these(["main.py"])));
}

/// The configuration that is judged is the one that the library will open, whatever layout the repository has.
///
/// Scenario: the members are four folders, each asked as a repository, and in each the configuration that the library reads for it leads, by a link, to a file outside the repository. The first is the working tree of a repository whose own folder stands apart from it, named by a `.git` file: the `config` of that folder leads out. The second is that kind of folder itself, asked by its own path, which holds no `.git` and is a repository's own: its `config` leads out. The third is a linked working tree, made before the `config` that it shares with its repository was moved outside. The fourth is a linked working tree of a repository that states that a working tree has a configuration of its own: the `config.worktree` of the linked tree's own folder leads out.
///
/// Expected behavior:
/// - each of the four links is made;
/// - the first three are each refused as unreadable, by the repository's own `config`, whose way leaves the folder that holds it;
/// - the fourth is refused so, by its own `config.worktree`.
#[test]
fn the_configuration_that_is_judged_is_the_one_that_the_library_opens_in_each_layout() {
    let one_file = Prepared::new().file("main.py", "main = 1\n");
    let named = apart("configuration-named", &one_file);
    let itself = apart("configuration-itself", &one_file);
    let shared = of_one_file("configuration-shared");
    let sharing = linked(&shared, "configuration-shared-linked");
    let fourth = of_one_file("configuration-fourth");
    states(fourth.path(), OF_ITS_OWN);
    let owning = linked(&fourth, "configuration-fourth-linked");
    let own_of = |folder: &Folder| folder.home().join("own");
    let of_the_linked = fourth
        .path()
        .join(".git/worktrees/configuration-fourth-linked");
    let stating = Some("[core]\n\texcludesFile = main.py\n");
    let led_out = [
        leads_out(&own_of(&named), named.home(), "config", None),
        leads_out(&own_of(&itself), itself.home(), "config", None),
        leads_out(&shared.path().join(".git"), shared.home(), "config", None),
        leads_out(&of_the_linked, fourth.home(), "config.worktree", stating),
    ];

    let refused = [
        asked(named.path()),
        asked(&own_of(&itself)),
        asked(sharing.path()),
        asked(owning.path()),
    ];

    assert!(led_out.iter().all(Result::is_ok), "{led_out:?}");
    assert_eq!(
        refused,
        [
            refusal("config", LEAVES),
            refusal("config", LEAVES),
            refusal("config", LEAVES),
            refusal("config.worktree", LEAVES),
        ]
    );
}

/// A configuration whose way leaves the folder that holds it is refused, wherever the way leads back, and whatever a link outside leads to.
///
/// Scenario: the members are three repositories, each of which holds `main.py`, and each of whose `config` is moved and replaced by a link. The first's goes to `settings` of its own folder, with a copy of it in a folder beside the repository's home; outside the repository stands a link `back`, to the repository's own folder; and its `config` is a link, written from the system's root, to `settings` beneath `back`. It is opened, then `back` is made to lead to the folder of the copy, and it is opened once more. The second's goes to `settings` of its own folder too, and its `config` is a link written `../.git/settings`, which climbs to the working tree's top and comes back by name. The third's goes to `policy/settings` of its working tree, and its `config` is a link written `../policy/settings`. Git itself, as a user whose own files ignore nothing, lists the second and the third.
///
/// Expected behavior:
/// - git itself lists the second's `main.py`, and the third's `main.py` and `policy/settings`: each link is one that git reads through;
/// - the first is refused as unreadable both times, by the repository's own `config`, whose way leaves the folder that holds it;
/// - the second and the third are each refused so.
#[test]
fn a_configuration_whose_way_leaves_the_folder_that_holds_it_is_refused_wherever_it_leads_back() {
    let returns = of_one_file("configuration-returns");
    let (home, own) = (returns.home(), returns.path().join(".git"));
    std::fs::rename(own.join("config"), own.join("settings")).expect("the file is moved");
    at_home(home, &[("apart/copy/settings", "")]).expect("the folder is made");
    std::fs::copy(own.join("settings"), home.join("apart/copy/settings"))
        .expect("the file is copied");
    let back = home.join("apart/back");
    symlink(&own, &back).expect("the link is made");
    symlink(back.join("settings"), own.join("config")).expect("the link is made");
    let climbs = of_one_file("configuration-climbs");
    let own_of = |folder: &Folder| folder.path().join(".git");
    std::fs::rename(
        own_of(&climbs).join("config"),
        own_of(&climbs).join("settings"),
    )
    .expect("the file is moved");
    symlink("../.git/settings", own_of(&climbs).join("config")).expect("the link is made");
    let tracked = of_one_file("configuration-in-the-tree");
    std::fs::create_dir(tracked.path().join("policy")).expect("the folder is made");
    std::fs::rename(
        own_of(&tracked).join("config"),
        tracked.path().join("policy/settings"),
    )
    .expect("the file is moved");
    symlink("../policy/settings", own_of(&tracked).join("config")).expect("the link is made");

    let before = asked(returns.path());
    std::fs::remove_file(&back).expect("the link is removed");
    symlink(home.join("apart/copy"), &back).expect("the link is made");
    let after = asked(returns.path());
    let by_git = [
        listed_by_git(climbs.home(), climbs.path()),
        listed_by_git(tracked.home(), tracked.path()),
    ];
    let refused = [asked(climbs.path()), asked(tracked.path())];

    assert_eq!(
        by_git,
        [these(["main.py"]), these(["main.py", "policy/settings"])]
    );
    assert_eq!(
        [before, after],
        [refusal("config", LEAVES), refusal("config", LEAVES)]
    );
    assert_eq!(
        refused,
        [refusal("config", LEAVES), refusal("config", LEAVES)]
    );
}

/// A configuration of which the system will not say what stands on the way refuses the repository by the file's name, in the system's own words.
///
/// Scenario: the members are two repositories, each of which holds `main.py`. The first's `config` is moved to the end of a chain of folders in the folder `far` of its own folder, each named with 250 letters, until the file's path through them passes what the system reads as one path, each name of it within the limit, and a link in its place leads to it through a short link in each folder of the chain. The second's `config` is moved into a folder `vault` of its own folder, a link to it stands in its place, and `vault` is set to the mode `000` while the repository is asked. Beside each, the system is asked the same thing once by the test itself, the first by the way's whole path.
///
/// Expected behavior:
/// - the folder at the mode `000` is one that the test's user cannot enter;
/// - each is refused as unreadable: the refusal opens with the repository's own `config`, and gives the words in which the system refuses the test the same: a path too long, and no permission.
#[test]
fn a_configuration_that_the_system_will_not_place_refuses_the_repository_by_the_file_s_name() {
    let long = of_one_file("configuration-long");
    let own = long.path().join(".git");
    std::fs::create_dir(own.join("far")).expect("the folder is made");
    let reached = past_the_limit(&own.join("far"), &own.join("config")).expect("the file is moved");
    let way = reached
        .strip_prefix(&own)
        .expect("the file stands in its own folder");
    symlink(way, own.join("config")).expect("the link is made");
    let too_long = std::fs::metadata(own.join(spelled(way))).map(|_| ());
    let closed = of_one_file("configuration-closed");
    let vault = closed.path().join(".git/vault");
    std::fs::create_dir(&vault).expect("the folder is made");
    std::fs::rename(closed.path().join(".git/config"), vault.join("settings"))
        .expect("the file is moved");
    symlink("vault/settings", closed.path().join(".git/config")).expect("the link is made");

    let unplaced = asked(long.path());
    let (not_entered, behind) = {
        let _closed = Locked::at(&vault, 0o000).expect("the folder's mode is set");
        (
            std::fs::metadata(vault.join("settings")).map(|_| ()),
            asked(closed.path()),
        )
    };

    let path_too_long = too_long.expect_err("the system reads no path that long");
    let no_permission = not_entered.expect_err("the test's user cannot enter the folder");
    assert_eq!(path_too_long.kind(), std::io::ErrorKind::InvalidFilename);
    assert_eq!(unplaced, refusal("config", &path_too_long.to_string()));
    assert_eq!(behind, refusal("config", &no_permission.to_string()));
}

/// A configuration that a link names past the system's limit is as none, on every system: the repository opens as one that holds no `config`.
///
/// Scenario: the members are three repositories, each of which holds `main.py`, not recorded. The first's `config` is replaced by a link to a name of 300 letters, longer than any system names; the second's by a link to a name of 200 characters U+0085, 400 bytes, longer than a system names that counts a name's bytes, and at which nothing stands on one that counts its characters; the third's is removed. The system is asked what stands at each of the two names, and each working tree is listed.
///
/// Expected behavior:
/// - the system names the name of 300 letters too long, and the name of 400 bytes too long where it counts a name's bytes, and finds nothing there where it counts its characters, as macOS does;
/// - each lists `main.py`, as the repository that holds no `config` does: the library, which takes a `config` that the system will not give it for an empty one, opens each as one that holds none.
#[test]
fn a_configuration_that_a_link_names_past_the_system_s_limit_is_as_none_on_every_system() {
    let named = [
        ("configuration-named-letters", "n".repeat(300)),
        ("configuration-named-bytes", "\u{85}".repeat(200)),
    ];
    let none = of_one_file("configuration-removed");
    std::fs::remove_file(none.path().join(".git/config")).expect("the file is removed");
    let linked = named.map(|(folder, name)| {
        let folder = of_one_file(folder);
        let config = folder.path().join(".git/config");
        std::fs::remove_file(&config).expect("the file is removed");
        symlink(&name, &config).expect("the link is made");
        let told = std::fs::metadata(folder.path().join(".git").join(&name)).map(|_| ());
        (folder, told.map_err(|error| error.kind()))
    });
    let bytes = if cfg!(target_os = "macos") {
        std::io::ErrorKind::NotFound
    } else {
        std::io::ErrorKind::InvalidFilename
    };

    let listings = linked.each_ref().map(|(folder, _)| listed(folder.path()));
    let with_none = listed(none.path());

    let told = linked.each_ref().map(|(_, told)| *told);
    assert_eq!(told, [Err(std::io::ErrorKind::InvalidFilename), Err(bytes)]);
    assert_eq!(with_none, Ok(these(["main.py"])));
    assert_eq!(listings, [with_none.clone(), with_none]);
}

/// A configuration inside the repository that cannot be read refuses the repository by the file's name, and gives no listing in silence.
///
/// Scenario: the members are three repositories, each of which holds `main.py`. The first's `config` is set to the mode `000` while the repository is asked. The second's `config` is replaced by a link to itself. The third's `config` is replaced by a link to `objects`, a folder of its own folder. Beside the first and the third, the test itself asks the system for the file's bytes.
///
/// Expected behavior:
/// - the first's `config` is one that the test's user cannot read;
/// - the first is refused as unreadable, by the repository's own `config`, in the words in which the system refuses the test its bytes;
/// - the second is refused so, in the judgment's own words: the way passes more links than the system follows on one path;
/// - the third is refused so, in the words in which the system refuses the test the bytes of a folder.
#[test]
fn a_configuration_inside_the_repository_that_cannot_be_read_refuses_the_repository() {
    let closed = of_one_file("configuration-no-read");
    let circle = of_one_file("configuration-circle");
    let folder = of_one_file("configuration-folder");
    let config = |of: &Folder| of.path().join(".git/config");
    std::fs::remove_file(config(&circle)).expect("the file is removed");
    symlink("config", config(&circle)).expect("the link is made");
    std::fs::remove_file(config(&folder)).expect("the file is removed");
    symlink("objects", config(&folder)).expect("the link is made");

    let its_config = config(&closed);
    let (not_read, without_reading) = {
        let _closed = Locked::at(&its_config, 0o000).expect("the file's mode is set");
        (std::fs::read(&its_config).map(|_| ()), asked(closed.path()))
    };
    let (in_a_circle, to_a_folder) = (asked(circle.path()), asked(folder.path()));
    let no_bytes_of_a_folder = std::fs::read(config(&folder)).map(|_| ());

    let no_permission = not_read.expect_err("the test's user cannot read the file");
    let a_folder = no_bytes_of_a_folder.expect_err("a folder has no bytes to give");
    assert_eq!(
        without_reading,
        refusal("config", &no_permission.to_string())
    );
    let passes = format!(
        "the way to it passes more than {FOLLOWED} links, and the system follows no more on one path"
    );
    assert_eq!(in_a_circle, refusal("config", &passes));
    assert_eq!(to_a_folder, refusal("config", &a_folder.to_string()));
}

/// A configuration that holds no configuration is refused by the file's name, in words that hold nothing of it.
///
/// Scenario: the members are two repositories, each of which holds `main.py`. The first's `config` is overwritten with a letter. The second's `config` states that a working tree has a configuration of its own, and its `config.worktree` holds a letter.
///
/// Expected behavior:
/// - the first is refused as unreadable: the refusal opens with the repository's own `config` and says that what it holds is no configuration in git's form, in exactly those words;
/// - the second is refused so, by its own `config.worktree`.
#[test]
fn a_configuration_that_holds_no_configuration_is_refused_in_words_that_hold_nothing_of_it() {
    let letter = "Dear friend,\nthe key is under [the mat = = =\n";
    let first = of_one_file("configuration-none");
    std::fs::write(first.path().join(".git/config"), letter).expect("the file is written");
    let second = of_one_file("configuration-none-of-its-own");
    states(second.path(), OF_ITS_OWN);
    std::fs::write(second.path().join(".git/config.worktree"), letter)
        .expect("the file is written");

    let refused = [asked(first.path()), asked(second.path())];

    assert_eq!(
        refused,
        [refusal("config", NONE), refusal("config.worktree", NONE)]
    );
}

/// A configuration that the library refuses for what it states is refused in words that hold nothing of it.
///
/// Scenario: the members are two repositories, each of which holds `main.py`, and each of whose `config` is a configuration in git's form. The first's states the repository's format as version 77, which the library does not open. The second's states `seven words that name no format` as the format by which the repository names its objects.
///
/// Expected behavior:
/// - the first is refused as unreadable: the refusal names the repository by the folder that was given, and says no more than that the git library does not open it;
/// - the second is refused so, and says that its objects are named by a format whose name is no word: the words stated are not said again.
#[test]
fn a_configuration_that_the_library_refuses_for_what_it_states_holds_none_of_it_in_the_refusal() {
    let version = of_one_file("configuration-version");
    states(version.path(), "[core]\n\trepositoryformatversion = 77\n");
    let format = of_one_file("configuration-format");
    let stated = "[extensions]\n\tobjectFormat = seven words that name no format\n";
    states(format.path(), stated);
    let unreadable = |folder: &Folder, why: &str| -> Result<(), TreeError> {
        Err(TreeError::Unreadable {
            what: format!("The repository `{}`", folder.path().display()),
            why: why.to_owned(),
        })
    };

    let refused = [asked(version.path()), asked(format.path())];

    let no_word = "its objects are named by a format whose name is no word, and a repository of `sha1` alone is read";
    assert_eq!(
        refused,
        [
            unreadable(&version, "the git library does not open it"),
            unreadable(&format, no_word),
        ]
    );
}

/// A repository whose own configuration a link leads to under the folder that holds it is read as git reads it.
///
/// Scenario: the members are two repositories, each of which holds `draft.bak`, `main.py` and `policy/hidden`, which names `*.bak`, none recorded, and states `policy/hidden` as its exclude file, and each of whose `config` is then moved and replaced by a link to where it went. The first's goes to `kept/settings` of its own folder, one folder down. The second's own folder stands apart from its working tree, and its `config` goes to `settings` of that folder.
///
/// Expected behavior:
/// - each one's paths are `main.py` and `policy/hidden`, with no `draft.bak`: the configuration is read through the link;
/// - each listing is the one that git itself gives as a user whose own files ignore nothing.
#[test]
fn a_repository_whose_own_configuration_a_link_leads_to_under_its_folder_is_read() {
    let files = Prepared::new()
        .file("draft.bak", "a draft\n")
        .file("main.py", "main = 1\n")
        .file("policy/hidden", "*.bak\n");
    let stating = ["config", "--local", "core.excludesFile", "policy/hidden"];
    let within = holding("configuration-within", &files);
    let _ = git(within.home(), within.path(), &stating);
    let own = within.path().join(".git");
    std::fs::create_dir(own.join("kept")).expect("the folder is made");
    std::fs::rename(own.join("config"), own.join("kept/settings")).expect("the file is moved");
    symlink("kept/settings", own.join("config")).expect("the link is made");
    let apart = apart("configuration-apart", &files);
    let _ = git(apart.home(), apart.path(), &stating);
    let own = apart.home().join("own");
    std::fs::rename(own.join("config"), own.join("settings")).expect("the file is moved");
    symlink("settings", own.join("config")).expect("the link is made");

    let (in_its_git, in_its_own) = (listed(within.path()), listed(apart.path()));

    assert_eq!(in_its_git, Ok(these(["main.py", "policy/hidden"])));
    assert_eq!(in_its_own, Ok(these(["main.py", "policy/hidden"])));
    assert_eq!(in_its_git, Ok(listed_by_git(within.home(), within.path())));
    assert_eq!(in_its_own, Ok(listed_by_git(apart.home(), apart.path())));
}

/// A folder whose files state a working tree elsewhere is refused by the file that states it, and no way starts or stays in the folder that is stated.
///
/// Scenario: the members are three folders, each asked as a repository. The first is the own folder of a linked working tree, under its repository's own folder, whose `gitdir` names the linked tree as its working tree. The second is the same folder of another repository, whose shared `config` is replaced by a link, written from the system's root, to a letter that stands in the linked working tree. The third is a repository whose own configuration states another folder as its working tree.
///
/// Expected behavior:
/// - the first is refused as unreadable, by the repository at the folder asked, the `gitdir` of whose own folder states a working tree elsewhere;
/// - the second is refused as unreadable, by the repository's own `config`, whose way leaves the folder that holds it: the letter is not read, so nothing is said of whether it is a configuration;
/// - the third is refused as the first is, by its own `config`.
#[test]
fn a_folder_whose_files_state_a_working_tree_elsewhere_is_refused_by_the_file_that_states_it() {
    let refused_by = |folder: &Path, file: &str| -> Result<(), TreeError> {
        Err(TreeError::Unreadable {
            what: format!("The repository `{}`", folder.display()),
            why: format!(
                "{file} states a working tree elsewhere, and a repository is read at the top of its working tree alone"
            ),
        })
    };
    let plain = of_one_file("configuration-names");
    let _tree = linked(&plain, "configuration-names-linked");
    let its_own = plain
        .path()
        .join(".git/worktrees/configuration-names-linked");
    let letter = of_one_file("configuration-names-letter");
    let read = linked(&letter, "configuration-names-letter-linked");
    let no_configuration = "Dear friend,\nthis is no configuration.\n";
    std::fs::write(read.path().join("letter"), no_configuration).expect("the file is written");
    let shared = letter.path().join(".git");
    std::fs::remove_file(shared.join("config")).expect("the file is removed");
    symlink(read.path().join("letter"), shared.join("config")).expect("the link is made");
    let of_the_letter = shared.join("worktrees/configuration-names-letter-linked");
    let states = of_one_file("configuration-states");
    let elsewhere = states.home().join("elsewhere");
    std::fs::create_dir(&elsewhere).expect("the folder is made");
    let stating = ["config", "--local", "core.worktree"].map(OsStr::new);
    let words = [&stating[..], &[elsewhere.as_os_str()]].concat();
    let _ = git(states.home(), states.path(), &words);

    let answered = [asked(&its_own), asked(&of_the_letter), asked(states.path())];

    assert_eq!(
        answered,
        [
            refused_by(&its_own, "the `gitdir` of its own folder"),
            refusal("config", LEAVES),
            refused_by(states.path(), "its own `config`"),
        ]
    );
}
