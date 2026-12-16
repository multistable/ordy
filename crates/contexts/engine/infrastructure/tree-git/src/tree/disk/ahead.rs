// SPDX-License-Identifier: MIT OR Apache-2.0
//! The look ahead of a listing: the folders that hold the index's paths,
//! each read, and what stands at each name in one looked at, on the
//! tree's threads, before the listing asks for them.
//!
//! The listing itself stays one request on one thread: it decides every
//! path in its order as it does with no look ahead, and takes from the
//! look ahead only what it would otherwise ask of the disk at that point,
//! a folder's read or the look at a name, so that no answer depends on
//! which thread read what, or on whether one did. The look ahead goes down
//! from the top a level at a time. Each folder of a level that the tree
//! has neither read nor taken from a memory is read on one of the
//! threads, and what stands at each name of a folder read is looked at on
//! one of them, `.git` save, as the listing looks at no name of a folder
//! taken from a memory; the next level is each name at which a folder
//! stands, by that look or by the memory, whose path folds to a folder that
//! the index holds paths beneath. Each thread keeps what it read or looked
//! at as its own, and a level's are merged, by path, once the level is
//! done.
//!
//! So the look ahead reads no folder that the listing of the index's
//! paths does not read, save one that only another spelling of a name
//! leads to, and looks at no name that the listing does not, save those of
//! a folder that the index holds paths beneath and that a rule ignores.
//! What the listing does not take is dropped when it ends, so that the
//! folders that the tree holds after a listing, and the memory that it
//! keeps of them, are those of a listing with no look ahead.

use std::collections::BTreeMap;
use std::fs::Metadata;
use std::path::{Path, PathBuf};

use ports::TreeError;
use rayon::ThreadPool;
use rayon::iter::{IntoParallelRefIterator as _, ParallelIterator as _};

use super::listing::listed;
use super::{Disk, Listed, What, looked};
use crate::tree::walk::joined;

/// Holds what the look ahead of a listing read and looked at, by path,
/// until the listing takes it or ends.
#[derive(Default)]
pub(in crate::tree) struct Ahead {
    /// Each folder's read, or why it could not be read, by its path,
    /// which `Disk::listing` takes once.
    pub(super) listed: BTreeMap<Vec<u8>, Result<Listed, TreeError>>,
    /// What the system said of what stands at each name, by its path.
    looked: BTreeMap<Vec<u8>, Result<Option<Metadata>, TreeError>>,
}

/// Is a folder or a name that the look ahead is at.
struct At {
    /// Its path from the top, by the bytes under which the folders list
    /// its parts, the top's own under no bytes.
    path: Vec<u8>,
    /// What its path folds to.
    key: Vec<u8>,
    /// Where it stands.
    place: PathBuf,
}

/// What a folder of a level gave: its read, where the look ahead read it,
/// or why it could not be read; none where the tree held it already.
type Read = Option<Result<Listed, TreeError>>;

impl Disk {
    /// Fills the look ahead of the listing in hand on the threads of
    /// `pool`, which wait on nothing of the tree's.
    pub(in crate::tree) fn look_ahead(&mut self, pool: &ThreadPool) {
        let ahead = pool.install(|| self.ahead_of_the_top());
        self.ahead = ahead;
    }

    /// Drops what the look ahead holds, as the listing that it served ends.
    pub(in crate::tree) fn forget_ahead(&mut self) {
        self.ahead = Ahead::default();
    }

    /// Returns what stands at `place`, whose path is `path`, as the look
    /// ahead of the listing in hand saw it, where it looked there; else
    /// what the system says of it now, as [`looked`] gives it.
    ///
    /// # Errors
    ///
    /// As [`looked`].
    pub(in crate::tree) fn looked_at(
        &self,
        place: &Path,
        path: &[u8],
    ) -> Result<Option<Metadata>, TreeError> {
        match self.ahead.looked.get(path) {
            Some(seen) => seen.clone(),
            None => looked(place, path),
        }
    }

    /// Returns the look ahead from the top down, a level at a time.
    fn ahead_of_the_top(&self) -> Ahead {
        let mut ahead = Ahead::default();
        let mut level = vec![At {
            path: Vec::new(),
            key: Vec::new(),
            place: self.top.clone(),
        }];
        while !level.is_empty() {
            level = self.level(level, &mut ahead);
        }
        ahead
    }

    /// Reads each folder of `level` and looks at what stands at each name
    /// of a folder read, each on one of the threads, keeps what each gave
    /// in `ahead`, and returns the next level.
    fn level(&self, level: Vec<At>, ahead: &mut Ahead) -> Vec<At> {
        let read: Vec<Read> = level
            .par_iter()
            .map(|folder| {
                (!self.listed.contains_key(&folder.path))
                    .then(|| listed(&self.top, self.own.as_deref(), &folder.path, &folder.place))
            })
            .collect();
        let mut names = Vec::new();
        let mut below = Vec::new();
        for (folder, read) in level.iter().zip(&read) {
            let (held, recalled) = match read {
                Some(Ok(read)) => (&read.names, false),
                Some(Err(_)) => continue,
                None => match self.listed.get(&folder.path) {
                    Some(kept) => (&kept.names, kept.recalled),
                    None => continue,
                },
            };
            for (name, what) in held {
                let Some(at) = self.at(folder, name) else {
                    continue;
                };
                if !recalled {
                    names.push(at);
                } else if *what == What::Folder && self.tracked.contains(&at.key) {
                    below.push(at);
                }
            }
        }
        let seen: Vec<Result<Option<Metadata>, TreeError>> = names
            .par_iter()
            .map(|name| looked(&name.place, &name.path))
            .collect();
        for (At { path, key, place }, seen) in names.into_iter().zip(seen) {
            let folder = matches!(&seen, Ok(Some(metadata)) if metadata.is_dir());
            if folder && self.tracked.contains(&key) {
                let path = path.clone();
                below.push(At { path, key, place });
            }
            ahead.looked.insert(path, seen);
        }
        for (folder, read) in level.into_iter().zip(read) {
            if let Some(read) = read {
                ahead.listed.insert(folder.path, read);
            }
        }
        below
    }

    /// Returns the name `name` of `folder` as the look ahead is at it: none
    /// for a repository's own folder, at which the listing never looks, and
    /// for a name that the system cannot be handed.
    fn at(&self, folder: &At, name: &[u8]) -> Option<At> {
        if self.fold.own(name) {
            return None;
        }
        let on_disk = gix::path::from_byte_slice(name).ok()?;
        Some(At {
            path: joined(&folder.path, name),
            key: joined(&folder.key, &self.fold.key(name)),
            place: folder.place.join(on_disk),
        })
    }
}
