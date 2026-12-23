// SPDX-License-Identifier: MIT OR Apache-2.0
//! A clone whose files `git` wrote with other line ends than its commits hold, as `git` for Windows writes them: no change for `impact`, where an edit of one is, and where two commits that differ so are one (2.1 and 2.10 of `docs/spec/impact.md`).

use std::path::Path;

use super::{held, tests};
use crate::checked::ends::cloned;
use crate::lines::committed;
use crate::profile::{placed, ran};

/// The files of the repository that the clone is made from: a module, the test that imports it, a test that imports nothing, a table that is no Python, and a file that holds a zero byte, which `git` takes for binary.
const FILES: [(&str, &str); 5] = [
    ("shop.py", "RATE = 1\n"),
    ("tests/test_shop.py", "import shop\n"),
    ("tests/test_alone.py", "ALONE = 1\n"),
    ("rates.csv", "a,b\n"),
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

/// A clean working tree whose files `git` wrote with CRLF is an empty change, an edit in one of its files is a change of that file alone, and a commit of other line ends alone is a change of the history.
///
/// Scenario: a repository commits a module `shop.py` and the test that imports it, `rates.csv` and a file that holds a zero byte, all with LF; a clone is made with `core.autocrlf=true`, and `impact --base HEAD` is asked of it as it is, with `shop.py` edited beside its CRLF, and with `rates.csv` edited so in its place. Then a repository of the same files records `rates.csv` with CRLF as a second commit, and is asked of the two commits and of its working tree.
///
/// Expected behavior:
/// - `git` writes `rates.csv` with CRLF and the file with the zero byte as it was;
/// - the clean clone is an empty change that owes no test;
/// - with `shop.py` edited, `tests/test_shop.py` alone is owed, and the one ground is that no recording is given, where another path would be a ground before it;
/// - with `rates.csv` edited, the answer is everything, by `unread` at `rates.csv` alone;
/// - of the two commits the answer is that too, and of the working tree against the first an empty change.
#[test]
fn a_clone_whose_files_git_writes_with_crlf_is_an_empty_change_and_an_edit_there_is_one() {
    let autocrlf = ["-c", "core.autocrlf=true"];
    let (clone, home, made) = cloned("impacted-ends", &FILES, &autocrlf).unwrap();
    let written = ["rates.csv", "image.bin"].map(|name| std::fs::read(clone.join(name)).unwrap());
    let of_the_tree = |top: &Path, base: &str| asked(top, &home, &["--base", base]).unwrap();

    let clean = of_the_tree(&clone, "HEAD");
    placed(&clone, "shop.py", "RATE = 2\r\n").unwrap();
    let python = of_the_tree(&clone, "HEAD");
    placed(&clone, "shop.py", "RATE = 1\r\n").unwrap();
    placed(&clone, "rates.csv", "a,c\r\n").unwrap();
    let table = of_the_tree(&clone, "HEAD");

    let recorded = clone.with_file_name("upstream");
    let made_too = committed(&recorded, &home, &[("rates.csv", "a,b\r\n")]).unwrap();
    let of_the_history = asked(&recorded, &home, &["--at", "HEAD", "--base", "HEAD~1"]).unwrap();
    let of_its_tree = of_the_tree(&recorded, "HEAD~1");

    assert!(made && made_too);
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
    assert_eq!(table, (everything.clone(), vec![]));
    assert_eq!(of_the_history, (everything, vec![]));
    assert_eq!(of_its_tree, empty);
}
