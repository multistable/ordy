// SPDX-License-Identifier: MIT OR Apache-2.0
//! A path that a caller gives past the system's limit, answered by the program as one that names nothing, on every system.

use std::path::Path;

use formats::Outcome;

use crate::lines::git;
use crate::profile::{fresh, placed, ran};

/// The files of the shop, each with its text: a project's `pyproject.toml`, `app.py`, and a test, which imports `app`.
const SHOP: [(&str, &str); 3] = [
    ("pyproject.toml", "[project]\nname = \"shop\"\n"),
    ("app.py", "x = 1\n"),
    ("tests/test_app.py", "import app\n"),
];

/// Returns the reason of the refusal that the program answers to `words` in `folder`, as the user whose home is `home`, or the `says` of each ground of its result; or what it printed where it printed neither.
fn answered(folder: &Path, home: &Path, words: &[&str]) -> Result<Vec<String>, String> {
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
/// Scenario: in a folder of its own, `git` makes a repository of the shop's three files and records them. The program is run in it, as the user whose home the test made, with three paths: a name of 300 letters, longer than any system names; a name of 200 characters U+0085, 400 bytes, longer than a system names that counts a name's bytes, and at which nothing stands on one that counts its characters; and a path of 2,100 folders of one letter, longer than 4,096 bytes. It is asked `profile` of each; `impact` of the second; `check` of the third; `check --compat --config` of the first; and, against `HEAD`, `impact --test` of the first, `impact --recording` of the second and `impact --out` of the first.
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
        git(&top, &home, &["init", "--quiet"]).unwrap(),
        git(&top, &home, &["add", "."]).unwrap(),
        git(&top, &home, &["commit", "--quiet", "-m", "the shop"]).unwrap(),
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
        .map(|(words, _)| answered(&top, &home, words))
        .collect();
    let recorded = answered(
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
