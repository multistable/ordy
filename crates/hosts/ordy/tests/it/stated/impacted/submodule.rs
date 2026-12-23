// SPDX-License-Identifier: MIT OR Apache-2.0
//! A repository whose tests load nothing, with a submodule that one of them reads, and what `impact` answers of it given a recording of a whole run.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::{held, tests};
use crate::lines::{committed, git};
use crate::profile::{fresh, placed, ran};

/// The test that checks the submodule's path and lists the top.
pub(super) const ALONE: &str = "tests/test_alone.py";

/// The test that opens a file of the submodule.
const READS: &str = "tests/test_reads.py";

/// What the recording shows used: the top listed and `sub` checked by [`ALONE`], and `sub/data.txt` opened by [`READS`].
const USES: &str = "{\"path\":\".\",\"listed\":[0]}\n{\"path\":\"sub\",\"checked\":[0]}\n{\"path\":\"sub/data.txt\",\"opened\":[1]}\n";

/// A repository of five tests that load nothing, [`ALONE`] and [`READS`] among them, and of the submodule `sub`, whose one commit holds `data.txt`, all in one commit; with a recording of a whole run at that commit, which holds [`USES`].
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
    /// Returns such a repository, made under a folder named `name`.
    pub(super) fn made(name: &str) -> std::io::Result<Self> {
        let (top, home) = fresh(name)?;
        let sub = top.join("sub");
        let files = [
            (ALONE, "def test_alone():\n    assert 1\n"),
            (
                READS,
                "def test_reads():\n    assert open('sub/data.txt')\n",
            ),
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
            "{{\"format_version\":1,\"producer\":\"by-hand 1\",\"name\":\"r1\",\"commit\":\"{}\",\"whole\":true,\"actors\":[{}]}}\n{USES}",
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
