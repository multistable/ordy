// SPDX-License-Identifier: MIT OR Apache-2.0
//! A clone whose files `git` wrote with other line ends than its commits hold, as `git` for Windows writes them: no change for `impact`, where an edit of one is; and of whichever checkout it is asked, a clean one answers as its commit does (1.81 of `docs/spec/graph.md`, 2.1 and 2.10 of `docs/spec/impact.md`).

use std::path::{Path, PathBuf};

use super::{held, tests};
use crate::checked::ends::cloned;
use crate::lines::{committed, git};
use crate::profile::{fresh, placed, ran};

/// The files of the repository that the clone is made from: a module, the test that imports it, a test that imports nothing, a table and a script that are no Python, and a file that holds a zero byte, which `git` takes for binary.
const FILES: [(&str, &str); 6] = [
    ("shop.py", "RATE = 1\n"),
    ("tests/test_shop.py", "import shop\n"),
    ("tests/test_alone.py", "ALONE = 1\n"),
    ("rates.csv", "a,b\n"),
    ("run.sh", "exit 0\n"),
    ("image.bin", "\0a\nb\n"),
];

/// Returns what `impact`, given `words`, answers in the folder `top`: whether the change is empty, the decision, and its first ground with every path that it names, one space apart; and the tests owed.
fn asked(top: &Path, home: &Path, words: &[&str]) -> Result<(String, Vec<String>), String> {
    let words = [&["impact"], words].concat();
    let printed = ran(env!("CARGO_BIN_EXE_ordy"), &words, top, &[("HOME", home)])
        .map_err(|error| error.to_string())?;
    let fields = [
        "untouched",
        "decision",
        "grounds.0.by",
        "grounds.0.paths.paths",
    ];
    Ok((held(&printed, &fields)?.join(" "), tests(&printed)))
}

/// A clean working tree whose files `git` wrote with CRLF is an empty change, and an edit in one of its files is a change of that file alone.
///
/// Scenario: a repository commits a module `shop.py` and the test that imports it, `rates.csv`, `run.sh` and a file that holds a zero byte, all with LF; a clone is made with `core.autocrlf=true`, and `impact --base HEAD` is asked of it as it is, with `shop.py` edited beside its CRLF, and with `rates.csv` edited so in its place.
///
/// Expected behavior:
/// - `git` writes `rates.csv` with CRLF and the file with the zero byte as it was;
/// - the clean clone is an empty change that owes no test;
/// - with `shop.py` edited, `tests/test_shop.py` alone is owed, and the one ground is that no recording is given, where another path would be a ground before it;
/// - with `rates.csv` edited, the answer is everything, by `unread` at `rates.csv` alone.
#[test]
fn a_clone_whose_files_git_writes_with_crlf_is_an_empty_change_and_an_edit_there_is_one() {
    let autocrlf = ["-c", "core.autocrlf=true"];
    let (clone, home, made) = cloned("impacted-ends", &FILES, &autocrlf).unwrap();
    let written = ["rates.csv", "image.bin"].map(|name| std::fs::read(clone.join(name)).unwrap());
    let of_the_tree = || asked(&clone, &home, &["--base", "HEAD"]).unwrap();

    let clean = of_the_tree();
    placed(&clone, "shop.py", "RATE = 2\r\n").unwrap();
    let python = of_the_tree();
    placed(&clone, "shop.py", "RATE = 1\r\n").unwrap();
    placed(&clone, "rates.csv", "a,c\r\n").unwrap();
    let table = of_the_tree();

    assert!(made);
    assert_eq!(written, [b"a,b\r\n".to_vec(), b"\0a\nb\n".to_vec()]);
    let empty = ("true \"narrowed\" nothing nothing".to_owned(), vec![]);
    let owed = vec!["tests/test_shop.py reached".to_owned()];
    let everything = "nothing \"everything\" \"unread\" [\"rates.csv\"]".to_owned();
    assert_eq!(clean, empty);
    assert_eq!(
        python,
        (
            "nothing \"everything\" \"unrecorded\" nothing".to_owned(),
            owed
        )
    );
    assert_eq!(table, (everything, vec![]));
}

/// Makes, in a folder of its own named `name`, a repository `upstream` of [`FILES`] whose second commit writes `run.sh` and `shop.py` with CRLF and nothing else, and a clone of it for each of `clones`, by its name, made by `git clone` with the words given before its own; returns the folder that holds them, and their user's home, or none where `git` did not make each.
///
/// # Errors
///
/// Where a folder or a file cannot be made, or `git` cannot be started.
fn turned(name: &str, clones: &[(&str, &[&str])]) -> std::io::Result<Option<(PathBuf, PathBuf)>> {
    let (room, home) = fresh(name)?;
    let upstream = room.join("upstream");
    let ends = [("run.sh", "exit 0\r\n"), ("shop.py", "RATE = 1\r\n")];
    placed(&room, "attributes", "* text=auto eol=crlf\n")?;
    let mut made = git(&room, &home, &["init", "--quiet", "upstream"])?
        && committed(&upstream, &home, &FILES)?
        && committed(&upstream, &home, &ends)?;
    for (clone, given) in clones {
        let words = [*given, &["clone", "--quiet", "upstream", clone]].concat();
        made = made && git(&room, &home, &words)?;
    }
    Ok(made.then_some((room, home)))
}

/// A clean checkout answers as its commit does, with whatever line ends `git` wrote its files: a commit of line ends alone is a change of a file that is no Python, and of a Python file none, asked of the working tree as of the history.
///
/// Scenario: the history of [`turned`] is cloned with LF, with `core.autocrlf=true`, and by a user whose attributes ask for `eol=crlf`; `impact` and `check` are asked of each clone against its first commit, of the working tree and with `--at HEAD`.
///
/// Expected behavior:
/// - `git` writes `rates.csv` with LF in the first clone and with CRLF in the others;
/// - the six answers of each command are one, byte for byte, but for the field that says that the working tree was read, and the option;
/// - `impact` names `run.sh` alone, and owes no test that imports `shop.py`.
#[test]
fn a_clean_checkout_answers_as_its_commit_does_whatever_line_ends_git_wrote() {
    let attributes = Path::new(env!("CARGO_TARGET_TMPDIR")).join("ends-clean/attributes");
    let told = format!("core.attributesFile={}", attributes.display());
    let set = ["-c", "core.autocrlf=true"];
    let clones: [(&str, &[&str]); 3] = [("lf", &[]), ("set", &set), ("told", &["-c", &told])];
    let (room, home) = turned("ends-clean", &clones).unwrap().unwrap();
    let answered = |clone: &str, command: &str, words: &[&str]| {
        let words = [&[command, "--base", "HEAD~1"], words].concat();
        let program = env!("CARGO_BIN_EXE_ordy");
        let printed = ran(program, &words, &room.join(clone), &[("HOME", &home)]);
        String::from_utf8(printed.unwrap().stdout)
            .unwrap()
            .replacen(",\"working\":true", "", 1)
            .replacen(",\"at\":\"HEAD\"", "", 1)
    };

    let written = ["lf", "set", "told"]
        .map(|clone| std::fs::read(room.join(clone).join("rates.csv")).unwrap());
    let impact = asked(&room.join("set"), &home, &["--base", "HEAD~1"]).unwrap();

    assert_eq!(written, [&b"a,b\n"[..], b"a,b\r\n", b"a,b\r\n"]);
    for command in ["impact", "check"] {
        let of_the_commit = answered("lf", command, &["--at", "HEAD"]);
        for (clone, _) in clones {
            assert_eq!(answered(clone, command, &[]), of_the_commit, "{clone}");
            let at = answered(clone, command, &["--at", "HEAD"]);
            assert_eq!(at, of_the_commit, "{clone}");
        }
    }
    let everything = "nothing \"everything\" \"unread\" [\"run.sh\"]".to_owned();
    assert_eq!(impact, (everything, vec![]));
}
