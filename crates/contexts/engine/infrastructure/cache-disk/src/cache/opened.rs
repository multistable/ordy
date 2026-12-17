// SPDX-License-Identifier: MIT OR Apache-2.0
//! A folder of the cache opened once, and held to be the user's own by its
//! handle; and a file in it opened relative to that handle, with care:
//! without waiting, through no link, held to be a regular file by its own
//! handle, and read up to its length and a bound, so that a pipe, a device
//! or a link that stands where a file of the cache should is read as
//! nothing, and no file is read past what the cache writes.
//!
//! On Unix, each folder below the cache's own is opened through no link,
//! and each check and each file is asked of the handle that was opened, so
//! that no path of the cache is looked up twice: a folder put in the place
//! of one already opened is never read or written. A system other than
//! Unix looks each file up by its path.

use std::fs::File;
use std::io::Read as _;
use std::path::{Path, PathBuf};

/// Says what stands where a folder of the cache is asked.
#[derive(Debug)]
pub(super) enum Found {
    /// A folder that is the user's own, opened.
    Opened(Opened),
    /// Nothing: the run that writes makes it.
    Absent,
    /// Something that is not used: a link, a file, a folder that is not the
    /// user's own, or one that cannot be opened.
    Refused,
}

/// Holds a folder of the cache, opened: its handle, on Unix, and its path,
/// which names it in what a write says.
#[derive(Debug)]
pub(super) struct Opened {
    /// The folder's handle.
    #[cfg(unix)]
    pub(super) handle: handles::Folder,
    /// The folder's path.
    pub(super) path: PathBuf,
}

impl Opened {
    /// Returns what stands at `root`, the cache's own folder, links
    /// followed, as a user may name a folder through a link of theirs.
    pub(super) fn root(root: &Path) -> Found {
        #[cfg(unix)]
        let opened = handles::Folder::at(root).map(|handle| Self {
            handle,
            path: root.to_path_buf(),
        });
        #[cfg(not(unix))]
        let opened = std::fs::metadata(root).map(|_| Self {
            path: root.to_path_buf(),
        });
        found(opened)
    }

    /// Returns what stands at `name` in this folder, through no link.
    pub(super) fn below(&self, name: &str) -> Found {
        #[cfg(unix)]
        let opened = self.handle.below(name).map(|handle| Self {
            handle,
            path: self.path.join(name),
        });
        #[cfg(not(unix))]
        let opened = std::fs::symlink_metadata(self.path.join(name)).and_then(|metadata| {
            if metadata.file_type().is_symlink() {
                Err(std::io::Error::other("a link"))
            } else {
                Ok(Self {
                    path: self.path.join(name),
                })
            }
        });
        found(opened)
    }

    /// Returns the bytes of the regular file `name` in this folder, where
    /// it holds at most `most` bytes: none where it is no regular file,
    /// holds more, or cannot be read.
    pub(super) fn bounded(&self, name: &str, most: u64) -> Option<Vec<u8>> {
        #[cfg(unix)]
        let file = self.file(name, handles::Access::Read)?;
        #[cfg(not(unix))]
        let file = regular(
            std::fs::OpenOptions::new().read(true),
            &self.path.join(name),
        )?;
        let length = file.metadata().ok()?.len();
        if length > most {
            return None;
        }
        let mut bytes = Vec::with_capacity(usize::try_from(length).ok()?);
        file.take(length).read_to_end(&mut bytes).ok()?;
        Some(bytes)
    }

    /// Returns whether this folder holds the regular file `name`, opened
    /// as [`Opened::bounded`] opens it and not read.
    pub(super) fn holds(&self, name: &str) -> bool {
        #[cfg(unix)]
        return self.file(name, handles::Access::Read).is_some();
        #[cfg(not(unix))]
        return regular(
            std::fs::OpenOptions::new().read(true),
            &self.path.join(name),
        )
        .is_some();
    }

    /// Returns the regular file `name` in this folder opened to write: none
    /// where it is no regular file or cannot be opened.
    pub(super) fn writable(&self, name: &str) -> Option<File> {
        #[cfg(unix)]
        return self.file(name, handles::Access::Write);
        #[cfg(not(unix))]
        return regular(
            std::fs::OpenOptions::new().write(true),
            &self.path.join(name),
        );
    }

    /// Returns the regular file `name` in this folder, opened for `access`
    /// relative to its handle, without waiting for a pipe's other end and
    /// through no link: none where it is no regular file or cannot be
    /// opened.
    #[cfg(unix)]
    fn file(&self, name: &str, access: handles::Access) -> Option<File> {
        let file = self.handle.file(name, access).ok()?;
        file.metadata().ok()?.is_file().then_some(file)
    }
}

/// Returns the regular file at `place` opened with `options`: none where
/// it is no regular file or cannot be opened.
#[cfg(not(unix))]
fn regular(options: &std::fs::OpenOptions, place: &Path) -> Option<File> {
    let file = options.open(place).ok()?;
    file.metadata().ok()?.is_file().then_some(file)
}

/// Returns what `opened` found: the folder, where it is one that the user
/// owns and that neither the group nor others may write; nothing, where
/// nothing stands there; else refused.
fn found(opened: std::io::Result<Opened>) -> Found {
    match opened {
        Ok(opened) if own(&opened) => Found::Opened(opened),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Found::Absent,
        Ok(_) | Err(_) => Found::Refused,
    }
}

/// Returns whether the folder `opened` is the user's own, as its handle
/// says: a folder that this process's user owns and that neither the group
/// nor others may write.
#[cfg(unix)]
fn own(opened: &Opened) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    opened.handle.metadata().is_ok_and(|metadata| {
        metadata.is_dir()
            && metadata.uid() == handles::effective_user()
            && metadata.mode() & 0o022 == 0
    })
}

/// Returns whether `opened` is a folder: a system other than Unix guards a
/// user's folders by its own rules.
#[cfg(not(unix))]
fn own(opened: &Opened) -> bool {
    std::fs::metadata(&opened.path).is_ok_and(|metadata| metadata.is_dir())
}
