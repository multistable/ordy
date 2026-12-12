// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program on a repository with its cache empty, warm, stale, damaged, out of reach or absent, and on a second worktree that starts from the first's, and, in `cache/written.rs`, with a range's head kept or not where a project's reading moves: the same line as with no cache; and a check whose working tree reads a `.gitignore` that it does not list, changed or removed: the same record as with no cache.

use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Output;

use formats::{Record, Verdict};

use crate::checked::recorded;
use crate::profile::{fresh, placed, profiled, ran};

mod written;

/// Makes in `top`, as the user of `home`, a repository of 40 files in four packages, each importing the next and a module of the standard library, so that they make one cycle, with a project's file, all recorded.
fn ring(top: &Path, home: &Path) -> std::io::Result<()> {
    for file in 0..40 {
        let text = format!(
            "import os\nimport pkg{}.m{}\n",
            (file + 1) % 4,
            (file + 1) % 40
        );
        placed(top, &format!("pkg{}/m{file}.py", file % 4), &text)?;
    }
    placed(top, "pyproject.toml", "[project]\nname = \"ring\"\n")?;
    let as_user = [("HOME", home)];
    for words in [
        &["init", "--quiet"][..],
        &["add", "--all"],
        &[
            "-c",
            "user.name=a",
            "-c",
            "user.email=a@b",
            "commit",
            "--quiet",
            "-m",
            "ring",
        ],
    ] {
        let made = ran("git", words, top, &as_user)?;
        assert!(
            made.status.success(),
            "{}",
            String::from_utf8_lossy(&made.stderr)
        );
    }
    Ok(())
}

/// Returns every pack under `folder`, at any depth.
fn packs(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(packs(&path));
        } else if path.extension().is_some_and(|ending| ending == "pack") {
            found.push(path);
        }
    }
    found
}

/// Returns what the program printed to its standard output, asserting that it exited `0`.
fn line(printed: &Output) -> String {
    assert_eq!(
        printed.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&printed.stderr)
    );
    String::from_utf8_lossy(&printed.stdout).into_owned()
}

/// The program prints the same line whatever its cache holds, and whether or not it can be read or written.
///
/// Scenario: in a folder of its own, a repository of 40 files that make one cycle is recorded. The program is asked `profile` of it, with `ORDY_CACHE_DIR` naming an empty folder; again, warm; once `pkg0/m0.py` no longer imports the next file, warm; with a second empty folder; once every pack of the first folder is replaced by bytes that are no pack; with `ORDY_CACHE_DIR` naming a file, where no folder can be made; naming a folder that everyone may write; naming a relative path; and with no `HOME` and no `ORDY_CACHE_DIR`.
///
/// Expected behavior:
/// - each run exits `0` and prints one line;
/// - the first run's line carries a profile of 40 source files and one cycle, and the first folder then holds the cache's tag and a pack;
/// - the warm run prints the first run's line, byte for byte;
/// - once the file is edited, the warm run prints a line that carries no cycle, and the same line as the run with the second, empty, folder;
/// - with its packs damaged, with a file for its folder, with a folder that everyone may write, with a relative path and with no folder known, the program prints that same line;
/// - the folder that everyone may write holds no pack, and the relative path stands nowhere under the repository.
#[test]
fn the_program_prints_the_same_line_whatever_its_cache_holds() {
    let (top, home) = fresh("cache").unwrap();
    ring(&top, &home).unwrap();
    let (first, second, file) = (home.join("first"), home.join("second"), home.join("a-file"));
    std::fs::write(&file, "a file\n").unwrap();
    let program = env!("CARGO_BIN_EXE_ordy");
    let printed = |cache: Option<&Path>| {
        let mut variables = vec![("HOME", home.as_path())];
        variables.extend(cache.map(|cache| ("ORDY_CACHE_DIR", cache)));
        ran(program, &["profile"], &top, &variables).unwrap()
    };
    let profile = |cache: Option<&Path>| line(&printed(cache));

    let first_run = printed(Some(&first));
    let cold = line(&first_run);
    let read = profiled(&first_run).unwrap();
    let warm = profile(Some(&first));
    placed(&top, "pkg0/m0.py", "import os\n").unwrap();
    let edited = profile(Some(&first));
    let afresh = profile(Some(&second));
    for pack in packs(&first) {
        std::fs::write(pack, "no pack at all\n").unwrap();
    }
    let damaged = profile(Some(&first));
    let unwritable = profile(Some(&file));
    let open = home.join("open");
    std::fs::create_dir(&open).unwrap();
    std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o777)).unwrap();
    let opened = profile(Some(&open));
    let relative = profile(Some(Path::new("relative-cache")));
    let nowhere = line(&ran(program, &["profile"], &top, &[]).unwrap());

    assert_eq!(
        (read.files.source, read.cycles.count),
        (40, 1),
        "40 source files and one cycle"
    );
    assert!(
        first.join("CACHEDIR.TAG").exists() && !packs(&first).is_empty(),
        "the tag and a pack"
    );
    assert_eq!(warm, cold, "the warm run prints the first run's line");
    assert_ne!(edited, cold, "once edited, the line differs");
    assert_eq!(
        edited, afresh,
        "the warm run after the edit prints the line of an empty cache"
    );
    assert_eq!(
        [
            damaged.as_str(),
            unwritable.as_str(),
            opened.as_str(),
            relative.as_str(),
            nowhere.as_str()
        ],
        [afresh.as_str(); 5],
        "damaged, unwritable, open to all, relative and absent, the same line"
    );
    assert!(
        packs(&open).is_empty() && !top.join("relative-cache").exists(),
        "no pack in the open folder, and nothing at the relative path"
    );
}

/// A second worktree of a repository starts from the first's cache, and prints the line that it prints with none.
///
/// Scenario: in a folder of its own, a repository of 40 files that make one cycle is recorded, and the program is asked `profile` of it with `ORDY_CACHE_DIR` naming an empty folder. A second worktree is added beside it and `pkg0/m0.py` is edited there to import nothing of the ring; the program is asked `profile` of the second worktree with the same folder, and then with a second, empty, folder.
///
/// Expected behavior:
/// - each run exits `0`;
/// - the second worktree's line with the first's cache is its line with an empty cache, byte for byte;
/// - the folder then holds a pack for each worktree, both in one repository's folder.
#[test]
fn a_second_worktree_starts_from_the_first_s_cache_and_prints_the_same_line() {
    let (top, home) = fresh("cache-worktree").unwrap();
    ring(&top, &home).unwrap();
    let (worktree, first, second) = (
        home.join("worktree"),
        home.join("first"),
        home.join("second"),
    );
    let program = env!("CARGO_BIN_EXE_ordy");
    let profile = |folder: &Path, cache: &Path| {
        line(
            &ran(
                program,
                &["profile"],
                folder,
                &[("HOME", home.as_path()), ("ORDY_CACHE_DIR", cache)],
            )
            .unwrap(),
        )
    };
    let _ = profile(&top, &first);
    let words = [
        OsStr::new("worktree"),
        OsStr::new("add"),
        OsStr::new("--quiet"),
        worktree.as_os_str(),
    ];
    let added = ran("git", &words, &top, &[("HOME", home.as_path())]).unwrap();
    assert!(
        added.status.success(),
        "{}",
        String::from_utf8_lossy(&added.stderr)
    );
    placed(&worktree, "pkg0/m0.py", "import os\n").unwrap();

    let seeded = profile(&worktree, &first);
    let alone = profile(&worktree, &second);

    assert_eq!(
        seeded, alone,
        "the second worktree's line with the first's cache is its line with none"
    );
    let held = packs(&first);
    assert_eq!(held.len(), 2, "a pack for each worktree: {held:?}");
    assert_eq!(
        held.first().and_then(|pack| pack.parent()),
        held.last().and_then(|pack| pack.parent()),
        "both in one repository's folder"
    );
}

/// Makes in `top`, as the user of `home`, a repository that records `pkg/__init__.py` on its branch `main`; and then, unrecorded, `imp.py`, which imports `pkg.gen.version`, and `pkg/gen/.gitignore`, which holds `*`: it ignores itself, so that the tree does not list it, and the file `pkg/gen/__init__.py` that would give `pkg.gen`.
fn generated(top: &Path, home: &Path) -> std::io::Result<()> {
    placed(top, "pkg/__init__.py", "")?;
    let as_user = [("HOME", home)];
    for words in [
        &["init", "--quiet", "--initial-branch=main"][..],
        &["add", "--all"],
        &[
            "-c",
            "user.name=a",
            "-c",
            "user.email=a@b",
            "commit",
            "--quiet",
            "-m",
            "base",
        ],
    ] {
        let made = ran("git", words, top, &as_user)?;
        assert!(
            made.status.success(),
            "{}",
            String::from_utf8_lossy(&made.stderr)
        );
    }
    placed(top, "imp.py", "import pkg.gen.version\n")?;
    placed(top, "pkg/gen/.gitignore", "*\n")?;
    Ok(())
}

/// Returns the record of the check of the working tree in `top` against `main`, as the user of `home`, with `ORDY_CACHE_DIR` naming `cache`, whatever it finds; or what failed.
fn checked(top: &Path, home: &Path, cache: &Path) -> Result<Record, String> {
    let printed = ran(
        env!("CARGO_BIN_EXE_ordy"),
        &["check", "--exit-zero", "--base", "main"],
        top,
        &[("HOME", home), ("ORDY_CACHE_DIR", cache)],
    )
    .map_err(|error| error.to_string())?;
    recorded(&printed)
}

/// Returns the verdict of the missing rule in `record`, and the path and the rule of its findings' ignored paths.
fn missing(record: &Record) -> (Option<Verdict>, Vec<(String, String, u64)>) {
    let rule = record
        .rules
        .items()
        .iter()
        .find(|rule| rule.id == "ordy/no-missing-import");
    let ignored = record
        .findings
        .items()
        .iter()
        .filter_map(|finding| finding.ignored_path.clone())
        .map(|ignored| (ignored.path, ignored.file, ignored.line))
        .collect();
    (rule.map(|rule| rule.verdict), ignored)
}

/// Returns the records of the check of [`generated`] made in a folder of its own named `name`: with an empty cache; then, once `change` has changed the working tree, with the same cache and with another, empty, one; or what failed.
fn around(name: &str, change: fn(&Path) -> std::io::Result<()>) -> Result<[Record; 3], String> {
    let failed = |error: std::io::Error| error.to_string();
    let (top, home) = fresh(name).map_err(failed)?;
    generated(&top, &home).map_err(failed)?;
    let (first, second) = (home.join("first"), home.join("second"));
    let before = checked(&top, &home, &first)?;
    change(&top).map_err(failed)?;
    Ok([
        before,
        checked(&top, &home, &first)?,
        checked(&top, &home, &second)?,
    ])
}

/// The missing import of [`generated`] before a change: possible, at `pkg/gen/__init__.py` by line 1 of `pkg/gen/.gitignore`.
fn possible() -> (Option<Verdict>, Vec<(String, String, u64)>) {
    let ignored = (
        "pkg/gen/__init__.py".to_owned(),
        "pkg/gen/.gitignore".to_owned(),
        1,
    );
    (Some(Verdict::PossiblyBroken), vec![ignored])
}

/// A warm check after a `.gitignore` that the working tree does not list changes answers as a cold one: the kept graph's key holds each folder's own file of rules that the listing read, listed or not.
///
/// Scenario: as [`generated`] makes it, the program is asked `check` against `main` with an empty cache; `pkg/gen/.gitignore` is then made to hold `.gitignore` alone, which still ignores itself and no longer `pkg/gen/__init__.py`, and the check is asked again with the same cache and with an empty one.
///
/// Expected behavior:
/// - the first check finds the missing import possible, at `pkg/gen/__init__.py` by line 1 of `pkg/gen/.gitignore`;
/// - after the change, the warm check's record is the cold one's, whose missing import is certain, at no ignored path.
#[test]
fn a_warm_check_after_an_unlisted_gitignore_changes_answers_as_a_cold_one() {
    let [before, warm, cold] = around("cache-unlisted-changed", |top| {
        placed(top, "pkg/gen/.gitignore", ".gitignore\n").map(|_| ())
    })
    .unwrap();

    assert_eq!(missing(&before), possible());
    assert_eq!(warm, cold, "the warm record is the cold one");
    assert_eq!(missing(&cold), (Some(Verdict::Broken), Vec::new()));
}

/// A warm check after a `.gitignore` that the working tree does not list is removed answers as a cold one.
///
/// Scenario: as [`generated`] makes it, the program is asked `check` against `main` with an empty cache; the folder `pkg/gen` is then removed with its `.gitignore`, and the check is asked again with the same cache and with an empty one.
///
/// Expected behavior:
/// - the first check finds the missing import possible, at `pkg/gen/__init__.py` by line 1 of `pkg/gen/.gitignore`;
/// - after the removal, the warm check's record is the cold one's, whose missing import is certain, at no ignored path.
#[test]
fn a_warm_check_after_an_unlisted_gitignore_is_removed_answers_as_a_cold_one() {
    let [before, warm, cold] = around("cache-unlisted-removed", |top| {
        std::fs::remove_dir_all(top.join("pkg/gen"))
    })
    .unwrap();

    assert_eq!(missing(&before), possible());
    assert_eq!(warm, cold, "the warm record is the cold one");
    assert_eq!(missing(&cold), (Some(Verdict::Broken), Vec::new()));
}
