// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file written whole: to a file of its own beside it, in the folder
//! opened, then renamed over it there, so that a reader finds the old
//! whole or the new whole. No `fsync`: a file that a crash cut short fails
//! its seal, and is read as nothing. The folders that it makes are the
//! user's alone, and the cache's folder, where a run makes it, holds the
//! tag that marks it as a cache.

use std::fs::{self, DirBuilder};
use std::io::{ErrorKind, Write as _};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::SystemTime;

use super::folder::{TAG, TAGGED};
use super::opened::{Found, Opened};
use super::prune::DAY;

/// The number of the next file written in this process, which, with the
/// process's own, names the file that is renamed into place.
static NEXT: AtomicUsize = AtomicUsize::new(0);

impl Opened {
    /// Writes `bytes` whole as the file `name` in this folder.
    ///
    /// # Errors
    ///
    /// Why it was not written, naming the file, where it could not be
    /// written or renamed into place; nothing of it is left behind.
    pub(super) fn whole(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
        let said = |error: std::io::Error| format!("{}: {error}", self.path.join(name).display());
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let beside = format!("{name}.{}.{number}.new", std::process::id());
        let written = self.made_new(&beside).and_then(|mut file| {
            file.write_all(bytes)?;
            self.renamed(&beside, name)
        });
        if written.is_err() {
            self.removed(&beside);
        }
        written.map_err(said)
    }

    /// Returns the folder `name` in this folder, made where nothing stands
    /// there, only the user's.
    ///
    /// # Errors
    ///
    /// Why it was not made or opened, naming it, where it could not be
    /// made, or what stands there is not a folder of the user's own.
    pub(super) fn made_below(&self, name: &str) -> Result<Self, String> {
        let place = self.path.join(name);
        if matches!(self.below(name), Found::Absent) {
            match self.folder_made(name) {
                Ok(()) => {}
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => return Err(format!("{}: {error}", place.display())),
            }
        }
        match self.below(name) {
            Found::Opened(opened) => Ok(opened),
            Found::Absent | Found::Refused => Err(format!(
                "{}: not a folder of the user's own",
                place.display()
            )),
        }
    }

    /// Sets the time of the file `name` in this folder to `begun` where it
    /// is older than a day, so that a file that runs read and never
    /// rewrite is not pruned.
    pub(super) fn refreshed(&self, name: &str, begun: SystemTime) {
        if let Some(file) = self.writable(name) {
            let old = file
                .metadata()
                .and_then(|metadata| metadata.modified())
                .is_ok_and(|modified| modified + DAY < begun);
            if old {
                let _ = file.set_modified(begun);
            }
        }
    }

    /// Returns a file made new as `name` in this folder, to write.
    #[cfg(unix)]
    fn made_new(&self, name: &str) -> std::io::Result<fs::File> {
        self.handle.made_new(name, 0o666)
    }

    /// Returns a file made new as `name` in this folder, to write.
    #[cfg(not(unix))]
    fn made_new(&self, name: &str) -> std::io::Result<fs::File> {
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(self.path.join(name))
    }

    /// Renames `from` over `to`, both in this folder.
    fn renamed(&self, from: &str, to: &str) -> std::io::Result<()> {
        #[cfg(unix)]
        return self.handle.renamed(from, to);
        #[cfg(not(unix))]
        return fs::rename(self.path.join(from), self.path.join(to));
    }

    /// Sets the time of the file `name` in this folder to `begun`, so that
    /// it stands as read by the run that began then.
    pub(super) fn touched(&self, name: &str, begun: SystemTime) {
        if let Some(file) = self.writable(name) {
            let _ = file.set_modified(begun);
        }
    }

    /// Removes the file `name` from this folder, where it can.
    pub(super) fn removed(&self, name: &str) {
        #[cfg(unix)]
        let _ = self.handle.removed(name);
        #[cfg(not(unix))]
        let _ = fs::remove_file(self.path.join(name));
    }

    /// Makes the folder `name` in this folder, only the user's.
    fn folder_made(&self, name: &str) -> std::io::Result<()> {
        #[cfg(unix)]
        return self.handle.folder_made(name, 0o700);
        #[cfg(not(unix))]
        return builder().create(self.path.join(name));
    }
}

/// Returns the cache's folder `root`, opened: made where it does not
/// stand, with the folders above it, holding the tag that marks it as a
/// cache where this run made it: a folder that stands already is the
/// user's, and is not marked.
///
/// # Errors
///
/// Why it was not made or opened, naming the folder, and where it is not
/// the user's own.
pub(super) fn made(root: &Path) -> Result<Opened, String> {
    let said = |error: std::io::Error| format!("{}: {error}", root.display());
    let mut tag = false;
    if fs::symlink_metadata(root).is_err() {
        if let Some(above) = root.parent() {
            DirBuilder::new()
                .recursive(true)
                .create(above)
                .map_err(said)?;
        }
        match builder().create(root) {
            Ok(()) => tag = true,
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(said(error)),
        }
    }
    let Found::Opened(opened) = Opened::root(root) else {
        return Err(format!("{}: not the user's own", root.display()));
    };
    if tag {
        opened.whole(TAG, TAGGED.as_bytes())?;
    }
    Ok(opened)
}

/// Returns what makes a folder that only the user may read or write.
fn builder() -> DirBuilder {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        let mut builder = DirBuilder::new();
        builder.mode(0o700);
        builder
    }
    #[cfg(not(unix))]
    {
        DirBuilder::new()
    }
}
