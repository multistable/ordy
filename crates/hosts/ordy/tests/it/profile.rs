// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program over a working tree: `ordy profile` of a repository that `git` made, read by the engine that the program composes, which no file of the user whom its variables name changes, a folder word that is not text, and every path that a caller gives past the system's limit, answered alike on every system.
//!
//! Each test makes its repository in a folder of its own under cargo's
//! folder for a test's files, as a user whose home the test made beside
//! it; `git` and the program run with no variable of the caller's but
//! `PATH`.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use formats::{Listed, Outcome, Profile};

/// The files of the shop, each with its text: a project's `pyproject.toml`; a package whose `invoice.py` and `ledger.py` import each other; `app.py`, which imports a module that the package does not hold; a test, which imports `app`; and a file that the grammar refuses.
const SHOP: [(&str, &str); 7] = [
    ("pyproject.toml", "[project]\nname = \"shop\"\n"),
    ("billing/__init__.py", ""),
    ("billing/invoice.py", "import billing.ledger\n"),
    ("billing/ledger.py", "import billing.invoice\n"),
    ("app.py", "import billing.missing\n"),
    ("tests/test_app.py", "import app\n"),
    ("broken.py", "def (\n"),
];

/// Returns a folder named `name` under cargo's folder for this crate's test files, and a home beside it, each made empty.
pub(crate) fn fresh(name: &str) -> std::io::Result<(PathBuf, PathBuf)> {
    let room = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let (folder, home) = (room.join(name), room.join(format!("{name}.home")));
    for made in [&folder, &home] {
        if made.exists() {
            std::fs::remove_dir_all(made)?;
        }
        std::fs::create_dir_all(made)?;
    }
    Ok((folder, home))
}

/// Runs `program` with `words` in `folder`, with `variables` and no other variable but the caller's `PATH` and the one that keeps the machine's configuration of `git` unread.
pub(crate) fn ran<W: AsRef<OsStr>>(
    program: &str,
    words: &[W],
    folder: &Path,
    variables: &[(&str, &Path)],
) -> std::io::Result<Output> {
    Command::new(program)
        .args(words)
        .current_dir(folder)
        .env_clear()
        .envs(variables.iter().copied())
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .stdin(Stdio::null())
        .output()
}

/// Returns the profile that `printed` carries as its one line, or what it printed when it carries none.
pub(crate) fn profiled(printed: &Output) -> Result<Profile, String> {
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();
    let output = formats::Output::read(&line).map_err(|_| line.clone())?;
    match output.outcome() {
        Outcome::Result { result, .. } => Profile::read(result).map_err(|_| line),
        Outcome::Refusal { .. } => Err(line),
    }
}

/// The program profiles the working tree of a repository, asked of its top by its path or as the folder that the program runs in.
///
/// Scenario: in a folder of its own, `git init` makes a repository that holds the shop's seven files, none of them recorded, and a link `venv` to a folder that is not there. The program is run as the user whose home the test made: in the home, and asked `profile` of the shop's folder by its whole path; then in the shop's folder, and asked `profile` with no folder.
///
/// Expected behavior:
/// - the repository is made;
/// - each run exits `0` and prints one line, ended by its line feed, that carries a profile;
/// - the two profiles are the same;
/// - the profile is of the files as they stand, and holds 5 source files and 1 test file;
/// - its one cycle holds `billing/invoice.py` and `billing/ledger.py`;
/// - the file not admitted is `broken.py`, no file is capped, and one statement is missing one name;
/// - the link `venv` is left out, as leading outside the tree, and nothing else;
/// - no project is passed over: the shop's `pyproject.toml` names no backend, and states nothing that setuptools would read.
#[test]
fn the_program_profiles_the_working_tree_of_a_repository() {
    let (shop, home) = fresh("profile-shop").unwrap();
    for (path, text) in SHOP {
        let file = shop.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    std::os::unix::fs::symlink("/nowhere/env", shop.join("venv")).unwrap();
    let made = ran(
        "git",
        &["init", "--quiet"],
        &shop,
        &[("HOME", home.as_path())],
    )
    .unwrap();
    let program = env!("CARGO_BIN_EXE_ordy");

    let by_path = ran(
        program,
        &["profile", shop.to_str().unwrap()],
        &home,
        &[("HOME", home.as_path())],
    )
    .unwrap();
    let here = ran(program, &["profile"], &shop, &[("HOME", home.as_path())]).unwrap();

    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    for printed in [&by_path, &here] {
        assert_eq!(printed.status.code(), Some(0));
        let line = String::from_utf8_lossy(&printed.stdout);
        assert_eq!(line.find('\n'), Some(line.len() - 1), "{line}");
    }
    let profile = profiled(&by_path).unwrap();
    assert_eq!(profiled(&here), Ok(profile.clone()));
    assert_eq!(profile.revision, formats::Revision::Working);
    assert_eq!((profile.files.source, profile.files.test), (5, 1));
    let largest = profile.cycles.largest.as_ref().map(Listed::files);
    let cycle = [
        "billing/invoice.py".to_owned(),
        "billing/ledger.py".to_owned(),
    ];
    assert_eq!((profile.cycles.count, largest), (1, Some(&cycle[..])));
    assert_eq!(profile.unread.not_admitted.files(), ["broken.py"]);
    assert_eq!(profile.unread.capped.total(), 0);
    assert_eq!(
        (
            profile.imports.missing.statements,
            profile.imports.missing.names
        ),
        (1, 1)
    );
    let left_out = &profile.unread.left_out;
    let venv = formats::LeftLink {
        path: "venv".to_owned(),
        why: formats::NotThrough::Outside,
    };
    assert_eq!(left_out.links.items(), [venv]);
    assert_eq!((left_out.nested.total(), left_out.not_text.total()), (0, 0));
    assert_eq!(profile.roots.passed_over.total(), 0);
}

/// Writes `text` to the file at `name` under `folder`, with the folders above it, and returns its path.
pub(crate) fn placed(folder: &Path, name: &str, text: &str) -> std::io::Result<PathBuf> {
    let file = folder.join(name);
    if let Some(above) = file.parent() {
        std::fs::create_dir_all(above)?;
    }
    std::fs::write(&file, text)?;
    Ok(file)
}

/// No exclude file and no configuration of the user whom the process's variables name changes what the program profiles.
///
/// Scenario: a repository that `git init` made holds `app.py`, `kept.py` and `rules`, which names `kept.py`, none recorded, and no file of its own ignores or states anything. The members are five users, each of whom names `kept.py` as ignored by one of the ways in which git finds a user's files: a home whose `.config/git/ignore` names it; a home whose `.gitconfig` states the repository's file `rules` as the exclude file, by a path that the repository's own configuration could state; an empty home with `XDG_CONFIG_HOME`, a folder whose `git/ignore` names it; an empty home with `XDG_CONFIG_HOME`, a folder whose `git/config` states `rules`; and an empty home with `GIT_CONFIG_GLOBAL`, a file that states `rules`. As a user whose home is empty and as each of the five, `git` lists the unrecorded files that it does not ignore, and the program is asked the repository's profile by its path.
///
/// Expected behavior:
/// - the repository is made;
/// - as the user whose home is empty, `git` lists `app.py`, `kept.py` and `rules`, and the profile holds 2 source files;
/// - as each of the five, `git` lists `app.py` and `rules` alone: the user's file is one that git finds;
/// - as each of the five, the profile holds 2 source files all the same.
#[test]
fn no_exclude_file_and_no_configuration_of_the_user_changes_what_the_program_profiles() {
    let (repo, home) = fresh("whoever-asks").unwrap();
    for name in ["app.py", "kept.py"] {
        placed(&repo, name, "x = 1\n").unwrap();
    }
    placed(&repo, "rules", "kept.py\n").unwrap();
    let stating = "[core]\n\texcludesFile = rules\n";
    placed(&home, "by-default/.config/git/ignore", "kept.py\n").unwrap();
    placed(&home, "by-gitconfig/.gitconfig", stating).unwrap();
    placed(&home, "folder-ignore/git/ignore", "kept.py\n").unwrap();
    placed(&home, "folder-config/git/config", stating).unwrap();
    let global = placed(&home, "global", stating).unwrap();
    std::fs::create_dir_all(home.join("empty")).unwrap();
    let at = |name: &str| home.join(name);
    let (empty, by_default, by_gitconfig) = (at("empty"), at("by-default"), at("by-gitconfig"));
    let (folder_ignore, folder_config) = (at("folder-ignore"), at("folder-config"));
    let nobody = [("HOME", empty.as_path())];
    let users: [&[(&str, &Path)]; 5] = [
        &[("HOME", by_default.as_path())],
        &[("HOME", by_gitconfig.as_path())],
        &[nobody[0], ("XDG_CONFIG_HOME", folder_ignore.as_path())],
        &[nobody[0], ("XDG_CONFIG_HOME", folder_config.as_path())],
        &[nobody[0], ("GIT_CONFIG_GLOBAL", global.as_path())],
    ];
    let made = ran("git", &["init", "--quiet"], &repo, &nobody).unwrap();
    let by_git = |variables: &[(&str, &Path)]| {
        let words = ["ls-files", "--others", "--exclude-standard"];
        let printed = ran("git", &words, &repo, variables).unwrap();
        String::from_utf8(printed.stdout).unwrap()
    };
    let source = |variables: &[(&str, &Path)]| {
        let words = ["profile", repo.to_str().unwrap()];
        let printed = ran(env!("CARGO_BIN_EXE_ordy"), &words, &home, variables).unwrap();
        profiled(&printed).map(|profile| profile.files.source)
    };

    let as_nobody = (by_git(&nobody), source(&nobody));
    let as_each = users.map(|user| (by_git(user), source(user)));

    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    assert_eq!(as_nobody, ("app.py\nkept.py\nrules\n".to_owned(), Ok(2)));
    for (user, (listed, profiled)) in users.iter().zip(as_each) {
        assert_eq!(listed, "app.py\nrules\n", "{user:?}");
        assert_eq!(profiled, Ok(2), "{user:?}");
    }
}

/// A folder word that is not text is refused before any folder is asked.
///
/// Scenario: the program is run in a folder of its own, as a user whose home the test made, and asked `profile` and the word whose bytes are `odd` and then `0xff`, which is no UTF-8.
///
/// Expected behavior:
/// - it exits `2` and prints one line, ended by its line feed;
/// - the line is the refusal `invalid_word`, at the place `2`;
/// - it writes nothing to standard error.
#[test]
fn a_folder_word_that_is_not_text_is_refused_before_any_folder_is_asked() {
    use std::os::unix::ffi::OsStrExt as _;
    let (folder, home) = fresh("not-text").unwrap();
    let words = [OsStr::new("profile"), OsStr::from_bytes(b"odd\xff")];

    let printed = ran(
        env!("CARGO_BIN_EXE_ordy"),
        &words,
        &folder,
        &[("HOME", home.as_path())],
    )
    .unwrap();

    let line = String::from_utf8(printed.stdout).unwrap();
    assert_eq!(printed.status.code(), Some(2));
    assert_eq!(line.find('\n'), Some(line.len() - 1), "{line}");
    let output = formats::Output::read(&line).unwrap();
    let Outcome::Refusal { refusal, .. } = output.outcome() else {
        panic!("a word that is not text is refused: {line}");
    };
    assert_eq!(refusal.reason(), "invalid_word");
    assert_eq!(refusal.details()["place"], "2");
    assert_eq!(printed.stderr, Vec::<u8>::new());
}

/// The next action after `inside_repository` asks the profile of the repository's top as the system gives it, its links resolved, and carries no word of the caller's.
///
/// Scenario: a repository that `git init` made holds `billing/ledger.py`; beside it stands a link `zq-link` to the repository's folder. The program is run in the home and asked `profile` through the link, by a path that holds the marker `zq`: of the folder `billing`, and of the repository's own folder, `.git`.
///
/// Expected behavior:
/// - the repository is made;
/// - each is refused `inside_repository`, whose `top` is the repository's folder as the system gives it;
/// - the first next action of each is `ordy profile` and that top;
/// - no next action holds the marker.
#[test]
fn the_next_action_after_inside_repository_names_the_top_as_the_system_gives_it() {
    let (shop, home) = fresh("linked-shop").unwrap();
    placed(&shop, "billing/ledger.py", "x = 1\n").unwrap();
    let through = home.join("zq-link");
    std::os::unix::fs::symlink(&shop, &through).unwrap();
    let made = ran(
        "git",
        &["init", "--quiet"],
        &shop,
        &[("HOME", home.as_path())],
    )
    .unwrap();
    let top = std::fs::canonicalize(&shop).unwrap().display().to_string();
    let first = format!("ordy profile {top}");

    let printed: Vec<Output> = [through.join("billing"), through.join(".git")]
        .iter()
        .map(|asked| {
            let words = ["profile", asked.to_str().unwrap()];
            ran(
                env!("CARGO_BIN_EXE_ordy"),
                &words,
                &home,
                &[("HOME", home.as_path())],
            )
            .unwrap()
        })
        .collect();

    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    for answer in printed {
        let line = String::from_utf8(answer.stdout).unwrap();
        let output = formats::Output::read(&line).unwrap();
        let Outcome::Refusal { refusal, .. } = output.outcome() else {
            panic!("a folder inside a repository is refused: {line}");
        };
        assert_eq!(refusal.reason(), "inside_repository");
        assert_eq!(refusal.details()["top"], top.as_str());
        let next: Vec<&str> = output
            .next_actions()
            .iter()
            .map(|next| next.command.as_str())
            .collect();
        assert_eq!(next.first(), Some(&first.as_str()));
        assert!(
            next.iter().all(|command| !command.contains("zq")),
            "{next:?}"
        );
    }
}

/// Holds the folders that a test made, and removes each, with all that it holds, when the test ends, whether it passes or panics, so that nothing of them stays in cargo's folder for a test's files, which a build cache keeps and copies.
///
/// A chain of folders whose path passes the system's limit is removed too:
/// `remove_dir_all` opens each folder relative to the one above it and
/// removes its entries there, as `rm -rf` does, and never asks the system
/// for the whole path.
pub(crate) struct Made(pub(crate) Vec<PathBuf>);

impl Drop for Made {
    fn drop(&mut self) {
        for folder in &self.0 {
            // A folder that cannot be removed is left for the next run's
            // `fresh`, which removes it before it makes its own.
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}

/// Moves the folder `shop` to the end of a chain of folders under `folder`, each named with 250 letters and standing in the one before, until the path that the system resolves passes its limit, 1,024 bytes on macOS and 4,096 elsewhere, and returns the short path that reaches it through links: in `folder` and in each folder of the chain, a link named with the marker `zq` leads into the next folder's own, and the last is the moved folder.
///
/// The chain is made from the folder that the process stands in, which moves down it and then back, since a path from the top of the chain to its end passes the limit.
fn past_the_limit(folder: &Path, shop: &Path) -> std::io::Result<PathBuf> {
    let limit = if cfg!(target_os = "macos") {
        1024
    } else {
        4096
    };
    let stood = std::env::current_dir()?;
    let mut resolved = std::fs::canonicalize(folder)?.as_os_str().len();
    let letters = "a".repeat(250);
    std::env::set_current_dir(folder)?;
    while resolved <= limit {
        std::fs::create_dir(&letters)?;
        std::os::unix::fs::symlink(Path::new(&letters).join("zq"), "zq")?;
        std::env::set_current_dir(&letters)?;
        resolved += letters.len() + 1;
    }
    std::fs::rename(shop, "zq")?;
    std::env::set_current_dir(stood)?;
    Ok(folder.join("zq"))
}

/// Where the system cannot resolve the repository's top, as when its resolved path passes the system's limit, the refusal says the top as it was found and no next action names it, and the top itself is profiled.
///
/// Scenario: a repository that `git init` made holds the shop's seven files, none of them recorded. It is moved to the end of a chain of folders, each named with 250 letters, until its path as the system resolves it passes the system's limit, and is reached by a short path through a link named with the marker `zq` in each folder of the chain. The program is run in the home and asked `profile`, by that short path, of the repository's own folder, `.git`, and of its top. What the test made is removed when it ends, whether it passes or panics.
///
/// Expected behavior:
/// - the repository is made, and the system cannot resolve its top's path through the links;
/// - `.git` is refused `inside_repository`, whose `top` is the top's short path, as it was found;
/// - its next actions are the description of `profile` and the list of every leaf alone: none names the top;
/// - the top is profiled, and holds 5 source files and 1 test file.
#[test]
fn where_the_system_cannot_resolve_the_top_no_next_action_names_it() {
    let (room, home) = fresh("unresolved").unwrap();
    let _made = Made(vec![room.clone(), home.clone()]);
    let shop = room.join("shop");
    for (path, text) in SHOP {
        placed(&shop, path, text).unwrap();
    }
    let made = ran(
        "git",
        &["init", "--quiet"],
        &shop,
        &[("HOME", home.as_path())],
    )
    .unwrap();
    let top = past_the_limit(&room, &shop).unwrap();
    let asked = |folder: &Path| {
        let words = ["profile", folder.to_str().unwrap()];
        let variables = [("HOME", home.as_path())];
        ran(env!("CARGO_BIN_EXE_ordy"), &words, &home, &variables).unwrap()
    };

    let inside = asked(&top.join(".git"));
    let at_the_top = asked(&top);

    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    assert!(std::fs::canonicalize(&top).is_err());
    let line = String::from_utf8(inside.stdout).unwrap();
    let output = formats::Output::read(&line).unwrap();
    let Outcome::Refusal { refusal, .. } = output.outcome() else {
        panic!("a repository's own folder is refused: {line}");
    };
    assert_eq!(refusal.reason(), "inside_repository");
    assert_eq!(refusal.details()["top"], top.to_str().unwrap());
    let next: Vec<&str> = output
        .next_actions()
        .iter()
        .map(|next| next.command.as_str())
        .collect();
    assert_eq!(next, ["ordy describe profile", "ordy describe"]);
    let files = profiled(&at_the_top).map(|profile| (profile.files.source, profile.files.test));
    assert_eq!(files, Ok((5, 1)));
}

/// Returns the reason of the refusal that the program answers to `words` in `folder`, as the user whose home is `home`, or the `says` of each ground of its result; or what it printed where it printed neither.
fn reason_or_says(folder: &Path, home: &Path, words: &[&str]) -> Result<Vec<String>, String> {
    let printed = ran(env!("CARGO_BIN_EXE_ordy"), words, folder, &[("HOME", home)])
        .map_err(|error| error.to_string())?;
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();
    let output = formats::Output::read(&line).map_err(|_| line.clone())?;
    match output.outcome() {
        Outcome::Refusal { refusal, .. } => Ok(vec![refusal.reason().to_owned()]),
        Outcome::Result { result, .. } => {
            let grounds = result["grounds"].as_array().ok_or_else(|| line.clone())?;
            let says = grounds.iter().map(|ground| ground["says"].as_str());
            says.map(|said| said.map(str::to_owned).ok_or_else(|| line.clone()))
                .collect()
        }
    }
}

/// Every path that a caller gives past the system's limit is answered as one that names nothing, with the same reason on every system: the folder of each command, `--config`, `--test` and `--recording`; and `--out`, which names a folder to make, is refused as one that cannot be written.
///
/// Scenario: in a folder of its own, `git` makes a repository of the shop's seven files and records them. The program is run in it, as the user whose home the test made, with three paths: a name of 300 letters, longer than any system names; a name of 200 characters U+0085, 400 bytes, longer than a system names that counts a name's bytes, and at which nothing stands on one that counts its characters; and a path of 2,100 folders of one letter, longer than 4,096 bytes. It is asked `profile` of each; `impact` of the second; `check` of the third; `check --compat --config` of the first; and, against `HEAD`, `impact --test` of the first, `impact --recording` of the second and `impact --out` of the first.
///
/// Expected behavior:
/// - the repository is made, and its files recorded;
/// - each `profile`, the `impact` and the `check` of a folder are refused `unknown_folder`;
/// - `--config` is refused `no_contract_file`;
/// - `--test` is refused `names_nothing`;
/// - `--recording` is answered, and a ground of its result says that the recording given does not read, as no file stands there;
/// - `--out` is refused `unwritable_output`.
#[test]
fn every_path_past_the_system_s_limit_is_answered_alike_on_every_system() {
    let (top, home) = fresh("paths-past-the-limit").unwrap();
    for (path, text) in SHOP {
        placed(&top, path, text).unwrap();
    }
    let made = [
        crate::lines::git(&top, &home, &["init", "--quiet"]).unwrap(),
        crate::lines::git(&top, &home, &["add", "."]).unwrap(),
        crate::lines::git(&top, &home, &["commit", "--quiet", "-m", "the shop"]).unwrap(),
    ];
    let letters = "n".repeat(300);
    let bytes = "\u{85}".repeat(200);
    let long = "a/".repeat(2_100);
    let refusals: [(&[&str], &str); 8] = [
        (&["profile", &letters], "unknown_folder"),
        (&["profile", &bytes], "unknown_folder"),
        (&["profile", &long], "unknown_folder"),
        (&["impact", &bytes], "unknown_folder"),
        (&["check", &long], "unknown_folder"),
        (
            &["check", "--compat", "--config", &letters],
            "no_contract_file",
        ),
        (
            &["impact", "--base", "HEAD", "--test", &letters],
            "names_nothing",
        ),
        (
            &["impact", "--base", "HEAD", "--out", &letters],
            "unwritable_output",
        ),
    ];

    let refused: Vec<_> = refusals
        .iter()
        .map(|(words, _)| reason_or_says(&top, &home, words))
        .collect();
    let recorded = reason_or_says(
        &top,
        &home,
        &["impact", "--base", "HEAD", "--recording", &bytes],
    );

    assert_eq!(made, [true; 3]);
    for (at, ((_, reason), answer)) in refusals.iter().zip(refused).enumerate() {
        assert_eq!(answer, Ok(vec![(*reason).to_owned()]), "line {at}");
    }
    let says = recorded.unwrap_or_else(|line| vec![line]);
    let unread = "The recording given does not read: No file stands at `";
    assert!(says.iter().any(|said| said.starts_with(unread)), "{says:?}");
}
