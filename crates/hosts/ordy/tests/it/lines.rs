// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every line that a leaf of the program's tree states, its examples and the command lines that provoke its refusals, run as written by the program over a tree that `git` made.
//!
//! The census of `cli` holds each line on the program's tree over a
//! stand-in, which answers what a test gives it; here the program itself
//! answers, over the engine that it composes, so that a line which the
//! real engine refuses is not taken for one that it answers.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Arc;

use formats::{Outcome, Reason};

use crate::profile::{Made, fresh, placed, ran};
use crate::projects::repository;

mod moving;

/// The reasons that no tree gives, each a fault of the program and none of the files (section 5 of `docs/spec/output.md`): entries that are no tree's, which the working tree of a repository never lists, and a graph that cannot be built, or whose draft a check would not keep, which only a root folder with a `*` or a `"` in its name gives (section 6 of `docs/spec/init.md`). The line that a leaf states for one is proven over the stand-in of `cli`'s census alone.
const NO_TREE_GIVES: [Reason; 2] = [Reason::NotATree, Reason::UnbuiltGraph];

/// Holds a folder at the mode `000`, at which its owner neither lists nor enters it, and gives it a mode of its owner back when it is dropped, so that the folder can be removed whatever the test came to, but a kill: [`opened_up`] mends what a killed run left.
struct Closed(PathBuf);

impl Closed {
    /// Returns `folder`, set to the mode `000`.
    fn at(folder: &Path) -> std::io::Result<Self> {
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o000))?;
        Ok(Self(folder.to_path_buf()))
    }
}

impl Drop for Closed {
    fn drop(&mut self) {
        // A mode that cannot be given back leaves the folder for the next
        // run's `opened_up`, which gives it back or fails on it by name.
        let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
    }
}

/// Gives `folder`, and each folder beneath it that is no link, its owner's mode back, so that what an earlier run left, as a folder at the mode `000` after the run was killed, can be removed; nothing standing there is nothing to mend.
///
/// # Errors
///
/// Where a folder's mode cannot be set or its entries cannot be listed, with the folder's path in the text.
fn opened_up(folder: &Path) -> std::io::Result<()> {
    let named = |error: std::io::Error| {
        std::io::Error::new(error.kind(), format!("`{}`: {error}", folder.display()))
    };
    match std::fs::symlink_metadata(folder) {
        Ok(stands) if stands.is_dir() => {}
        Ok(_) => return Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(named(error)),
    }
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o755)).map_err(named)?;
    for entry in std::fs::read_dir(folder).map_err(named)? {
        opened_up(&entry.map_err(named)?.path())?;
    }
    Ok(())
}

/// import-linter's contracts of the prepared repository: the modules `lib.one` and `lib.two` stand apart, so that each is kept, and a migration writes a rule that a freezing writes back.
const CONTRACTS: &str = "[importlinter]\nroot_package = lib\n\n[importlinter:contract:apart]\nname = One and two stand apart\ntype = independence\nmodules =\n    lib.one\n    lib.two\n";

/// Runs `git` with `words` in `folder`, as the user whose home is `home`, with a name and an address of its own for what it records, and returns whether it succeeded.
///
/// # Errors
///
/// Where `git` cannot be started.
pub(crate) fn git(folder: &Path, home: &Path, words: &[&str]) -> std::io::Result<bool> {
    let named = [
        "-c",
        "user.name=A Test",
        "-c",
        "user.email=test@example.invalid",
    ];
    let words: Vec<&str> = named.iter().chain(words).copied().collect();
    Ok(ran("git", &words, folder, &[("HOME", home)])?
        .status
        .success())
}

/// The files of `lone`: `app.py`, a policy whose `suite` holds the tests under `tests/unit`, a test there and one under `tests/slow`, each loading `app.py`.
const LONE: &[(&str, &str)] = &[
    ("ordy.toml", "[impact]\nsuite = \"tests/unit\"\n"),
    ("app.py", "x = 1\n"),
    ("tests/unit/test_app.py", "import app\n"),
    ("tests/slow/test_slow.py", "import app\n"),
];

/// Makes at `room`, as the user whose home is `home`, the tree over which every stated line runs, and returns whether `git` made each of its repositories and revisions: `room` is a repository whose project holds `app.py`, the package `lib` of the modules `one` and `two`, and `test_app.py`, a test that loads `app.py`, whose `.importlinter` holds one contract that is kept, which records them and then records nothing changed, lets a clone filter its objects, holds the branch `orphan`, which shares none of its history, and whose own files ignore the repositories in it; in it the repository `shop` holds `billing/ledger.py`, `shop.git` is a repository with no working tree, `cut` is a clone of `room` cut to its last revision, `thin` a clone of `room` with no file's bytes and no checkout, `hand` a repository whose one revision, written by hand, records a file named `.GIT`, `lone` a repository of one revision with no remote, whose revision is `orphan`'s and whose policy's `suite` holds `tests/unit` and leaves out the test `tests/slow/test_slow.py`, `twofold`, `garbled` and `keyed` repositories that record no revision, whose working trees hold an `ordy.toml` and a `[tool.ordy]` table, an `ordy.toml` that is no TOML and one that holds a key that no table holds, `unread` one whose working tree adds a file that the grammar refuses, `moved`, `stood`, `unparsed`, `unfrozen`, `blocked`, `doubled`, `jumbled`, `miskeyed` and `linked` those of [`moving::moving`], and `locked` is a folder. Nothing stands at `nope`.
fn prepared(room: &Path, home: &Path) -> std::io::Result<Vec<bool>> {
    let top = [
        ("pyproject.toml", "[project]\nname = \"room\"\n"),
        ("app.py", "x = 1\n"),
        ("lib/__init__.py", ""),
        ("lib/one.py", ""),
        ("lib/two.py", ""),
        ("test_app.py", "import app\n"),
        (
            ".gitignore",
            "locked/\nshop.git/\ncut/\nthin/\nhand/\nlone/\ntwofold/\ngarbled/\nkeyed/\nunread/\nmoved/\nstood/\nunparsed/\nunfrozen/\nblocked/\ndoubled/\njumbled/\nmiskeyed/\nlinked/\n",
        ),
        (".importlinter", CONTRACTS),
    ];
    let origin = format!("file://{}", room.display());
    let made = vec![
        repository(room, home, &top)?,
        git(room, home, &["add", "--all"])?,
        git(
            room,
            home,
            &["commit", "--quiet", "--no-verify", "-m", "one"],
        )?,
        git(
            room,
            home,
            &[
                "commit",
                "--quiet",
                "--allow-empty",
                "--no-verify",
                "-m",
                "two",
            ],
        )?,
        git(room, home, &["config", "uploadpack.allowFilter", "true"])?,
        git(
            room,
            home,
            &["clone", "--quiet", "--depth", "1", &origin, "cut"],
        )?,
        git(
            room,
            home,
            &[
                "clone",
                "--quiet",
                "--no-checkout",
                "--filter=blob:none",
                &origin,
                "thin",
            ],
        )?,
        repository(&room.join("shop"), home, &[("billing/ledger.py", "")])?,
        git(room, home, &["init", "--quiet", "--bare", "shop.git"])?,
        handmade(room, home)?,
        committed(&room.join("lone"), home, LONE)?,
        git(
            room,
            home,
            &["fetch", "--quiet", "lone", "HEAD:refs/heads/orphan"],
        )?,
        repository(
            &room.join("twofold"),
            home,
            &[("ordy.toml", ""), ("pyproject.toml", "[tool.ordy]\n")],
        )?,
        repository(&room.join("garbled"), home, &[("ordy.toml", "[\n")])?,
        repository(&room.join("keyed"), home, &[("ordy.toml", "rules = 1\n")])?,
        unread(&room.join("unread"), home)?,
        moving::moving(room, home)?,
    ];
    placed(room, "locked/kept.py", "")?;
    Ok(made)
}

/// Makes a repository at `folder` that holds each of `files`, recorded in one revision, as the user whose home is `home`; returns whether `git` made it.
///
/// # Errors
///
/// Where a file cannot be written or `git` cannot be started.
pub(crate) fn committed(
    folder: &Path,
    home: &Path,
    files: &[(&str, &str)],
) -> std::io::Result<bool> {
    Ok(repository(folder, home, files)?
        && git(folder, home, &["add", "--all"])?
        && git(
            folder,
            home,
            &["commit", "--quiet", "--no-verify", "-m", "one"],
        )?)
}

/// Makes at `folder` a repository whose one revision holds `app.py`, and whose working tree adds `bad.py`, which the grammar refuses, recorded in no revision; returns whether `git` made it.
///
/// # Errors
///
/// Where a file cannot be written or `git` cannot be started.
fn unread(folder: &Path, home: &Path) -> std::io::Result<bool> {
    let made = committed(folder, home, &[("app.py", "x = 1\n")])?;
    placed(folder, "bad.py", "def (\n")?;
    Ok(made && git(folder, home, &["add", "bad.py"])?)
}

/// The id under which git holds an empty file, known with no object written.
const EMPTY_FILE: [u8; 20] = [
    0xe6, 0x9d, 0xe2, 0x9b, 0xb2, 0xd1, 0xd6, 0x43, 0x4b, 0x8b, 0x29, 0xae, 0x77, 0x5a, 0xd8, 0xc2,
    0xe4, 0x8c, 0x53, 0x91,
];

/// Makes at `room` the repository `hand`, as the user whose home is `home`, whose one revision, written by hand as no checkout makes one, records an empty file named `.GIT`, which git checks out on no system; and returns whether `git` made it.
///
/// # Errors
///
/// Where `git` cannot be started, or the tree object cannot be written beside it.
fn handmade(room: &Path, home: &Path) -> std::io::Result<bool> {
    let hand = room.join("hand");
    std::fs::create_dir_all(&hand)?;
    if !repository(&hand, home, &[])? {
        return Ok(false);
    }
    let mut tree = b"100644 .GIT\0".to_vec();
    tree.extend(EMPTY_FILE);
    let file = hand.join(".git").join("tree-by-hand");
    std::fs::write(&file, tree)?;
    let id = |printed: &Output| String::from_utf8_lossy(&printed.stdout).trim().to_owned();
    let words = ["hash-object", "-t", "tree", "--literally", "-w"];
    let mut words: Vec<&std::ffi::OsStr> = words.iter().map(std::ffi::OsStr::new).collect();
    words.push(file.as_os_str());
    let written = ran("git", &words, &hand, &[("HOME", home)])?;
    let tree = id(&written);
    let named = [
        "-c",
        "user.name=A Test",
        "-c",
        "user.email=test@example.invalid",
    ];
    let words = [&named[..], &["commit-tree", &tree, "-m", "by hand"]].concat();
    let recorded = ran("git", &words, &hand, &[("HOME", home)])?;
    let made = written.status.success() && recorded.status.success();
    Ok(made && git(&hand, home, &["update-ref", "HEAD", &id(&recorded)])?)
}

/// Runs `line` as written, by `bash` in `folder`, with the program's own folder first on the path, `HOME` at `home`, and no other variable but the one that keeps the machine's configuration of `git` unread.
///
/// # Panics
///
/// Where `bash` cannot be started, naming it and the line.
#[expect(
    clippy::panic,
    reason = "what runs a test's line fails as an assertion does, by a panic: only the test calls it"
)]
pub(crate) fn as_written(line: &str, folder: &Path, home: &Path) -> Output {
    let program = Path::new(env!("CARGO_BIN_EXE_ordy"));
    let mut path = program.parent().unwrap_or(folder).as_os_str().to_owned();
    path.push(":");
    path.push(std::env::var_os("PATH").unwrap_or_default());
    Command::new("bash")
        .args(["-c", line])
        .current_dir(folder)
        .env_clear()
        .env("PATH", path)
        .env("HOME", home)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .stdin(Stdio::null())
        .output()
        .unwrap_or_else(|error| panic!("`bash` does not run `{line}`: {error}"))
}

/// Returns each `.git` that stands at `/tmp` or at a folder above it, as written and with its links resolved, or that cannot be told absent: a `.git` that the test's user cannot read stands there, though `git` then finds no repository.
fn dot_gits_at_or_above_tmp() -> Vec<PathBuf> {
    let tmp = Path::new("/tmp");
    let resolved = std::fs::canonicalize(tmp).unwrap_or_else(|_| tmp.to_path_buf());
    tmp.ancestors()
        .chain(resolved.ancestors())
        .map(|folder| folder.join(".git"))
        .filter(|dot_git| {
            !matches!(
                std::fs::symlink_metadata(dot_git),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound
            )
        })
        .collect()
}

/// Asserts that `/tmp`, which the line that a leaf states for `no_repository` names, is a folder in no repository on this machine as the program finds one: no `.git` stands at it or at a folder above it, readable or not, and `git` finds none; so that a refusal of that line for another reason is told from one that the machine causes.
fn assert_tmp_is_in_no_repository(home: &Path) {
    let asked = ran(
        "git",
        &["rev-parse", "--git-dir"],
        Path::new("/tmp"),
        &[("HOME", home)],
    );
    let standing = dot_gits_at_or_above_tmp();
    assert!(
        standing.is_empty() && asked.as_ref().is_ok_and(|asked| !asked.status.success()),
        "`/tmp` is not a folder in no repository on this machine, so the line for `no_repository` cannot be proven here: a `.git` stands at {standing:?}, and `git` answers {asked:?}"
    );
}

/// Returns what `printed` answered: the reason of its refusal, or nothing for a result, or what it printed where its line is neither; and its exit status.
fn answered(printed: &Output) -> (Result<Option<String>, String>, Option<i32>) {
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();
    let told = formats::Output::read(&line).map_or(Err(line), |output| match output.outcome() {
        Outcome::Result { .. } => Ok(None),
        Outcome::Refusal { refusal, .. } => Ok(Some(refusal.reason().to_owned())),
    });
    (told, printed.status.code())
}

/// Every example of a leaf is answered with a result, and every command line that a leaf states for a refusal is refused with that reason, when the program runs each as written over a tree that `git` made.
///
/// Scenario: a tree is prepared with `git`: a repository whose project holds `app.py`, the package `lib` of two modules and the test `test_app.py`, with one contract of import-linter's that is kept and that a migration writes as a rule, recorded twice, and in it a repository `shop` with its folder `billing`, a repository `shop.git` with no working tree, `cut`, a clone of the repository cut to its last revision, `thin`, a clone of it with no file's bytes, `hand`, a repository whose one revision records a file named `.GIT`, nine repositories that no migration or no draft writes in, each for a reason of its own, and a folder `locked` at the mode `000`. Each example and each refusing line of each leaf of the program's tree is run as written, by `bash` in the prepared repository, the program first on the path, leaf after leaf in the tree's order, so that the example of `rules freeze` freezes the rules that the example of `rules migrate` wrote; what the example of `init` writes is taken away before the next leaf's, which write where nothing is declared; a line for a reason that no tree gives is set apart. What the test made is removed when it ends, whether it passes or panics; a kill leaves the tree, `locked` at the mode `000` among it, and the next run gives each of its folders its owner's mode back and removes it before it makes its own.
///
/// Expected behavior:
/// - the repositories, the revisions and the clones are made, and `locked` is a folder that the test's user cannot list;
/// - `/tmp`, which the line for `no_repository` names, is in no repository on this machine: no `.git` stands at it or above it, and `git` finds none;
/// - each example exits `0` with a result, and that of `init` writes `ordy.toml`;
/// - each refusing line exits with its reason's class, and is refused with that reason;
/// - the twelve lines set apart are `ordy check torn`, `ordy impact torn`, `ordy init torn`, `ordy profile torn`, `ordy rules migrate torn` and `ordy rules freeze torn --out flat.ini`, for `not_a_tree`, and the same six of `odd`, for `unbuilt_graph`.
#[test]
fn every_line_that_a_leaf_states_is_answered_as_stated_by_the_program_over_a_prepared_tree() {
    let left = Path::new(env!("CARGO_TARGET_TMPDIR")).join("lines");
    opened_up(&left)
        .unwrap_or_else(|error| panic!("what an earlier run left is not mended: {error}"));
    let (room, home) = fresh("lines")
        .unwrap_or_else(|error| panic!("`{}` is not made afresh: {error}", left.display()));
    let _made = Made(vec![room.clone(), home.clone()]);
    let made = prepared(&room, &home).unwrap_or_else(|error| {
        panic!(
            "the tree is not prepared with `git` at `{}`: {error}",
            room.display()
        )
    });
    let locked = room.join("locked");
    let _closed = Closed::at(&locked).unwrap();
    let tree = cli::tree(Arc::new(run::InMemory::new()));
    let (mut examples, mut refusals, mut set_apart) = (Vec::new(), Vec::new(), Vec::new());
    let mut drafted = Ok(());

    for command in tree.commands() {
        for example in &command.leaf().examples {
            let told = answered(&as_written(example, &room, &home));
            if told != (Ok(None), Some(0)) {
                examples.push(format!("`{example}`: {told:?}"));
            }
        }
        if command.leaf().path == "init" {
            drafted = std::fs::remove_file(room.join("ordy.toml"));
        }
        for (reason, line) in command.refusing_lines() {
            if NO_TREE_GIVES.contains(reason) {
                set_apart.push(*line);
                continue;
            }
            let told = answered(&as_written(line, &room, &home));
            let exit = i32::from(reason.code().exit_class().number());
            if told != (Ok(Some(reason.name().to_owned())), Some(exit)) {
                refusals.push(format!("`{line}`: {told:?}"));
            }
        }
    }

    assert_eq!(made, [true; 17]);
    assert!(std::fs::read_dir(&locked).is_err());
    assert_tmp_is_in_no_repository(&home);
    assert_eq!(examples, Vec::<String>::new());
    assert!(drafted.is_ok(), "{drafted:?}");
    assert_eq!(refusals, Vec::<String>::new());
    assert_eq!(
        set_apart,
        [
            "ordy check torn",
            "ordy check odd",
            "ordy impact torn",
            "ordy impact odd",
            "ordy init torn",
            "ordy init odd",
            "ordy profile torn",
            "ordy profile odd",
            "ordy rules migrate torn",
            "ordy rules migrate odd",
            "ordy rules freeze torn --out flat.ini",
            "ordy rules freeze odd --out flat.ini"
        ]
    );
}

/// What a killed run left, folders at the mode `000` among them, is given its owner's mode back, so that it can be removed; a link beneath it is not followed, and nothing standing is nothing to mend.
///
/// Scenario: under the test's own folder, `mend` holds `outer/inner/kept.py`, with `inner` and then `outer` set to the mode `000`, as a killed run leaves `locked`, and the link `away`, to the folder `elsewhere` beside `mend`, at the mode `500`. What is left is mended, and then removed; then a path where nothing stands is mended.
///
/// Expected behavior:
/// - the mending succeeds, `outer/inner` can be listed again, and `mend` is removed whole;
/// - `elsewhere`, which the link names, keeps the mode `500`;
/// - a path where nothing stands is mended with nothing to do.
#[test]
fn what_a_killed_run_left_is_given_its_mode_back_and_removed() {
    let room = Path::new(env!("CARGO_TARGET_TMPDIR")).join("mend");
    let (left, elsewhere) = (room.join("mend"), room.join("elsewhere"));
    let _ = opened_up(&room);
    let _ = std::fs::remove_dir_all(&room);
    let _made = Made(vec![room.clone()]);
    let inner = left.join("outer/inner");
    placed(&inner, "kept.py", "").unwrap();
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::os::unix::fs::symlink(&elsewhere, left.join("away")).unwrap();
    let mode = |folder: &Path, mode: u32| {
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(mode))
    };
    mode(&elsewhere, 0o500).unwrap();
    mode(&inner, 0o000).unwrap();
    mode(&left.join("outer"), 0o000).unwrap();

    let mended = opened_up(&left);
    let listed = std::fs::read_dir(&inner).map(Iterator::count);
    let removed = std::fs::remove_dir_all(&left);
    let kept = std::fs::metadata(&elsewhere).map(|stands| stands.permissions().mode() & 0o777);
    let nothing = opened_up(&room.join("nowhere"));

    mode(&elsewhere, 0o755).unwrap();
    assert!(mended.is_ok(), "{mended:?}");
    assert_eq!(listed.ok(), Some(1));
    assert!(removed.is_ok(), "{removed:?}");
    assert_eq!(kept.ok(), Some(0o500));
    assert!(nothing.is_ok(), "{nothing:?}");
}

/// Each question is refused for the current folder where the program runs in no repository, in a repository with no working tree, in one whose configuration is two files or no TOML, and at a revision that the folder's history refuses.
///
/// Scenario: the tree of the test above is prepared with `git`. The first example of each leaf that meets a reason where the current folder is such as it names is run, by `bash`: as written, from `/tmp`, for `no_repository`, from `shop.git`, for `bare_repository`, from `twofold`, which holds an `ordy.toml` and a `[tool.ordy]` table, for `two_configurations`, and from `garbled`, whose `ordy.toml` is no TOML, for `invalid_configuration`; and with `--at` after it, at `nope` from the prepared repository, for `no_such_revision`, at `HEAD~1` from `cut`, for `shallow_history`, and at `HEAD` from `thin`, for `missing_objects`, and from `hand`, for `invalid_path`; a reason whose folder no prepared tree gives is set apart.
///
/// Expected behavior:
/// - the repositories are made, and `/tmp` is in no repository on this machine;
/// - the leaves that meet such reasons are `why`, `reach`, `dependents` and `query`;
/// - each example run from `/tmp` is refused `no_repository`, each run from `shop.git` `bare_repository`, each run from `twofold` `two_configurations`, each run from `garbled` `invalid_configuration`, and each run at a revision with the reason of its folder's history, each with its reason's exit;
/// - the reasons set apart, for each of the four, are `inside_repository`, `unreadable_folder`, `not_a_tree` and `unbuilt_graph`, which `cli`'s stand-in proves.
#[test]
fn each_question_is_refused_for_the_folder_where_the_program_runs() {
    let (room, home) =
        fresh("here").unwrap_or_else(|error| panic!("the room is not made: {error}"));
    let _made = Made(vec![room.clone(), home.clone()]);
    let made = prepared(&room, &home).unwrap_or_else(|error| {
        panic!(
            "the tree is not prepared with `git` at `{}`: {error}",
            room.display()
        )
    });
    let tree = cli::tree(Arc::new(run::InMemory::new()));
    let (mut leaves, mut wrong, mut set_apart) = (Vec::new(), Vec::new(), Vec::new());
    let places = [
        (Reason::NoRepository, PathBuf::from("/tmp"), ""),
        (Reason::BareRepository, room.join("shop.git"), ""),
        (Reason::TwoConfigurations, room.join("twofold"), ""),
        (Reason::InvalidConfiguration, room.join("garbled"), ""),
        (Reason::NoSuchRevision, room.clone(), " --at nope"),
        (Reason::ShallowHistory, room.join("cut"), " --at HEAD~1"),
        (Reason::MissingObjects, room.join("thin"), " --at HEAD"),
        (Reason::InvalidPath, room.join("hand"), " --at HEAD"),
    ];

    for command in tree
        .commands()
        .iter()
        .filter(|command| !command.met_here().is_empty())
    {
        leaves.push(command.leaf().path.clone());
        let example = command.leaf().examples.first().cloned().unwrap_or_default();
        for reason in command.met_here() {
            let Some((_, folder, at)) = places.iter().find(|(met, _, _)| met == reason) else {
                set_apart.push(reason.name());
                continue;
            };
            let line = format!("{example}{at}");
            let told = answered(&as_written(&line, folder, &home));
            let exit = i32::from(reason.code().exit_class().number());
            if told != (Ok(Some(reason.name().to_owned())), Some(exit)) {
                wrong.push(format!("`{line}` in `{}`: {told:?}", folder.display()));
            }
        }
    }

    assert_eq!(made, [true; 17]);
    assert_tmp_is_in_no_repository(&home);
    assert_eq!(leaves, ["why", "reach", "dependents", "query"]);
    assert_eq!(wrong, Vec::<String>::new());
    let apart = [
        "inside_repository",
        "unreadable_folder",
        "not_a_tree",
        "unbuilt_graph",
    ];
    assert_eq!(set_apart, [apart, apart, apart, apart].concat());
}
