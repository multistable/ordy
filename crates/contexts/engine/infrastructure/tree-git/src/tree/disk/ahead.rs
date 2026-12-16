// SPDX-License-Identifier: MIT OR Apache-2.0
//! The look ahead of a listing: the folders that hold the index's paths,
//! each looked at and read, and the index's files, each looked at, on the
//! tree's threads, before the listing asks for them.
//!
//! The listing itself stays one request on one thread: it decides every
//! path in its order as it does with no look ahead, and takes from the
//! look ahead only what it would otherwise ask of the disk at that point,
//! a folder's read or the look at a path, so that no answer depends on
//! which thread read what, or on whether one did.
//!
//! The folders go first, from the top down a level at a time: each folder
//! of a level is looked at, save the top and one that a folder taken from
//! a memory lists, and read, save one that the tree has read or taken from
//! a memory, each on one of the threads, which keeps what it saw as its
//! own; a level's are merged, by path, once it is done. The next level is
//! each name that a folder's read or memory says is a folder and whose
//! path folds to a folder that the index holds paths beneath and not to a
//! nested repository that it holds, as the listing enters none; no folder
//! is read, and no read that the tree holds from an earlier request is gone
//! down through, save where this listing's look saw a folder there, or did
//! not look, as at the top and where a memory says that a folder stands
//! there. Then, as the listing goes through the index's paths in their
//! order, the files of each [`AT_ONCE`] of them are looked at on the
//! threads, each only where the look ahead read its folder in this listing
//! and that read lists its name by exactly its bytes, and each look is
//! handed to the listing with its path, which takes it where it finds the
//! path by those bytes. So the system is handed a part of a path only
//! after the folder above it listed a name of exactly those bytes, as
//! `disk.rs` says of the listing.
//!
//! Where a memory of the tree's folders was given and holds every folder
//! that the index holds paths beneath, the look ahead starts no threads
//! and asks the system nothing, as [`Disk::left_ahead`] says, decided
//! before any thread starts: the listing then runs as on one thread.
//!
//! A look is kept as a [`Sight`], what the listing reads of it, and is
//! given up once the listing takes it, save the look at a folder, which
//! the walk of the untracked paths takes again. So the look ahead holds a
//! look at each folder of the index and at the files of [`AT_ONCE`] paths
//! at most, besides the folders' reads, which the tree keeps in any case:
//! it reads no folder that the listing of the index's paths does not read,
//! save one that only another spelling of a name leads to, and looks at no
//! path that the listing does not. What the listing does not take is
//! dropped when it ends, so that the folders that the tree holds after a
//! listing, and the memory that it keeps of them, are those of a listing
//! with no look ahead.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use ports::{TreeError, TreePath};
use rayon::ThreadPool;
use rayon::iter::{IntoParallelRefIterator as _, ParallelIterator as _};

use super::{Disk, Listed, What, split};
use crate::tree::fold::Fold;
use crate::tree::walk::joined;

mod sight;
#[cfg(test)]
mod tests;

use sight::{Asked, Glance, System, read_after, seen};
pub(in crate::tree) use sight::{Sight, Sighting};

/// How many of the index's paths have their files looked at ahead at
/// once: enough that the threads are kept busy, few enough that the looks
/// held stay small beside what a listing holds.
pub(in crate::tree) const AT_ONCE: usize = 4096;

/// Says whether a listing looks at a path again after this look, so that
/// the look ahead keeps what it saw there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::tree) enum Again {
    /// It does not: what the look ahead saw is given up once taken.
    Not,
    /// The walk of the untracked paths looks again at a folder that a
    /// path of the index passes.
    InTheWalk,
}

/// Holds what the look ahead of a listing read and looked at until the
/// listing takes it or ends.
#[derive(Default)]
pub(in crate::tree) struct Ahead {
    /// What it holds of each folder, by the folder's path, until the
    /// listing has taken all of it.
    folders: BTreeMap<Vec<u8>, Kept>,
    /// The look at the file of the index's path that the listing finds
    /// now, which it takes where it finds the path by its exact bytes.
    pub(super) file: Option<Sighting>,
}

/// Holds what the look ahead keeps of one folder, small beside what the
/// tree keeps of it in any case.
struct Kept {
    /// Its read, where the look ahead read it in this listing.
    read: Read,
    /// The look at it: none where the look ahead did not look, or the
    /// listing has taken it.
    look: Option<Glance>,
}

/// Says what the look ahead holds of a folder's read.
enum Read {
    /// It did not read the folder in this listing: the tree held a read of
    /// it, or its look saw no folder there.
    Unread,
    /// Its read, or why it could not be read, which `Disk::listing` takes
    /// once.
    Held(Box<Result<Listed, TreeError>>),
    /// Its read, which the listing has taken and holds as its own.
    Taken,
}

impl Ahead {
    /// Returns the read of the folder whose path is `folder` that the look
    /// ahead made, once: none where it made none.
    pub(super) fn take_read(&mut self, folder: &[u8]) -> Option<Result<Listed, TreeError>> {
        let kept = self.folders.get_mut(folder)?;
        match std::mem::replace(&mut kept.read, Read::Taken) {
            Read::Held(read) => Some(*read),
            Read::Unread => {
                kept.read = Read::Unread;
                None
            }
            Read::Taken => None,
        }
    }

    /// Returns the look at the folder whose path is `folder` that the look
    /// ahead made, given up unless the listing looks there again, as
    /// `again` says: none where it made none.
    fn take_look(&mut self, folder: &[u8], again: Again) -> Option<Sighting> {
        let kept = self.folders.get_mut(folder)?;
        let glance = match again {
            Again::Not => kept.look.take()?,
            Again::InTheWalk => kept.look.clone()?,
        };
        Some(glance.sighting())
    }
}

/// Is a folder that the look ahead is at.
struct At {
    /// Its path from the top, by the bytes under which the folders list
    /// its parts, the top's own under no bytes.
    path: Vec<u8>,
    /// What its path folds to.
    key: Vec<u8>,
    /// Where it stands.
    place: PathBuf,
    /// Whether the listing looks at it as it passes it.
    passed: Passed,
}

/// Says whether the listing looks at a folder as it passes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Passed {
    /// It does, as at each folder that a folder that it read lists.
    Looked,
    /// It does not, as at the top, and at a folder that a folder taken
    /// from a memory lists, which the memory says is one.
    Unlooked,
}

/// Says how the tree came to hold what a folder lists, and so whether the
/// listing looks at what stands at its names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Held {
    /// By reading it, in this listing or an earlier request: the listing
    /// looks at its names.
    Read,
    /// By taking it from a memory, which says what stands at each name:
    /// the listing looks at none.
    Remembered,
}

/// What a folder of a level gave: the look at it, where the look ahead
/// looked; and its read, where the look ahead read it, or why it could not
/// be read, none where the tree held it already or no folder stands there.
type Gave = (Option<Sighting>, Option<Result<Listed, TreeError>>);

/// Decides where the look ahead goes, by the names of a repository that
/// folds them as `fold` says, whose index holds paths beneath the folders
/// `tracked` and holds the nested repositories `pinned`, each by what its
/// path folds to.
struct Reach<'disk> {
    /// Which spellings of a name the repository holds to be one.
    fold: Fold,
    /// The folders that the index holds paths beneath, by what each folds
    /// to.
    tracked: &'disk BTreeSet<Vec<u8>>,
    /// The paths that the index holds as nested repositories, by what each
    /// folds to, which the listing never enters, whatever stands beneath.
    pinned: &'disk BTreeSet<Vec<u8>>,
}

impl Reach<'_> {
    /// Returns the folders that the look ahead goes down into, of `names`,
    /// those that the folder `folder` lists, each with what stands there
    /// as its read or its memory says, the tree having come to hold them as
    /// `held` says: each name at which a folder stands and whose path folds
    /// to a folder that the index holds paths beneath and to no nested
    /// repository that it holds, save a repository's own folder and a name
    /// that the system cannot be handed; each looked at where the folder
    /// was read.
    fn below(&self, folder: &At, names: &BTreeMap<Vec<u8>, What>, held: Held) -> Vec<At> {
        let mut below = Vec::new();
        for (name, what) in names {
            if *what != What::Folder || self.fold.own(name) {
                continue;
            }
            let key = joined(&folder.key, &self.fold.key(name));
            if !self.tracked.contains(&key) || self.pinned.contains(&key) {
                continue;
            }
            let Ok(on_disk) = gix::path::from_byte_slice(name) else {
                continue;
            };
            let passed = match held {
                Held::Read => Passed::Looked,
                Held::Remembered => Passed::Unlooked,
            };
            below.push(At {
                path: joined(&folder.path, name),
                key,
                place: folder.place.join(on_disk),
                passed,
            });
        }
        below
    }
}

impl Disk {
    /// Fills the look ahead of the listing in hand with the folders that
    /// hold the index's paths, each looked at and read on the threads that
    /// `start` gives, which wait on nothing of the tree's, and what they
    /// gave kept on this thread, the listing's own; and returns those
    /// threads. Where the memory of the tree's folders leaves the look
    /// ahead nothing to read, as [`Disk::left_ahead`] says, `start` is not
    /// called, nothing is asked of the system, and none is returned.
    pub(in crate::tree) fn look_ahead<'pool>(
        &mut self,
        start: impl FnOnce() -> Option<&'pool ThreadPool>,
    ) -> Option<&'pool ThreadPool> {
        self.look_ahead_by(start, &System)
    }

    /// Fills the look ahead as [`Disk::look_ahead`] does, each look and
    /// each read asked of `asked`.
    fn look_ahead_by<'pool>(
        &mut self,
        start: impl FnOnce() -> Option<&'pool ThreadPool>,
        asked: &dyn Asked,
    ) -> Option<&'pool ThreadPool> {
        if !self.left_ahead() {
            return None;
        }
        let pool = start()?;
        let mut ahead = Ahead::default();
        let mut level = vec![At {
            path: Vec::new(),
            key: Vec::new(),
            place: self.top.clone(),
            passed: Passed::Unlooked,
        }];
        while !level.is_empty() {
            level = self.level(pool, asked, level, &mut ahead);
        }
        self.ahead = ahead;
        Some(pool)
    }

    /// Returns whether the memory of the tree's folders leaves the look
    /// ahead a folder to read and files to look at beneath it: where no
    /// memory was given, or where a folder that the index holds paths
    /// beneath, by what its path folds to, was not taken from it. The top,
    /// which every listing reads anew for its `.git`, is no reason to start
    /// threads; so a listing that the memory covers runs as it does on one
    /// thread.
    pub(in crate::tree) fn left_ahead(&self) -> bool {
        if self.kept.is_none() {
            return true;
        }
        // The index's folders are held by what their paths fold to, and the
        // folders taken from the memory by their paths on disk.
        let remembered: BTreeSet<Cow<'_, [u8]>> = self
            .listed
            .iter()
            .filter(|(_, kept)| kept.recalled)
            .map(|(path, _)| self.fold.path_key(path))
            .collect();
        self.tracked
            .iter()
            .any(|folder| !remembered.contains(folder.as_slice()))
    }

    /// Returns the look at what stands at each of `paths`, the index's
    /// paths as the listing makes them, in their order, each made on one
    /// of the threads of `pool` where [`Disk::handed`] admits it, and none
    /// for a path that no tree holds, which the listing refuses before it
    /// looks, or where `handed` does not admit it.
    pub(in crate::tree) fn look_at_files(
        &self,
        pool: &ThreadPool,
        paths: &[Result<TreePath, TreeError>],
    ) -> Vec<Option<Sighting>> {
        self.look_at_files_by(pool, paths, &System)
    }

    /// Returns the look at each of `paths` as [`Disk::look_at_files`]
    /// does, each asked of `asked`.
    fn look_at_files_by(
        &self,
        pool: &ThreadPool,
        paths: &[Result<TreePath, TreeError>],
        asked: &dyn Asked,
    ) -> Vec<Option<Sighting>> {
        pool.install(|| {
            paths
                .par_iter()
                .map(|path| {
                    let path = path.as_ref().ok()?;
                    Some(asked.look(&self.handed(path)?, path.as_bytes()))
                })
                .collect()
        })
    }

    /// Returns where the file at `path`, a path of the index, stands, as
    /// the look ahead hands it to the system: where the look ahead read
    /// the folder above it in this listing, which it reached by names of
    /// exactly their bytes, each a folder by its look or by a memory, and
    /// that read lists the file's name by exactly its bytes; none
    /// otherwise, as where a link or another spelling stands on the way, so
    /// that nothing is handed to the system that the listing would not
    /// hand it.
    fn handed(&self, path: &TreePath) -> Option<PathBuf> {
        let path = path.as_bytes();
        let (folder, name) = split(path);
        let names = match &self.ahead.folders.get(folder)?.read {
            Read::Held(read) => &read.as_ref().as_ref().ok()?.names,
            Read::Taken => &self.listed.get(folder)?.names,
            Read::Unread => return None,
        };
        if !names.contains_key(name) {
            return None;
        }
        Some(self.top.join(gix::path::from_byte_slice(path).ok()?))
    }

    /// Returns what stands at `place`, whose path is `path`, the last part
    /// of the path `asked` that the request in hand finds: the look that
    /// the look ahead made at `asked`, where the two are one; else as
    /// [`Disk::looked_at`] gives it.
    ///
    /// # Errors
    ///
    /// As [`looked`], now or when the look ahead looked.
    pub(in crate::tree) fn last_looked_at(
        &mut self,
        place: &Path,
        path: &[u8],
        asked: &[u8],
    ) -> Sighting {
        match self.ahead.file.take() {
            Some(look) if path == asked => look,
            Some(_) | None => self.looked_at(place, path, Again::Not),
        }
    }

    /// Drops what the look ahead holds, as the listing that it served ends.
    pub(in crate::tree) fn forget_ahead(&mut self) {
        self.ahead = Ahead::default();
    }

    /// Returns what stands at `place`, whose path is `path`, as the look
    /// ahead of the listing in hand saw it, where it looked there, given
    /// up unless the listing looks there again, as `again` says; else what
    /// the system says of it now, as [`looked`] gives it.
    ///
    /// # Errors
    ///
    /// As [`looked`], now or when the look ahead looked.
    pub(in crate::tree) fn looked_at(
        &mut self,
        place: &Path,
        path: &[u8],
        again: Again,
    ) -> Sighting {
        self.ahead
            .take_look(path, again)
            .unwrap_or_else(|| seen(place, path))
    }

    /// Looks at and reads each folder of `level`, each on one of the
    /// threads of `pool`, keeps what each gave in `ahead`, and returns the
    /// next level.
    fn level(
        &self,
        pool: &ThreadPool,
        asked: &dyn Asked,
        level: Vec<At>,
        ahead: &mut Ahead,
    ) -> Vec<At> {
        let gave: Vec<Gave> = pool.install(|| {
            level
                .par_iter()
                .map(|folder| self.gave(asked, folder))
                .collect()
        });
        let reach = Reach {
            fold: self.fold,
            tracked: &self.tracked,
            pinned: &self.pinned,
        };
        let mut below = Vec::new();
        for (folder, (look, read)) in level.into_iter().zip(gave) {
            let held = match &read {
                Some(Ok(read)) => Some((&read.names, Held::Read)),
                Some(Err(_)) => None,
                // A read that the tree holds from an earlier request is gone
                // down through only where this listing's look saw a folder
                // there, as the listing passes it.
                None if !read_after(look.as_ref()) => None,
                None => self.listed.get(&folder.path).map(|kept| {
                    let by = if kept.recalled {
                        Held::Remembered
                    } else {
                        Held::Read
                    };
                    (&kept.names, by)
                }),
            };
            if let Some((names, by)) = held {
                below.extend(reach.below(&folder, names, by));
            }
            if look.is_some() || read.is_some() {
                let kept = Kept {
                    read: read.map_or(Read::Unread, |read| Read::Held(Box::new(read))),
                    look: look.map(Glance::of),
                };
                ahead.folders.insert(folder.path, kept);
            }
        }
        below
    }

    /// Returns what the folder `folder` gave: the look at it, where the
    /// listing looks at it; and its read, where a folder stands there and
    /// the tree holds no read of it.
    fn gave(&self, asked: &dyn Asked, folder: &At) -> Gave {
        let look = match folder.passed {
            Passed::Looked => Some(asked.look(&folder.place, &folder.path)),
            Passed::Unlooked => None,
        };
        let read = (read_after(look.as_ref()) && !self.listed.contains_key(&folder.path))
            .then(|| asked.read(&self.top, self.own.as_deref(), &folder.path, &folder.place));
        (look, read)
    }
}
