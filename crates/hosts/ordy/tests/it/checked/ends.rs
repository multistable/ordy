// SPDX-License-Identifier: MIT OR Apache-2.0
//! A clone whose files `git` writes with other line ends than its commits hold: no change for the check, where any other edit is one (4.3 of `docs/spec/check.md`).

use std::path::PathBuf;
use std::process::Output;

use super::asked;
use crate::lines::{committed, git};
use crate::profile::{fresh, placed};

/// The files of the repository that each clone below is made from: `a.py`, which imports `b.py`, and `bad.py`, which does not parse, so that the head never reads it whole.
const FILES: [(&str, &str); 3] = [
    ("a.py", "import b\n"),
    ("b.py", "x = 1\n"),
    ("bad.py", "def (\n"),
];

/// Makes, in a folder of its own named `name`, a repository of `files` on its branch `main` and a clone of it, `clone`, made by `git clone` with the words `given` before its own, as the user whose home is `home`; returns the clone's folder and whether `git` made each.
///
/// # Errors
///
/// Where a folder or a file cannot be made, or `git` cannot be started.
pub(crate) fn cloned(
    name: &str,
    files: &[(&str, &str)],
    given: &[&str],
) -> std::io::Result<(PathBuf, PathBuf, bool)> {
    let (room, home) = fresh(name)?;
    let mut clone = vec!["clone", "--quiet"];
    clone.extend_from_slice(given);
    clone.extend(["upstream", "clone"]);
    let made = git(
        &room,
        &home,
        &["init", "--quiet", "--initial-branch=main", "upstream"],
    )? && committed(&room.join("upstream"), &home, files)?
        && git(&room, &home, &clone)?;
    Ok((room.join("clone"), home, made))
}

/// Returns the exit of `printed` and the line that it printed.
fn exited(printed: &Output) -> (Option<i32>, String) {
    (
        printed.status.code(),
        String::from_utf8_lossy(&printed.stdout).into_owned(),
    )
}

/// A file that `git` writes into the working tree with CRLF where its commit holds LF is no change for the check, whether a setting or the repository's attributes ask for it; an edit beside the line ends is one.
///
/// Scenario: a repository commits `a.py`, `b.py` and `bad.py` with LF line ends; one clone is made with `core.autocrlf=true`, and another of a repository that commits the same files beside a `.gitattributes` of `* text eol=crlf`; the program is asked `check` in each, with no base named, so that the base is the clone's own commit. Then a line is added to the first clone's `bad.py`, and it is asked again.
///
/// Expected behavior:
/// - `git` writes `bad.py` with CRLF in each clone;
/// - each check exits `0`: no file differs from its commit but for its line ends, and `bad.py`, not read whole, is no change;
/// - with the line added, the check exits `6`, refused `unread_change` for `bad.py`.
#[test]
fn files_that_git_writes_with_crlf_are_no_change_and_an_edit_beside_them_is_one() {
    let (converted, home, made) =
        cloned("ends-converted", &FILES, &["-c", "core.autocrlf=true"]).unwrap();
    let attributed_files = [FILES.as_slice(), &[(".gitattributes", "* text eol=crlf\n")]].concat();
    let (attributed, other_home, made_too) =
        cloned("ends-attributed", &attributed_files, &[]).unwrap();
    let written =
        [&converted, &attributed].map(|clone| std::fs::read(clone.join("bad.py")).unwrap());

    let checked = exited(&asked(&converted, &home, &["check"]).unwrap());
    let checked_too = exited(&asked(&attributed, &other_home, &["check"]).unwrap());
    placed(&converted, "bad.py", "def (\r\ny = 2\r\n").unwrap();
    let edited = exited(&asked(&converted, &home, &["check"]).unwrap());

    assert!(made && made_too);
    assert_eq!(written, [b"def (\r\n", b"def (\r\n"]);
    assert_eq!(checked.0, Some(0), "{}", checked.1);
    assert_eq!(checked_too.0, Some(0), "{}", checked_too.1);
    assert_eq!(edited.0, Some(6), "{}", edited.1);
    assert!(
        edited.1.contains("\"reason\":\"unread_change\""),
        "{}",
        edited.1
    );
    assert!(edited.1.contains("\"files\":\"bad.py\""), "{}", edited.1);
}
