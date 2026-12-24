// SPDX-License-Identifier: MIT OR Apache-2.0
//! The step of the job `publish` that refuses a commit that did not add the
//! release entry of its version. A start by hand runs on a branch, and so
//! builds the newest commit of `main`; the entry and `CHANGELOG.md` say
//! what changed up to the commit that added the entry. So a version is
//! published from that commit alone, and that commit holds no waiting file
//! of `changes/`, which would ship unsaid. This file runs the step, as the
//! committed workflow holds it, in checkouts of a small tree, each fetched
//! two commits deep as the job's checkout fetches it, with what the step
//! that gathers writes for it (`versions.rs`).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::versions::written;
use super::whole::script_of_publish;

/// The step of the job `publish` that refuses the commit.
const STEP: &str = "Refuse a commit that did not add the release entry of its version";

/// What the step's refusal says to do instead, for an alpha.
const WAY: &str = "start the release from main right after the pull request that prepared the alpha lands, while that commit is the newest; where another has landed since, prepare the next alpha with cargo xtask release --alpha, and publish it once it lands";

/// What the step's refusal says to do instead, for a release.
const RELEASE_WAY: &str = "start the release from main right after the pull request that prepared the release lands, while that commit is the newest; where another has landed since, prepare the next release with cargo xtask release, and publish it once it lands";

/// Returns whether `git`, run in `folder` with `words` and with no
/// configuration of the machine or of its user, ended well.
fn git(folder: &Path, words: &[&str]) -> bool {
    Command::new("git")
        .current_dir(folder)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args([
            "-c",
            "user.name=release",
            "-c",
            "user.email=release@example.invalid",
        ])
        .args(words)
        .output()
        .is_ok_and(|output| output.status.success())
}

/// Makes, under `root`, the tree of the version `version`, with a branch
/// at each commit: `before`, which holds the waiting file
/// `changes/a-fix.toml` and the folder's own `changes/.keep`; `added`, the
/// version's release, which gathers the file into its entry,
/// `releases/<version>.toml`; `later`, which
/// changes another file after it; `moved`, a change that lands on
/// `before` with the waiting file `changes/b-later.toml` while the release
/// waits for review; `caught-up`, the release once it merged `moved`; and
/// the two ways that it lands then, `squash`, one commit on `moved`, and
/// `merged`, a merge commit on `moved`.
fn history(root: &Path, version: &str) -> PathBuf {
    let tree = root.join(format!("tree-{version}"));
    let written = |name: &str, text: &str| {
        let file = tree.join(name);
        file.parent()
            .is_some_and(|parent| fs::create_dir_all(parent).is_ok())
            && fs::write(file, text).is_ok()
    };
    let committed = |message: &str| {
        git(&tree, &["add", "--all", "."])
            && git(&tree, &["commit", "--quiet", "--message", message])
    };
    let branch =
        |name: &str, from: &str| git(&tree, &["switch", "--quiet", "--create", name, from]);
    assert!(fs::create_dir_all(&tree).is_ok());
    assert!(git(&tree, &["init", "--quiet", "--initial-branch=before"]));
    assert!(written("README.md", "ordy\n"));
    assert!(written("changes/.keep", ""));
    assert!(written("changes/a-fix.toml", "kind = \"fixed\"\n"));
    assert!(committed("before"));
    assert!(branch("added", "before"));
    assert!(fs::remove_file(tree.join("changes/a-fix.toml")).is_ok());
    assert!(written(
        &format!("releases/{version}.toml"),
        &format!("version = \"{version}\"\n")
    ));
    assert!(committed("added"));
    assert!(branch("later", "added"));
    assert!(written("README.md", "ordy, later\n"));
    assert!(committed("later"));
    assert!(branch("moved", "before"));
    assert!(written("changes/b-later.toml", "kind = \"added\"\n"));
    assert!(committed("moved"));
    assert!(branch("caught-up", "added"));
    assert!(git(&tree, &["merge", "--quiet", "--no-edit", "moved"]));
    assert!(branch("squash", "moved"));
    assert!(git(&tree, &["merge", "--quiet", "--squash", "caught-up"]));
    assert!(committed("squash"));
    assert!(branch("merged", "moved"));
    assert!(git(
        &tree,
        &["merge", "--quiet", "--no-ff", "--no-edit", "caught-up"]
    ));
    tree
}

/// Returns how the step ended and what it printed, run as the workflow runs
/// it, under bash, in a checkout of the branch `branch` of `tree`, fetched
/// `depth` commits deep, for a run at the version `version`, with what the
/// step that gathers writes for it.
fn step(root: &Path, tree: &Path, branch: &str, depth: &str, version: &str) -> (bool, String) {
    let checkout = root.join(format!("{branch}-{depth}-{version}"));
    let temp = root.join(format!("{branch}-{depth}-{version}-temp"));
    let source = format!("file://{}", tree.display());
    let target = checkout.display().to_string();
    assert!(git(
        root,
        &[
            "clone", "--quiet", "--depth", depth, "--branch", branch, &source, &target
        ]
    ));
    assert!(fs::create_dir_all(&temp).is_ok());
    for (name, text) in written(version) {
        assert!(fs::write(temp.join(name), format!("{text}\n")).is_ok());
    }
    Command::new("bash")
        .args(["--noprofile", "--norc", "-eo", "pipefail", "-c"])
        .arg(script_of_publish(STEP))
        .current_dir(&checkout)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("RUNNER_TEMP", &temp)
        .output()
        .map_or_else(
            |_| (false, "bash did not start".to_owned()),
            |output| {
                (
                    output.status.success(),
                    String::from_utf8_lossy(&output.stdout).into_owned(),
                )
            },
        )
}

/// An alpha is published from the commit that added its release entry, and
/// from no other, and not where a file of `changes/` still waits.
///
/// Scenario: the tree of [`history`] at `0.1.0-alpha.1`. The step runs in
/// a checkout two commits deep of `added`; of `later`; of `later`, for a
/// run at `0.1.0-alpha.2`, and for one at the release `0.1.0`; in a
/// checkout of `added` one commit deep; and two commits deep, of `squash`
/// and of `merged`, the release landed after it merged `main`, which had
/// brought `changes/b-later.toml`. Then the tree of [`history`] at the
/// release `0.1.0`, whose `squash` and `merged` the step runs in as well.
///
/// Expected behavior:
/// - `added` passes, `changes/.keep` aside, and the step says that the
///   commit added the entry;
/// - `later` is refused: the entry was added before it, and the step says
///   what to do instead, to start the release right after the alpha's pull
///   request lands or to prepare the next alpha;
/// - at `0.1.0-alpha.2`, `later` is refused: it holds no entry of it;
/// - at `0.1.0`, `later` is refused as well, and the step names the command
///   that writes a release's entry, `cargo xtask release`, and says to
///   prepare the next release with it;
/// - the checkout one commit deep is refused: it holds no parent, so it
///   cannot tell whether the commit added the entry;
/// - `squash` and `merged` are each refused, though each added the entry:
///   `changes/b-later.toml` waits there, and the step names it and says to
///   prepare the next alpha from the current `main`;
/// - at the release, `squash` and `merged` are refused in the same way,
///   and the step says that the file landed after the release was
///   prepared, and to prepare the next release from the current `main`
///   with `cargo xtask release`.
#[test]
fn an_alpha_is_published_from_the_commit_that_added_its_entry_alone() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("release-added");
    let _ = fs::remove_dir_all(&root);
    assert!(fs::create_dir_all(&root).is_ok());
    let tree = history(&root, "0.1.0-alpha.1");
    let entry = "releases/0.1.0-alpha.1.toml";

    assert_eq!(
        step(&root, &tree, "added", "2", "0.1.0-alpha.1"),
        (true, format!("The run's commit added {entry}.\n"))
    );
    assert_eq!(
        step(&root, &tree, "later", "2", "0.1.0-alpha.1"),
        (
            false,
            format!(
                "::error title=release::{entry} was added before the run's commit, so the entry and CHANGELOG.md would not say all that the commit holds: {WAY}\n"
            )
        )
    );
    assert_eq!(
        step(&root, &tree, "later", "2", "0.1.0-alpha.2"),
        (
            false,
            format!(
                "::error title=release::the run's commit holds no releases/0.1.0-alpha.2.toml, which cargo xtask release --alpha writes: {WAY}\n"
            )
        )
    );
    assert_eq!(
        step(&root, &tree, "later", "2", "0.1.0"),
        (
            false,
            format!(
                "::error title=release::the run's commit holds no releases/0.1.0.toml, which cargo xtask release writes: {RELEASE_WAY}\n"
            )
        )
    );
    assert_eq!(
        step(&root, &tree, "added", "1", "0.1.0-alpha.1"),
        (
            false,
            format!(
                "::error title=release::the checkout holds no parent of the run's commit, so it cannot tell whether that commit added {entry}: the checkout fetches two commits\n"
            )
        )
    );
    for landed in ["squash", "merged"] {
        assert_eq!(
            step(&root, &tree, landed, "2", "0.1.0-alpha.1"),
            (
                false,
                format!(
                    "::error title=release::the run's commit adds {entry} while files of changes/ still wait, changes/b-later.toml: they landed after the alpha was prepared, so it would ship their changes while the entry and CHANGELOG.md leave them out; prepare the next alpha from the current main with cargo xtask release --alpha, which gathers them, and publish it once it lands\n"
                )
            ),
            "{landed}"
        );
    }
    let tree = history(&root, "0.1.0");
    for landed in ["squash", "merged"] {
        assert_eq!(
            step(&root, &tree, landed, "2", "0.1.0"),
            (
                false,
                "::error title=release::the run's commit adds releases/0.1.0.toml while files of changes/ still wait, changes/b-later.toml: they landed after the release was prepared, so it would ship their changes while the entry and CHANGELOG.md leave them out; prepare the next release from the current main with cargo xtask release, which gathers them, and publish it once it lands\n"
                    .to_owned()
            ),
            "{landed} at 0.1.0"
        );
    }
}
