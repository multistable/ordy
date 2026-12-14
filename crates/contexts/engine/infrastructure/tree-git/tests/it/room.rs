// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where the tests make their folders, how they make a repository that
//! holds files, in its own folder or with that folder apart, and open
//! or ask one, how they make a folder that cannot be read, the bounds
//! that the tests build up to, the system's two and the most that one
//! file of rules holds, and a place whose path passes the system's limit
//! as a whole.

use std::ffi::OsStr;
use std::fs::Permissions;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};

use ordy_tree_git::{GitTree, Repository};
use ports::TreeError;
use ports_suite::tree::{Folder, Prepared};

use crate::git::{add, git, repository};

/// How long a path the system reads, in bytes, its end among them: 1,024
/// on a Mac, and 4,096 elsewhere.
pub(crate) const LIMIT: usize = if cfg!(target_os = "macos") {
    1024
} else {
    4096
};

/// A name that the system holds and that is wide: as many letters `é` as
/// a name may hold, 200 of them, 400 bytes, on a Mac, which counts a
/// name's UTF-16 units, 255 at most, and 127, 254 bytes, elsewhere, where
/// a system counts its bytes. On a Mac it is longer, in bytes, than any
/// name of a system that counts bytes.
pub(crate) fn wide() -> String {
    "é".repeat(if cfg!(target_os = "macos") { 200 } else { 127 })
}

/// How many links the system follows on one path: 32 on a Mac, and 40
/// elsewhere.
pub(crate) const FOLLOWED: usize = if cfg!(target_os = "macos") { 32 } else { 40 };

/// How many bytes one file of rules holds at most: 4 MiB.
pub(crate) const MOST: usize = 4_194_304;

/// Returns cargo's folder for the files of this crate's tests, which
/// stands under the build's own folder.
pub(crate) fn room() -> &'static Path {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
}

/// Returns a repository named `name`, with a home beside it, that holds
/// `files`, none recorded, and whose own files ignore nothing.
pub(crate) fn holding(name: &str, files: &Prepared) -> Folder {
    let folder = Folder::fresh(room(), name);
    repository(folder.home(), folder.path());
    add(folder.home(), files, folder.path());
    folder
}

/// Returns a repository named `name`, with a home beside it, that holds
/// `main.py`, not recorded.
pub(crate) fn of_one_file(name: &str) -> Folder {
    holding(name, &Prepared::new().file("main.py", "main = 1\n"))
}

/// Returns a repository named `name` whose own folder stands apart from
/// its working tree, in the folder `own` of its home, and which holds
/// `files`, none recorded.
pub(crate) fn apart(name: &str, files: &Prepared) -> Folder {
    let folder = Folder::fresh(room(), name);
    let own = folder.home().join("own");
    let made = ["init", "--quiet", "--separate-git-dir"].map(OsStr::new);
    let words = [&made[..], &[own.as_os_str()]].concat();
    let _ = git(folder.home(), folder.path(), &words);
    add(folder.home(), files, folder.path());
    folder
}

/// Returns how the folder `folder` is answered where it is asked as a
/// repository: as it is, or how it is refused.
pub(crate) fn asked(folder: &Path) -> Result<(), TreeError> {
    Repository::open(folder).map(|_| ())
}

/// Returns the repository at `folder`, opened.
pub(crate) fn opened(folder: &Folder) -> Result<Repository, TreeError> {
    Repository::open(folder.path())
}

/// Returns the working tree of the repository at `folder`.
pub(crate) fn working(folder: &Folder) -> Result<GitTree, TreeError> {
    opened(folder)?.working_tree()
}

/// Holds a folder at a mode that refuses its owner, such as `000`, at
/// which no user but the system's own lists or enters it, and gives it a
/// mode of its owner back when the value is dropped, so that the folder
/// can be removed whatever the test came to.
pub(crate) struct Locked<'folder>(&'folder Path);

impl<'folder> Locked<'folder> {
    /// Returns `folder`, set to the mode `mode`.
    pub(crate) fn at(folder: &'folder Path, mode: u32) -> std::io::Result<Self> {
        std::fs::set_permissions(folder, Permissions::from_mode(mode))?;
        Ok(Self(folder))
    }
}

impl Drop for Locked<'_> {
    fn drop(&mut self) {
        // A mode that cannot be given back leaves the folder for the next
        // run to fail on, by name.
        let _ = std::fs::set_permissions(self.0, Permissions::from_mode(0o755));
    }
}

/// Moves what stands at `top` to the end of a chain of folders under
/// `room`, each named with 250 letters and standing in the one before,
/// until the path that the system would resolve passes its limit; returns
/// the short path by which it is then reached, through a link `j` in each
/// folder of the chain, which leads to the next. The process's own folder
/// is not moved.
pub(crate) fn past_the_limit(room: &Path, top: &Path) -> std::io::Result<PathBuf> {
    let letters = "b".repeat(250);
    let mut resolved = std::fs::canonicalize(room)?.as_os_str().len();
    let mut reached = room.to_path_buf();
    while resolved <= LIMIT {
        std::fs::create_dir(reached.join(&letters))?;
        symlink(&letters, reached.join("j"))?;
        reached.push("j");
        resolved += letters.len() + 1;
    }
    let moved = reached.join("r");
    std::fs::rename(top, &moved)?;
    Ok(moved)
}

/// Returns the path that `short`, a path that [`past_the_limit`] gave or
/// one that ends in it, stands for: each link `j` written as the folder
/// of 250 letters that it leads into, so that the system is asked the
/// way's whole path, as a judgment of a way asks it.
pub(crate) fn spelled(short: &Path) -> PathBuf {
    let letters = "b".repeat(250);
    let written = |name: &OsStr| {
        if name == "j" {
            OsStr::new(&letters).to_owned()
        } else {
            name.to_owned()
        }
    };
    short.iter().map(written).collect()
}
