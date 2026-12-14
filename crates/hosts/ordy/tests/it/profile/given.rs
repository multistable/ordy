// SPDX-License-Identifier: MIT OR Apache-2.0
//! A folder given from where the program runs, by a path that is not absolute, judged as from its whole path, as the system resolves it: a repository's own folder asked from its top and from inside it, and a folder beneath a `.git` that cannot be read.

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Output;

use formats::Outcome;

use super::{fresh, placed, profiled, ran};

/// Holds a folder at the mode `000` while it lives, and gives it the mode `755` back when it is let go, whether the test passes or panics.
struct Closed(PathBuf);

impl Closed {
    /// Sets `folder` to the mode `000`.
    fn at(folder: &Path) -> std::io::Result<Self> {
        std::fs::set_permissions(folder, std::os::unix::fs::PermissionsExt::from_mode(0o000))?;
        Ok(Self(folder.to_path_buf()))
    }
}

impl Drop for Closed {
    fn drop(&mut self) {
        let _ =
            std::fs::set_permissions(&self.0, std::os::unix::fs::PermissionsExt::from_mode(0o755));
    }
}

/// Returns the reason of the refusal that `printed` carries as its one line, and its `details.top`, where it has one; or what it printed where it carries no refusal.
pub(super) fn refused_with_top(printed: &Output) -> Result<(String, Option<String>), String> {
    let line = String::from_utf8_lossy(&printed.stdout).into_owned();
    let output = formats::Output::read(&line).map_err(|_| line.clone())?;
    let Outcome::Refusal { refusal, .. } = output.outcome() else {
        return Err(line);
    };
    let top = refusal.details().get("top").and_then(|top| top.as_str());
    Ok((refusal.reason().to_owned(), top.map(str::to_owned)))
}

/// A folder given from where the program runs, by a path that is not absolute, is judged as from its whole path: a repository's own folder asked from the top names the top as the system gives it, and a folder beneath a `.git` that cannot be read is refused as unreadable.
///
/// Scenario: a repository that `git init` made holds `billing/ledger.py`; beside it, a folder `closed` holds a folder `a` and a repository's own folder, `.git`, that `git init` made, which is set to the mode `000` while the program runs. The program is run as the user whose home the test made: in the repository's top, and asked `profile .git`; and in `closed/a`, and asked `profile` with no folder.
///
/// Expected behavior:
/// - the two repositories are made;
/// - `.git` is refused `inside_repository`, whose `top` is the repository's folder as the system gives it;
/// - `closed/a` is refused `unreadable_folder`.
#[test]
fn a_folder_given_from_where_the_program_runs_is_judged_as_from_its_whole_path() {
    let (room, home) = fresh("given-from-here").unwrap();
    let (shop, closed) = (room.join("shop"), room.join("closed"));
    placed(&shop, "billing/ledger.py", "x = 1\n").unwrap();
    std::fs::create_dir_all(closed.join("a")).unwrap();
    let variables = [("HOME", home.as_path())];
    let made = [&shop, &closed].map(|folder| {
        ran("git", &["init", "--quiet"], folder, &variables).is_ok_and(|ran| ran.status.success())
    });
    let ordy = env!("CARGO_BIN_EXE_ordy");

    let inside = ran(ordy, &["profile", ".git"], &shop, &variables).unwrap();
    let beneath = {
        let _closed = Closed::at(&closed.join(".git")).unwrap();
        ran(ordy, &["profile"], &closed.join("a"), &variables).unwrap()
    };

    assert_eq!(made, [true, true]);
    let top = std::fs::canonicalize(&shop).unwrap().display().to_string();
    let inside_at_the_top = ("inside_repository".to_owned(), Some(top));
    assert_eq!(refused_with_top(&inside), Ok(inside_at_the_top));
    let unreadable = ("unreadable_folder".to_owned(), None);
    assert_eq!(refused_with_top(&beneath), Ok(unreadable));
}

/// A repository's own folder asked from inside it is judged as from its whole path, so that its own files are judged before the library reads them: as `.` and with no folder from inside it, and as `..` from a folder of it.
///
/// Scenario: two repositories that `git init` made. The first, `worktree`, states its own folder as its working tree, by its whole path, as `core.worktree`. The second, `leaving`, has its `config` moved beside it, outside it, and a link in its place, `../../cfg`, that leads there. The program is run as the user whose home the test made: in the first's own folder, and asked `profile` with no folder; in the second's own folder, and asked `profile .` and `profile` with no folder; and in the second's `objects`, and asked `profile ..`.
///
/// Expected behavior:
/// - the two repositories are made, the first's configuration set and the second's `config` moved;
/// - the first's own folder, which its configuration states as its working tree, is profiled;
/// - each of the three asked of the second is refused `unreadable_folder`, as a repository whose `config` is reached from outside it.
#[test]
fn a_repository_s_own_folder_asked_from_inside_it_is_judged_as_from_its_whole_path() {
    let (room, home) = fresh("own-from-inside").unwrap();
    let (worktree, leaving) = (room.join("worktree"), room.join("leaving"));
    let variables = [("HOME", home.as_path())];
    let git = |folder: &Path, words: &[&str]| {
        ran("git", words, folder, &variables).is_ok_and(|ran| ran.status.success())
    };
    std::fs::create_dir_all(&worktree).unwrap();
    std::fs::create_dir_all(&leaving).unwrap();
    let own = worktree.join(".git");
    let stated = own.to_str().unwrap();
    let made = [
        git(&worktree, &["init", "--quiet"]),
        git(&worktree, &["config", "core.worktree", stated]),
        git(&leaving, &["init", "--quiet"]),
        std::fs::rename(leaving.join(".git/config"), room.join("cfg")).is_ok(),
        symlink("../../cfg", leaving.join(".git/config")).is_ok(),
    ];
    let ordy = |folder: &Path, words: &[&str]| {
        ran(env!("CARGO_BIN_EXE_ordy"), words, folder, &variables).unwrap()
    };

    let in_its_own = ordy(&own, &["profile"]);
    let asked = [
        ordy(&leaving.join(".git"), &["profile", "."]),
        ordy(&leaving.join(".git"), &["profile"]),
        ordy(&leaving.join(".git/objects"), &["profile", ".."]),
    ];

    assert_eq!(made, [true; 5]);
    assert!(profiled(&in_its_own).is_ok(), "{:?}", profiled(&in_its_own));
    let unreadable = Ok(("unreadable_folder".to_owned(), None));
    assert_eq!(
        asked.each_ref().map(refused_with_top),
        [unreadable.clone(), unreadable.clone(), unreadable]
    );
}
