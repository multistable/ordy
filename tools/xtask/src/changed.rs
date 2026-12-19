// SPDX-License-Identifier: MIT OR Apache-2.0
//! The changed set: every path that differs from the base, committed or not,
//! and every untracked file that git does not ignore, read from git.
//!
//! The base is `--base REF`, else the first of `origin/main` and `main` that
//! exists, else `HEAD`; the change is measured from the merge base of the base
//! and `HEAD`. Outside a git repository the changed set is unknown, and every
//! stage runs: more than a change needs, never less. `--base` there is refused,
//! since the comparison it asks for cannot be made.

use std::path::Path;

use crate::finding::ToolFailure;
use crate::system::{Invocation, Output, RunError, System};

/// What this file reads from git, as a failure of git names it.
const READING: &str = "the changed set";

/// The bases tried in order when `--base` is not given.
const DEFAULT_BASES: [&str; 2] = ["origin/main", "main"];

/// The base where neither default base names a commit, or the repository
/// has none: the change is then measured from the commit checked out.
pub const HEAD: &str = "HEAD";

/// Why no base is known where the default base is [`HEAD`], as a sentence.
pub const NO_DEFAULT_BASE: &str = "neither `origin/main` nor `main` names a commit in this clone.";

/// Names the base the command line asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Base {
    /// The first of `origin/main`, `main` and `HEAD` that exists.
    Default,
    /// The commit that `--base` names.
    Given(String),
}

/// Holds one path of the changed set.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Changed {
    /// The path, from the repository's root.
    pub path: String,
    /// Whether the change deletes it.
    pub deleted: bool,
}

/// Names what is known of the change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// The changed set cannot be read; the text says why, as a sentence.
    Unknown(String),
    /// The changed set against a base.
    Known {
        /// The base, as named.
        base: String,
        /// The commit the change is measured from, abbreviated.
        from: String,
        /// Every changed path, sorted.
        paths: Vec<Changed>,
    },
}

impl Change {
    /// Returns whether the changed set is known and empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        match self {
            Self::Unknown(_) => false,
            Self::Known { paths, .. } => paths.is_empty(),
        }
    }

    /// Returns whether any changed path starts with `prefix`; true when the
    /// changed set is unknown.
    #[must_use]
    pub fn touches(&self, prefix: &str) -> bool {
        match self {
            Self::Unknown(_) => true,
            Self::Known { paths, .. } => {
                paths.iter().any(|changed| changed.path.starts_with(prefix))
            }
        }
    }

    /// Returns the sentence that says why a stage that `touches` nothing of
    /// its own did not run, given what it watches.
    #[must_use]
    pub fn untouched(&self, watched: &str) -> String {
        match self {
            Self::Known { base, paths, .. } if paths.is_empty() => {
                format!("Nothing changed against `{base}`.")
            }
            Self::Unknown(_) | Self::Known { .. } => format!("The change touches {watched}."),
        }
    }
}

/// Reads the changed set of the repository at `root` against `base`.
///
/// # Errors
///
/// Returns a [`ToolFailure`] of `git` when `--base` cannot be honoured, or
/// when git fails inside a repository.
pub fn read(system: &dyn System, root: &Path, base: &Base) -> Result<Change, ToolFailure> {
    if let Some(why) = outside(system, root) {
        return match base {
            Base::Default => Ok(Change::Unknown(why)),
            Base::Given(name) => Err(ToolFailure::new(
                "git",
                &format!("`--base {name}` asks for a comparison with git. {why}"),
                "Run `cargo xtask verify` without `--base` to run every stage, or run it in a git checkout.",
            )),
        };
    }
    let Some((name, sha)) = named(system, root, base)? else {
        // A repository with no commit: every file it would track is new.
        let all = git(
            system,
            root,
            &[
                "ls-files",
                "-z",
                "--cached",
                "--others",
                "--exclude-standard",
            ],
            READING,
        )?;
        let paths = untracked(&all.stdout);
        return Ok(Change::Known {
            base: HEAD.to_owned(),
            from: "no commit".to_owned(),
            paths,
        });
    };
    let merge_base = Invocation::new("git", &["merge-base", &sha, "HEAD"], root);
    let from = match system.run(&merge_base) {
        Ok(output) if output.succeeded() => output.stdout.trim().to_owned(),
        // Unrelated histories have no merge base; the base itself is then
        // what the change is measured from.
        Ok(_) | Err(_) => sha,
    };
    let tracked = git(
        system,
        root,
        &[
            "diff",
            "--name-status",
            "-z",
            "--no-renames",
            "--relative",
            &from,
        ],
        READING,
    )?;
    let others = git(
        system,
        root,
        &["ls-files", "-z", "--others", "--exclude-standard"],
        READING,
    )?;
    let mut paths = name_status(&tracked.stdout);
    paths.extend(untracked(&others.stdout));
    paths.sort();
    paths.dedup();
    let from = from.chars().take(12).collect();
    Ok(Change::Known {
        base: name,
        from,
        paths,
    })
}

/// Why the changed set cannot be read at `root`, or `None` inside a git
/// repository.
fn outside(system: &dyn System, root: &Path) -> Option<String> {
    match system.run(&Invocation::new(
        "git",
        &["rev-parse", "--show-toplevel"],
        root,
    )) {
        Ok(output) if output.succeeded() => None,
        Ok(_) => Some(format!(
            "`{}` is not in a git repository, so the changed set is unknown.",
            root.display()
        )),
        Err(RunError::NotFound) => Some(
            "The program `git` was not found on `PATH`, so the changed set is unknown.".to_owned(),
        ),
        Err(RunError::Refused(why)) => Some(format!(
            "The program `git` could not start ({why}), so the changed set is unknown."
        )),
    }
}

/// The base's name and commit; none in a repository with no commit.
fn named(
    system: &dyn System,
    root: &Path,
    base: &Base,
) -> Result<Option<(String, String)>, ToolFailure> {
    match base {
        Base::Given(name) => {
            let found = commit(system, root, name)?.ok_or_else(|| {
                ToolFailure::new(
                    "git",
                    &format!("`--base {name}` names no commit."),
                    "Name a branch, a tag or a commit that `git rev-parse` knows, such as `--base main`.",
                )
            })?;
            Ok(Some((name.clone(), found)))
        }
        Base::Default => default_base(system, root),
    }
}

/// The first default base that names a commit, with its commit; `HEAD` when
/// neither exists; none in a repository with no commit.
fn default_base(system: &dyn System, root: &Path) -> Result<Option<(String, String)>, ToolFailure> {
    for name in DEFAULT_BASES.iter().chain(&[HEAD]) {
        if let Some(sha) = commit(system, root, name)? {
            return Ok(Some(((*name).to_owned(), sha)));
        }
    }
    Ok(None)
}

/// The commit that `name` names, if any.
fn commit(system: &dyn System, root: &Path, name: &str) -> Result<Option<String>, ToolFailure> {
    let asked = format!("{name}^{{commit}}");
    let output = system
        .run(&Invocation::new(
            "git",
            &["rev-parse", "--verify", "--quiet", &asked],
            root,
        ))
        .map_err(|error| git_failed("rev-parse", READING, &not_started(&error)))?;
    Ok(output.succeeded().then(|| output.stdout.trim().to_owned()))
}

/// Runs git at `root` and returns what it printed when it succeeded.
/// `reading` says what was being read, for the failure's text.
///
/// # Errors
///
/// Returns a failure of `git` that says what was being read and why git gave
/// no answer: that it could not start, or its own reason.
pub fn git(
    system: &dyn System,
    root: &Path,
    args: &[&str],
    reading: &str,
) -> Result<Output, ToolFailure> {
    let command = args.first().copied().unwrap_or_default();
    match system.run(&Invocation::new("git", args, root)) {
        Ok(output) if output.succeeded() => Ok(output),
        Ok(output) => Err(git_failed(
            command,
            reading,
            &format!("It printed: {}", reason(&output)),
        )),
        Err(error) => Err(git_failed(command, reading, &not_started(&error))),
    }
}

/// Why git did not start, as a sentence.
fn not_started(error: &RunError) -> String {
    match error {
        RunError::NotFound => "The program `git` was not found on `PATH`.".to_owned(),
        RunError::Refused(why) => format!("The program could not start: {why}"),
    }
}

/// What git said of its failure: the line that opens with `fatal:`, which
/// its hints on usage follow, else its last words.
fn reason(output: &Output) -> String {
    output
        .stderr
        .lines()
        .find(|line| line.starts_with("fatal:"))
        .map_or_else(|| output.last_words(), str::to_owned)
}

/// The failure of `git <command>` while `reading` was read. The fix names a
/// shallow history only when git's own words are of a commit it does not hold.
fn git_failed(command: &str, reading: &str, said: &str) -> ToolFailure {
    let cut = [
        "unknown revision",
        "bad revision",
        "bad object",
        "Not a valid object name",
    ]
    .iter()
    .any(|sign| said.contains(sign));
    let deepen = if cut {
        "; a shallow history needs `git fetch --deepen`"
    } else {
        ""
    };
    ToolFailure::new(
        "git",
        &format!("`git {command}` failed while {reading} was read. {said}"),
        &format!(
            "Run `git {command}` in the repository to read its error, and correct what stops it{deepen}."
        ),
    )
}

/// Reads `git diff --name-status -z --no-renames`: a status, then a path.
#[must_use]
pub fn name_status(text: &str) -> Vec<Changed> {
    let fields: Vec<&str> = text.split('\0').filter(|field| !field.is_empty()).collect();
    fields
        .chunks(2)
        .filter_map(|pair| match pair {
            [status, path] => Some(Changed {
                path: (*path).to_owned(),
                deleted: status.starts_with('D'),
            }),
            _ => None,
        })
        .collect()
}

/// Reads `git ls-files -z`: one path a field, none of them deleted.
#[must_use]
pub fn untracked(text: &str) -> Vec<Changed> {
    text.split('\0')
        .filter(|field| !field.is_empty())
        .map(|path| Changed {
            path: path.to_owned(),
            deleted: false,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Change, Changed, name_status, untracked};

    fn kept(path: &str) -> Changed {
        Changed {
            path: path.to_owned(),
            deleted: false,
        }
    }

    fn deleted(path: &str) -> Changed {
        Changed {
            path: path.to_owned(),
            deleted: true,
        }
    }

    /// A status and a path make one changed path.
    ///
    /// Scenario: an answer of `git diff --name-status -z` is read: three pairs of a status and a path, each field closed by a NUL: `M` with `tools/xtask/src/lib.rs`, `D` with `crates/a/old.rs`, and `A` with `a b.md`, a path that holds a space.
    ///
    /// Expected behavior:
    /// - the changed paths are those three, in the answer's order;
    /// - `crates/a/old.rs` alone is deleted;
    /// - `a b.md` is one path, space and all.
    #[test]
    fn a_status_and_a_path_make_one_changed_path() {
        let text = "M\0tools/xtask/src/lib.rs\0D\0crates/a/old.rs\0A\0a b.md\0";

        assert_eq!(
            name_status(text),
            [
                kept("tools/xtask/src/lib.rs"),
                deleted("crates/a/old.rs"),
                kept("a b.md"),
            ]
        );
    }

    /// An untracked file is a changed path.
    ///
    /// Scenario: two answers of `git ls-files -z` are read: one of two paths, `x.md` and `d/y.rs`, each closed by a NUL, and an empty one.
    ///
    /// Expected behavior:
    /// - the first gives the two paths in its order, neither of them deleted;
    /// - the empty answer gives no path.
    #[test]
    fn an_untracked_file_is_a_changed_path() {
        assert_eq!(untracked("x.md\0d/y.rs\0"), [kept("x.md"), kept("d/y.rs")]);
        assert_eq!(untracked(""), []);
    }

    /// An unknown change touches everything, and an empty one nothing.
    ///
    /// Scenario: a change that could not be read, and a change against `main` that holds no path, are each asked whether they touch `crates/a/` and whether they are empty; the empty one is also asked why a stage that watches `crates/a` did not run.
    ///
    /// Expected behavior:
    /// - the unknown change touches `crates/a/`, and is not empty;
    /// - the empty change does not touch `crates/a/`, and is empty;
    /// - the empty change's reason is `` Nothing changed against `main`. ``, and names nothing that the stage watches.
    #[test]
    fn an_unknown_change_touches_everything_and_an_empty_one_nothing() {
        let unknown = Change::Unknown("Not a repository.".to_owned());
        let empty = Change::Known {
            base: "main".to_owned(),
            from: "abc".to_owned(),
            paths: Vec::new(),
        };

        assert!(unknown.touches("crates/a/") && !unknown.is_empty());
        assert!(!empty.touches("crates/a/") && empty.is_empty());
        assert_eq!(
            empty.untouched("nothing under `crates/a`"),
            "Nothing changed against `main`."
        );
    }
}
