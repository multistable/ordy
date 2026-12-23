// SPDX-License-Identifier: MIT OR Apache-2.0
//! A repository whose tests load nothing, with a submodule that one of them reads, and what `impact` answers of it given a recording of a whole run; and that a submodule below a folder is answered for as one at the top is.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::{held, tests};
use crate::lines::{committed, git};
use crate::profile::{fresh, placed, ran};

/// The test that checks the submodule's path and lists the top, as the recording shows.
pub(super) const ALONE: &str = "tests/test_alone.py";

/// The test that opens a file of the submodule, as the recording shows.
const READS: &str = "tests/test_reads.py";

/// A repository of five tests that load nothing, [`ALONE`] and [`READS`] among them, and of a submodule, whose one commit holds `data.txt`, all in one commit; with a recording of a whole run at that commit, which shows [`ALONE`] listing the top and checking the submodule's path, and [`READS`] opening its `data.txt`.
pub(super) struct Submoduled {
    /// The repository's top.
    pub(super) top: PathBuf,
    /// The folder that stands for the user's home.
    pub(super) home: PathBuf,
    /// The submodule's folder.
    pub(super) sub: PathBuf,
    /// The recording's file.
    recording: PathBuf,
}

impl Submoduled {
    /// Returns such a repository, made under a folder named `name`, whose submodule stands at `at`, a path from its top.
    pub(super) fn made(name: &str, at: &str) -> std::io::Result<Self> {
        let (top, home) = fresh(name)?;
        let sub = top.join(at);
        let reads = format!("def test_reads():\n    assert open('{at}/data.txt')\n");
        let files = [
            (ALONE, "def test_alone():\n    assert 1\n"),
            (READS, reads.as_str()),
            ("tests/test_a.py", ""),
            ("tests/test_b.py", ""),
            ("tests/test_c.py", ""),
        ];
        let is_made =
            committed(&sub, &home, &[("data.txt", "1\n")])? && committed(&top, &home, &files)?;
        let variables = [("HOME", home.as_path())];
        let commit = ran("git", &["rev-parse", "HEAD"], &top, &variables)?;
        if !is_made || !commit.status.success() {
            return Err(std::io::Error::other("git made no repository"));
        }
        let actors = files.map(|(test, _)| format!("{{\"test\":\"{test}\"}}"));
        let recording = format!(
            "{{\"format_version\":1,\"producer\":\"by-hand 1\",\"name\":\"r1\",\"commit\":\"{}\",\"whole\":true,\"actors\":[{}]}}\n{{\"path\":\".\",\"listed\":[0]}}\n{{\"path\":\"{at}\",\"checked\":[0]}}\n{{\"path\":\"{at}/data.txt\",\"opened\":[1]}}\n",
            String::from_utf8_lossy(&commit.stdout).trim(),
            actors.join(",")
        );
        let recording = placed(&home, "run.jsonl", &recording)?;
        Ok(Self {
            top,
            home,
            sub,
            recording,
        })
    }

    /// Returns what `impact`, given `words` and the recording, answers in the repository: the decision, its first ground with the paths that it names, its second, and whether the change is empty, one space apart; and the tests owed.
    pub(super) fn asked(&self, words: &[&str]) -> Result<(String, Vec<String>), String> {
        let given = [OsStr::new("--recording"), self.recording.as_os_str()];
        let words = ["impact"].iter().chain(words).map(OsStr::new).chain(given);
        let words: Vec<&OsStr> = words.collect();
        let variables = [("HOME", self.home.as_path())];
        let printed = ran(env!("CARGO_BIN_EXE_ordy"), &words, &self.top, &variables)
            .map_err(|error| error.to_string())?;
        let fields = [
            "decision",
            "grounds.0.by",
            "grounds.0.paths.paths",
            "grounds.1",
            "untouched",
        ];
        Ok((held(&printed, &fields)?.join(" "), tests(&printed)))
    }

    /// Runs `git` with `words` in `folder`, and returns whether it did what they ask.
    pub(super) fn step(&self, folder: &Path, words: &[&str]) -> std::io::Result<bool> {
        git(folder, &self.home, words)
    }
}

/// A submodule below a folder in which something moved is a path that the change touches, named by its whole path, and nothing that a recording shows of it explains it.
///
/// Scenario: a repository records five tests that load nothing and the submodule `vendor/lib`, and a recording of a whole run at that commit shows `tests/test_alone.py` checking `vendor/lib` and listing the top, and another test opening `vendor/lib/data.txt`. That file is edited, and `impact --base HEAD` is asked of the working tree; the edit is recorded in the submodule and the submodule's new commit in the repository, and `impact --at HEAD --base HEAD~1` is asked.
///
/// Expected behavior:
/// - both answers are `everything`, by `unread` at `vendor/lib` alone, and owe `tests/test_alone.py`, by the recording.
#[test]
fn a_submodule_below_a_folder_in_which_something_moved_is_a_changed_path() {
    let made = Submoduled::made("impacted-submodule-below", "vendor/lib").unwrap();
    let record = ["commit", "--quiet", "--no-verify", "--all", "-m", "step"];

    placed(&made.sub, "data.txt", "2\n").unwrap();
    let of_the_tree = made.asked(&["--base", "HEAD"]).unwrap();
    let recorded = [&made.sub, &made.top].map(|folder| made.step(folder, &record).unwrap());
    let of_the_history = made.asked(&["--at", "HEAD", "--base", "HEAD~1"]).unwrap();

    assert_eq!(recorded, [true, true]);
    let everything = "\"everything\" \"unread\" [\"vendor/lib\"] nothing nothing".to_owned();
    let answer = (everything, vec![format!("{ALONE} recorded")]);
    assert_eq!([of_the_tree, of_the_history], [answer.clone(), answer]);
}
