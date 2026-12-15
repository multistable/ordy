// SPDX-License-Identifier: MIT OR Apache-2.0
//! A folder held by its handle, and the calls relative to it.

use std::fs::{File, Metadata};
use std::io;
use std::path::Path;

use rustix::fs::{AtFlags, CWD, Mode, OFlags};

/// Says what a file is opened for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// To read.
    Read,
    /// To write, from its start, with nothing cut.
    Write,
}

impl Access {
    /// Returns the flags that open a file for this.
    const fn flags(self) -> OFlags {
        match self {
            Self::Read => OFlags::RDONLY,
            Self::Write => OFlags::WRONLY,
        }
    }
}

/// Is a folder held by its handle, closed when this process runs another
/// program.
#[derive(Debug)]
pub struct Folder(File);

impl Folder {
    /// Returns the folder at `path`, links followed, as a caller may name a
    /// folder through a link of theirs.
    ///
    /// # Errors
    ///
    /// The system's refusal, where nothing stands there, it is no folder,
    /// or it cannot be opened.
    pub fn at(path: &Path) -> io::Result<Self> {
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
        rustix::fs::openat(CWD, path, flags, Mode::empty())
            .map(|handle| Self(File::from(handle)))
            .map_err(io::Error::from)
    }

    /// Returns the folder `name` in this one, through no link.
    ///
    /// # Errors
    ///
    /// The system's refusal, where nothing stands there, a link does, it is
    /// no folder, or it cannot be opened.
    pub fn below(&self, name: &str) -> io::Result<Self> {
        let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW;
        self.opened(name, flags, Mode::empty()).map(Self)
    }

    /// Returns what stands at `name` in this folder, opened for `access`
    /// through no link and without waiting for a pipe's other end: a file,
    /// or a folder, a pipe or a device, which its handle tells.
    ///
    /// # Errors
    ///
    /// The system's refusal, where nothing stands there, a link does, or it
    /// cannot be opened so.
    pub fn file(&self, name: &str, access: Access) -> io::Result<File> {
        let flags = access.flags() | OFlags::NONBLOCK | OFlags::NOFOLLOW;
        self.opened(name, flags, Mode::empty())
    }

    /// Returns a file made new as `name` in this folder, to write, with the
    /// nine bits of permission of `mode` as the process's mask lets them.
    ///
    /// # Errors
    ///
    /// The system's refusal, where anything stands there, a link among
    /// them, or it cannot be made.
    pub fn made_new(&self, name: &str, mode: u32) -> io::Result<File> {
        let flags = OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW;
        self.opened(name, flags, permissions(mode))
    }

    /// Makes the folder `name` in this folder, with the nine bits of
    /// permission of `mode` as the process's mask lets them.
    ///
    /// # Errors
    ///
    /// The system's refusal, where anything stands there or it cannot be
    /// made.
    pub fn folder_made(&self, name: &str, mode: u32) -> io::Result<()> {
        rustix::fs::mkdirat(&self.0, name, permissions(mode)).map_err(io::Error::from)
    }

    /// Renames `from` over `to`, both in this folder.
    ///
    /// # Errors
    ///
    /// The system's refusal.
    pub fn renamed(&self, from: &str, to: &str) -> io::Result<()> {
        rustix::fs::renameat(&self.0, from, &self.0, to).map_err(io::Error::from)
    }

    /// Removes the file `name` from this folder.
    ///
    /// # Errors
    ///
    /// The system's refusal.
    pub fn removed(&self, name: &str) -> io::Result<()> {
        rustix::fs::unlinkat(&self.0, name, AtFlags::empty()).map_err(io::Error::from)
    }

    /// Returns what the system says of this folder, by its handle.
    ///
    /// # Errors
    ///
    /// The system's refusal.
    pub fn metadata(&self) -> io::Result<Metadata> {
        self.0.metadata()
    }

    /// Returns what stands at `path` beneath this folder, opened to read
    /// without waiting for a pipe's other end, where the system itself
    /// holds that no part of the path is a link: on Linux by `openat2` with
    /// `RESOLVE_NO_SYMLINKS` and `RESOLVE_BENEATH`, which keeps it beneath
    /// the folder too, and on macOS by `O_NOFOLLOW_ANY`, which is asked only
    /// of a path with no `..` among its parts, and only of a kernel that
    /// holds the flag, as `release.rs` says: an older one ignores a flag
    /// that it does not know, and would follow the link. The handle tells
    /// what was opened.
    ///
    /// # Errors
    ///
    /// The system's refusal, where a part is a link, nothing stands there,
    /// or it cannot be opened; [`io::ErrorKind::Unsupported`] on any other
    /// system, on a Mac whose kernel does not hold the flag, and where
    /// `path` holds a part `..`.
    pub fn beneath(&self, path: &Path) -> io::Result<File> {
        if path
            .components()
            .any(|part| part == std::path::Component::ParentDir)
        {
            return Err(io::Error::from(io::ErrorKind::Unsupported));
        }
        self.unlinked(path)
    }

    /// Opens `path` as [`Folder::beneath`] says, on Linux.
    #[cfg(any(target_os = "linux", target_os = "android"))]
    fn unlinked(&self, path: &Path) -> io::Result<File> {
        use rustix::fs::ResolveFlags;
        let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC;
        let resolve = ResolveFlags::NO_SYMLINKS | ResolveFlags::BENEATH;
        rustix::fs::openat2(&self.0, path, flags, Mode::empty(), resolve)
            .map(File::from)
            .map_err(io::Error::from)
    }

    /// Opens `path` as [`Folder::beneath`] says, on macOS.
    #[cfg(target_vendor = "apple")]
    fn unlinked(&self, path: &Path) -> io::Result<File> {
        if !super::release::holds_no_follow_any() {
            return Err(io::Error::from(io::ErrorKind::Unsupported));
        }
        let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOFOLLOW_ANY;
        self.opened(path, flags, Mode::empty())
    }

    /// Refuses `path`: no other system says that no part of a path is a
    /// link.
    #[cfg(not(any(target_os = "linux", target_os = "android", target_vendor = "apple")))]
    fn unlinked(&self, path: &Path) -> io::Result<File> {
        let _ = path;
        Err(io::Error::from(io::ErrorKind::Unsupported))
    }

    /// Returns `path` opened relative to this folder with `flags`, made
    /// with `mode` where they make it, closed when this process runs
    /// another program.
    fn opened(&self, path: impl rustix::path::Arg, flags: OFlags, mode: Mode) -> io::Result<File> {
        rustix::fs::openat(&self.0, path, flags | OFlags::CLOEXEC, mode)
            .map(File::from)
            .map_err(io::Error::from)
    }
}

/// Returns the mode that holds each of the nine bits of permission that
/// `bits` sets, for the owner, the group and others, and nothing else.
fn permissions(bits: u32) -> Mode {
    [
        (0o400, Mode::RUSR),
        (0o200, Mode::WUSR),
        (0o100, Mode::XUSR),
        (0o040, Mode::RGRP),
        (0o020, Mode::WGRP),
        (0o010, Mode::XGRP),
        (0o004, Mode::ROTH),
        (0o002, Mode::WOTH),
        (0o001, Mode::XOTH),
    ]
    .into_iter()
    .filter(|(bit, _)| bits & bit != 0)
    .fold(Mode::empty(), |all, (_, one)| all | one)
}

/// Returns the number of the user that this process runs as, by whose
/// rights it opens files.
#[must_use]
pub fn effective_user() -> u32 {
    rustix::process::geteuid().as_raw()
}
