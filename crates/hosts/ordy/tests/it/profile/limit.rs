// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every path that a caller gives and that every system refuses as too long, answered alike on every system, as one that cannot be read; and a folder given from a working folder from which its whole path passes the limit, read as it was given.

use std::path::{Path, PathBuf};

use formats::Outcome;

use super::given::refused_with_top;
use super::{Made, SHOP, fresh, placed, profiled, ran};
use crate::lines::git;

/// How long a path the system reads, in bytes, its end among them: 1,024 on macOS, and 4,096 elsewhere.
const LIMIT: usize = if cfg!(target_os = "macos") {
    1024
} else {
    4096
};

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

/// Every path that a caller gives and that every system refuses as too long is answered with the same reason on every system: the folder of each command is one that cannot be read, a recording given does not read, in the system's words; `--config` and `--test` name nothing, since neither is asked of the system; and `--out`, which names a folder to make, is refused as one that cannot be written.
///
/// Scenario: in a folder of its own, `git` makes a repository of the shop's seven files and records them. The program is run in it, as the user whose home the test made, with two paths that every system refuses as too long: a name of 300 letters, and a path of 2,100 folders of one letter, longer than 4,096 bytes, each name of which is within the limit. It is asked `profile` of each; `impact` of the first; `check` of the second; `check --compat --config` of the first; and, against `HEAD`, `impact --test` of the first, `impact --out` of the first and, once a file is added, so that there is a change to answer for, `impact --recording` of the first.
///
/// Expected behavior:
/// - the repository is made, and its files recorded;
/// - each `profile`, the `impact` and the `check` of a folder are refused `unreadable_folder`;
/// - `--config` is refused `no_contract_file`;
/// - `--test` is refused `names_nothing`;
/// - `--recording` is answered, and a ground of its result says that the recording given does not read, as a file that the system refused, and not as one where no file stands;
/// - `--out` is refused `unwritable_output`.
#[test]
fn every_path_that_every_system_refuses_as_too_long_is_answered_alike() {
    let (top, home) = fresh("paths-past-the-limit").unwrap();
    for (path, text) in SHOP {
        placed(&top, path, text).unwrap();
    }
    let made = [
        git(&top, &home, &["init", "--quiet"]).unwrap(),
        git(&top, &home, &["add", "."]).unwrap(),
        git(&top, &home, &["commit", "--quiet", "-m", "the shop"]).unwrap(),
    ];
    let letters = "n".repeat(300);
    let long = "a/".repeat(2_100);
    let refusals: [(&[&str], &str); 7] = [
        (&["profile", &letters], "unreadable_folder"),
        (&["profile", &long], "unreadable_folder"),
        (&["impact", &letters], "unreadable_folder"),
        (&["check", &long], "unreadable_folder"),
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
    placed(&top, "notes.txt", "A change.\n").unwrap();
    let recorded = reason_or_says(
        &top,
        &home,
        &["impact", "--base", "HEAD", "--recording", &letters],
    );

    assert_eq!(made, [true; 3]);
    for (at, ((_, reason), answer)) in refusals.iter().zip(refused).enumerate() {
        assert_eq!(answer, Ok(vec![(*reason).to_owned()]), "line {at}");
    }
    let says = recorded.unwrap_or_else(|line| vec![line]);
    let refused = "The recording given does not read: The file `";
    assert!(
        says.iter().any(|said| said.starts_with(refused)),
        "{says:?}"
    );
}

/// Returns the short path of a working folder made at the end of a chain of folders under `room`, each named with 250 letters and standing in the one before, and a last one that makes the working folder's path as the system resolves it `within` bytes shorter than the system's limit: in `room` and in each folder of the chain, a link named with the marker `zq` leads into the next folder.
fn working_folder(room: &Path, within: usize) -> std::io::Result<PathBuf> {
    let goal = LIMIT - within;
    let letters = "a".repeat(250);
    let mut resolved = std::fs::canonicalize(room)?.as_os_str().len();
    let mut reached = room.to_path_buf();
    let step = |name: &str, reached: &mut PathBuf| -> std::io::Result<()> {
        std::fs::create_dir(reached.join(name))?;
        std::os::unix::fs::symlink(name, reached.join("zq"))?;
        reached.push("zq");
        Ok(())
    };
    while resolved + letters.len() + 2 < goal {
        step(&letters, &mut reached)?;
        resolved += letters.len() + 1;
    }
    step(&"w".repeat(goal - resolved - 1), &mut reached)?;
    Ok(reached)
}

/// A folder given from a working folder from which its whole path passes the system's limit is read as it was given, and profiled, on every system.
///
/// Scenario: a repository that `git init` made holds the shop's seven files, none of them recorded. A working folder is made at the end of a chain of folders, each named with 250 letters, so that its path as the system resolves it is 20 bytes shorter than the system's limit, 1,024 bytes on macOS and 4,096 elsewhere, and is reached by a short path through a link named with the marker `zq` in each folder of the chain. The repository is moved into it, under a name of 40 letters. The program is run there, as the user whose home the test made, and asked `profile` of the repository by that name. What the test made is removed when it ends, whether it passes or panics.
///
/// Expected behavior:
/// - the repository is made; the working folder's path as the system resolves it is 20 bytes shorter than the limit, and the system names no place by the repository's path written from the system's root, as too long;
/// - the repository is profiled, and holds 5 source files and 1 test file.
#[test]
fn a_folder_given_from_a_working_folder_deep_in_the_system_s_limit_is_profiled() {
    let (room, home) = fresh("deep-working-folder").unwrap();
    let _made = Made(vec![room.clone(), home.clone()]);
    let shop = room.join("shop");
    for (path, text) in SHOP {
        placed(&shop, path, text).unwrap();
    }
    let made = git(&shop, &home, &["init", "--quiet"]).unwrap();
    let working = working_folder(&room, 20).unwrap();
    let name = "s".repeat(40);
    std::fs::rename(&shop, working.join(&name)).unwrap();
    let resolved = std::fs::canonicalize(&working).unwrap();
    let whole = std::fs::metadata(resolved.join(&name)).map(|_| ());

    let printed = ran(
        env!("CARGO_BIN_EXE_ordy"),
        &["profile", name.as_str()],
        &working,
        &[("HOME", home.as_path())],
    )
    .unwrap();

    assert!(made);
    assert_eq!(resolved.as_os_str().len(), LIMIT - 20);
    assert_eq!(
        whole.map_err(|error| error.kind()),
        Err(std::io::ErrorKind::InvalidFilename)
    );
    let files = profiled(&printed).map(|profile| (profile.files.source, profile.files.test));
    assert_eq!(files, Ok((5, 1)));
}

/// A repository's own folder asked as `.git` alone from a top deep in the system's limit, where the folder is read as it was given, is answered as `./.git` is: inside the repository, whose top the system gives.
///
/// Scenario: a repository that `git init` made holds the shop's seven files, none of them recorded. It is moved to the end of a chain of folders, each named with 250 letters, under a name of 16 letters, so that its top's path as the system resolves it is 3 bytes shorter than the system's limit, and its `.git`'s passes it; it is reached by a short path through a link named with the marker `zq` in each folder of the chain. The program is run in its top, as the user whose home the test made, and asked `profile .git` and `profile ./.git`. What the test made is removed when it ends, whether it passes or panics.
///
/// Expected behavior:
/// - the repository is made; its top's path as the system resolves it is 3 bytes shorter than the limit, and the system refuses its `.git`'s path from the system's root as too long;
/// - `./.git` is refused `inside_repository`, with a `top`, and `.git` is refused with the same reason and the same `top`.
#[test]
fn a_repository_s_own_folder_asked_alone_from_a_deep_top_is_answered_as_by_its_path() {
    let (room, home) = fresh("deep-own-folder").unwrap();
    let _made = Made(vec![room.clone(), home.clone()]);
    let shop = room.join("shop");
    for (path, text) in SHOP {
        placed(&shop, path, text).unwrap();
    }
    let made = git(&shop, &home, &["init", "--quiet"]).unwrap();
    let top = working_folder(&room, 20).unwrap().join("t".repeat(16));
    std::fs::rename(&shop, &top).unwrap();
    let resolved = std::fs::canonicalize(&top).unwrap();
    let own = std::fs::metadata(resolved.join(".git")).map(|_| ());
    let asked = |folder: &str| {
        let variables = [("HOME", home.as_path())];
        ran(
            env!("CARGO_BIN_EXE_ordy"),
            &["profile", folder],
            &top,
            &variables,
        )
        .unwrap()
    };

    let (alone, by_its_path) = (asked(".git"), asked("./.git"));

    assert!(made);
    assert_eq!(resolved.as_os_str().len(), LIMIT - 3);
    assert_eq!(
        own.map_err(|error| error.kind()),
        Err(std::io::ErrorKind::InvalidFilename)
    );
    let by_its_path = refused_with_top(&by_its_path);
    let reason = by_its_path
        .as_ref()
        .map(|(reason, top)| (reason.as_str(), top.is_some()));
    assert_eq!(reason, Ok(("inside_repository", true)));
    assert_eq!(refused_with_top(&alone), by_its_path);
}
