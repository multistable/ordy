// SPDX-License-Identifier: MIT OR Apache-2.0
//! The seventh reason: a pull request that changes a held path lands only
//! once a whole read is recorded, a `first` or a `second`, and its last
//! record line is of its head.
//!
//! The held paths are [`paths`], the one function that every reader of
//! them calls, each a pattern: a file, a folder that ends in `/`, or
//! `**/<name>`, the name in any folder, the top among them. They are what
//! `GOVERNANCE.md` names as the files that judge a change, and that page
//! itself; and for each settings file, every place where its program reads
//! that setting, by the program's own documented search: cargo reads
//! `.cargo/config.toml` and `.cargo/config` in the folder it runs in and in
//! each above it (the Cargo Book, "Configuration"); Clippy reads
//! `clippy.toml` and `.clippy.toml` in the crate's folder and above it
//! (Clippy's book, "Configuration"); rustfmt reads `rustfmt.toml` and
//! `.rustfmt.toml` in a file's folder and above it (rustfmt's
//! "Configurations"); rustup reads `rust-toolchain.toml` and
//! `rust-toolchain` in the folder it runs in and above it (the rustup book,
//! "Overrides"). Each Python program's search is read from its source at
//! the version that `python/uv.lock` holds: ruff 0.17.6 reads `.ruff.toml`,
//! `ruff.toml` or `pyproject.toml` of a file's folder or of one above it
//! (`crates/ruff_workspace/src/pyproject.rs`, `settings_toml` and
//! `find_settings_toml`); pyright 1.1.414 reads `pyrightconfig.json` or
//! `pyproject.toml` of its project's folder or of one above it
//! (`packages/pyright-internal/src/common/pathConsts.ts` and
//! `analyzer/service.ts`, `findConfigFileHereOrUp`); pytest 9.2.0 reads
//! `pytest.toml`, `.pytest.toml`, `pytest.ini`, `.pytest.ini`,
//! `pyproject.toml`, `tox.ini` or `setup.cfg` of its arguments' folder or
//! of one above it, in that order (`_pytest/config/findpaths.py`,
//! `CONFIG_LOADERS_BY_NAME`); import-linter 2.17 reads `setup.cfg`,
//! `.importlinter` or `pyproject.toml` (`importlinter/adapters/user_options.py`).
//! nextest reads the workspace's
//! `.config/nextest.toml` and the file that `verify` gives it (nextest's
//! "Configuration"); a coding harness reads `.claude/settings.json` and
//! `.claude/settings.local.json` of the folder it runs in, and `.mcp.json`
//! for the servers it starts (the harness's "Settings"); GitHub reads a
//! file of code owners in `.github/`, at the top and in `docs/` (GitHub's
//! "About code owners"), and its name is held in any folder, which takes in
//! the three; git reads a `.gitattributes` in any folder for the files
//! below it (git's "gitattributes"), which decides the bytes of each file
//! that a check reads, and its name is held in any folder. The root `Cargo.toml` is held whole, since its
//! `[workspace.lints]` is held and a path cannot tell a table, and so is
//! `python/pyproject.toml`, which holds the Python programs' settings and
//! the member's contract of layers. A `conftest.py` is code and not a
//! setting, and is not held: the stage `pytest` counts a suite's tests
//! against its files, which holds what one could hide. A changed file is read by its name
//! and, when it was renamed, by its name before, so that a held file moved
//! out is held too.
//!
//! What lands a change to a held path is read from the record lines of the
//! description's `## Review` that [`review::records`] reads in the form,
//! each of a commit of the pull request by its first ten characters, as
//! the line's `head` gives it: a line of any other head is no read, and a
//! finding of its own; and lines of the same text are one line, at the
//! place of the first. Among them there is a read of the whole change, a
//! `first`, or a `second`, which reads it again after a High finding; and
//! the last of them, of any kind, names the head that is judged, so that
//! each round of fixes or merge of `main` after the whole read is read by a
//! `follow-up` of its own. So one whole read by an agent that did not write
//! the change, and a read of each round after it, stand where a person's
//! approval would, and no person's approval is asked. Who wrote a line is
//! not read: the line names nobody, and the record is trusted as the
//! project's agents write it.

use crate::finding::Finding;
use crate::stages::quoted;

use super::answers::Answers;
use super::judge::{held_by, short};
use super::review::{self, Kind, SECTION};

/// The held paths, as patterns, in the order that `GOVERNANCE.md` names
/// them, a file at the top beside its pattern where the page names both,
/// less `tools/xtask/`, which that page lets merge as any other change
/// until the tool is complete.
const HELD: [&str; 40] = [
    ".github/workflows/",
    ".claude/hooks/",
    ".claude/settings.json",
    "crates/map.toml",
    "deny.toml",
    "clippy.toml",
    "rust-toolchain.toml",
    ".cargo/config.toml",
    "Cargo.toml",
    "perch.yaml",
    ".perch/rules/",
    "**/clippy.toml",
    "**/.clippy.toml",
    "**/rustfmt.toml",
    "**/.rustfmt.toml",
    "**/rust-toolchain.toml",
    "**/rust-toolchain",
    "**/.cargo/config.toml",
    "**/.cargo/config",
    "python/pyproject.toml",
    "**/pyproject.toml",
    "**/ruff.toml",
    "**/.ruff.toml",
    "**/pyrightconfig.json",
    "**/pytest.toml",
    "**/.pytest.toml",
    "**/pytest.ini",
    "**/.pytest.ini",
    "**/tox.ini",
    "**/setup.cfg",
    "**/.importlinter",
    ".config/nextest.toml",
    "tools/xtask/nextest.toml",
    "**/.claude/settings.json",
    "**/.claude/settings.local.json",
    "**/.mcp.json",
    ".github/rules.toml",
    "**/CODEOWNERS",
    "**/.gitattributes",
    "GOVERNANCE.md",
];

/// Returns the held paths, as patterns.
#[must_use]
pub const fn paths() -> &'static [&'static str] {
    &HELD
}

/// Returns whether a change to `path` waits for a whole read and a read of
/// its head.
#[must_use]
pub fn holds(path: &str) -> bool {
    paths().iter().any(|pattern| matches(pattern, path))
}

/// Returns whether `path` is one that `pattern` holds.
fn matches(pattern: &str, path: &str) -> bool {
    if let Some(name) = pattern.strip_prefix("**/") {
        path == name || path.ends_with(&format!("/{name}"))
    } else if pattern.ends_with('/') {
        path.starts_with(pattern)
    } else {
        path == pattern
    }
}

/// Returns the seventh reason's findings: a list of the changed files that
/// GitHub gives cut short, and a held path that changes with a record line
/// of no commit of the pull request, with no `first` or `second`, or with a
/// last record line of another head.
#[must_use]
pub fn findings(answers: &Answers) -> Vec<Finding> {
    let number = answers.number;
    let mut found = Vec::new();
    let listed = answers.files.len();
    let counted = answers.pull.files;
    let whole = u64::try_from(listed).is_ok_and(|listed| listed >= counted);
    if !whole {
        found.push(held_by(
            number,
            &format!(
                "GitHub lists {listed} of the {counted} changed files of the pull request, and a held path among the rest cannot be seen."
            ),
            "Split the change into pull requests of fewer files: GitHub lists 3,000 files of a pull request at most.",
        ));
    }
    let mut touched: Vec<&str> = answers
        .files
        .iter()
        .flat_map(|file| std::iter::once(file.path.as_str()).chain(file.before.as_deref()))
        .filter(|path| holds(path))
        .collect();
    touched.sort_unstable();
    touched.dedup();
    if touched.is_empty() {
        return found;
    }
    let changes = format!(
        "The pull request changes the held path(s) {}",
        quoted(&touched)
    );
    found.extend(unread(answers, &changes));
    found
}

/// The findings of a held path that changes, `changes` saying which: each
/// record line of a head that is no commit of the pull request, which is no
/// read; no `first` or `second`, which is no whole read; and a last line of
/// another head than the one judged. Lines of the same text are one, at the
/// first's place.
fn unread(answers: &Answers, changes: &str) -> Vec<Finding> {
    let number = answers.number;
    let head = short(&answers.pull.head);
    let again = format!("then run `cargo xtask land --check {number}` again");
    let commits: Vec<String> = answers
        .commits
        .iter()
        .map(|commit| short(&commit.sha))
        .collect();
    let mut found = Vec::new();
    let mut reads = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for (line, read) in review::records(&answers.pull.body) {
        // A line that an earlier one writes the same is that line.
        if seen.contains(&line) {
            continue;
        }
        seen.push(line.clone());
        if commits.contains(&read.head) {
            reads.push(read);
            continue;
        }
        found.push(held_by(
            number,
            &format!(
                "{changes}, and the record line `{line}` of the section `## {SECTION}` is of `{}`, which is no commit of the pull request, so it is no read.",
                read.head
            ),
            &format!(
                "Name in its `head` the commit of the pull request that the review read, or take the line out, {again}."
            ),
        ));
    }
    let read_whole = reads.iter().any(|read| match read.kind {
        Kind::First | Kind::Second => true,
        Kind::FollowUp => false,
    });
    if !read_whole {
        found.push(held_by(
            number,
            &format!(
                "{changes}, and the section `## {SECTION}` holds no `first` or `second` record line of a commit of the pull request: a change to a held path waits for a read of the whole change."
            ),
            &format!(
                "Have the whole change read against `REVIEW.md` by an agent that wrote none of it, and add the `first` line that the read leaves after the others, {again}."
            ),
        ));
    }
    let last = reads.last().map(|read| read.head.as_str());
    if let Some(read) = last.filter(|read| *read != head) {
        found.push(held_by(
            number,
            &format!(
                "{changes}, and the last record line of the section `## {SECTION}` is of the head `{read}`, where `land` judges the head `{head}`: no read of this head is recorded."
            ),
            &format!(
                "Have the commits after `{read}` read against `REVIEW.md` by an agent that did not write them, and add the `follow-up` line that the read leaves after the others, {again}: a read of an earlier head does not count."
            ),
        ));
    }
    found
}
