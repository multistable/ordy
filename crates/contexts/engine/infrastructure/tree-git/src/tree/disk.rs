// SPDX-License-Identifier: MIT OR Apache-2.0
//! Finds a path of a working tree on disk: by the names that its folders
//! list, through no link, into no nested repository, and never into a
//! repository's own folder.
//!
//! A part of a path is handed to the system only after the folder above it
//! listed a name of exactly those bytes. So a spelling that the system
//! would fold, by case or by Unicode normalisation, names nothing; and so
//! does a part that the system would read otherwise than as one name, a
//! climb, a drive, another root, a name with a dot or a space dropped from
//! its end, or a stream of a file, since no folder lists such a name.
//! Two looks are the exception, and neither finds a path of the tree:
//! where a folder lists `.git` or `.gitignore` in another case alone, the
//! name of exactly those bytes, which git opens, is asked of the system,
//! to tell whether the disk folds case and so gives git the entry there.
//! `tests/it/nested.rs` and `tests/it/rules.rs` hold the two, each by a
//! test named for where the disk folds case.
//!
//! A tree is one reading of the disk's names: which names a folder lists
//! is remembered from the first look at it, with what stands at each as
//! the read says it and the folder's own stamp, taken before the read, and
//! with whether the folder was then the top of a nested repository, and
//! every path that the tree lists or reads is found through those names,
//! the untracked ones and each folder's own exclude rules too. So a path
//! which the tree lists is one that it reads, and a folder that cannot be
//! listed is a refusal. What stands at a name is looked at in each request
//! that reads, and so is each folder above it: a folder that became a link
//! since the last request is passed no longer. A file that the last
//! listing looked at is read with no request, as `GitTree` says. A
//! listing takes a folder's read, and the look at a name, from its look
//! ahead where that made them, as `ahead.rs` says.
//!
//! What folders listed at an earlier run of the tree's place may be taken
//! in place of reading them, as `memory.rs` says: a folder whose own stamp
//! is the one kept, and settled, is taken with what stands at each of its
//! names, and the listing asks neither its names nor what stands at them
//! of the disk.

use std::borrow::Cow;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::Metadata;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use gix::index::entry::{Mode, Stage};
use ports::{Stamp, TreeError, TreePath};

use super::failure;
use super::fold::Fold;
use super::nested;

mod ahead;
mod listing;
mod memory;

#[cfg(test)]
mod tests;

use ahead::Ahead;
pub(super) use ahead::{AT_ONCE, Again, Sight, Sighting};
use listing::listed;

/// The name by which git opens the file of a folder's own exclude rules,
/// whatever the repository states of case: the file of these bytes, or
/// one of the name in another case, where the disk folds case.
const RULES: &[u8] = b".gitignore";

/// Says what stands at a path on disk: the thing itself, and not what a
/// link there points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum What {
    /// A file.
    File,
    /// A symbolic link.
    Link,
    /// A file that holds a link's text: what stands for a link of the
    /// index where the repository states that its system has none.
    LinkText,
    /// A folder that is the top of a nested repository.
    Nested,
    /// A folder of the working tree itself.
    Folder,
    /// Anything else, such as a socket or a pipe.
    Other,
}

/// Says how a link of the index stands in the working tree, as the
/// repository's own `core.symlinks` states it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Links {
    /// As a link: what git holds where the setting states nothing.
    AsLinks,
    /// As a plain file that holds the link's text, on a system that has
    /// no links.
    AsText,
}

/// Is a path as it was found on disk.
pub(super) struct Found {
    /// The path by the bytes under which the folders list its parts.
    pub(super) path: Vec<u8>,
    /// Where it stands.
    pub(super) place: PathBuf,
    /// What stands there.
    pub(super) what: What,
    /// What the system said of it when it was looked at, where it is a
    /// file.
    pub(super) stamp: Option<Stamp>,
}

/// Says by which spellings a part of a path is looked for in its folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spelled {
    /// By its exact bytes alone.
    Exactly,
    /// By its exact bytes, and else by another spelling that the
    /// repository holds to be the same name.
    AsTheRepositoryFolds,
}

/// Holds what one folder listed when the tree first looked at it, or what
/// it listed at an earlier run, taken where its stamp is the same.
pub(super) struct Listed {
    /// The names that the folder lists, each with what stands there as the
    /// read said it: a file, a link, a folder or something else.
    pub(super) names: BTreeMap<Vec<u8>, What>,
    /// Whether the folder held, at that look, a `.git` that makes it a
    /// repository of its own, as `nested.rs` tells one.
    repository: bool,
    /// The one of its names that git opens, at that look, as the file of
    /// its own exclude rules, where it lists one.
    pub(super) rules: Option<Vec<u8>>,
    /// The folder's own stamp, taken before it was read.
    stamp: Option<Stamp>,
    /// Whether it was taken from what an earlier run kept, and not read.
    recalled: bool,
}

/// Says why a path is asked of the tree: for the listing, which may take
/// what stands at a name from a folder taken from an earlier run, or to
/// be read, which looks at what stands there and at each folder above it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    /// For the listing.
    Listing,
    /// To be read.
    Reading,
}

/// Remembers what the folders of a working tree hold, so that each is
/// asked of the disk once in a tree's life, and finds each path through
/// what they listed.
pub(super) struct Disk {
    /// The folder that the working tree stands in, as the repository holds
    /// its top.
    pub(super) top: PathBuf,
    /// Which spellings of a name the repository holds to be one.
    pub(super) fold: Fold,
    /// The folders that the index holds paths beneath, each by what its
    /// path folds to: folders of the working tree itself, whatever they
    /// hold.
    tracked: BTreeSet<Vec<u8>>,
    /// The paths that the index holds as nested repositories, each by what
    /// it folds to.
    pinned: BTreeSet<Vec<u8>>,
    /// The paths that the index holds, each by what it folds to, a nested
    /// repository's among them: what the walk of the untracked paths
    /// leaves to the index, as git does.
    pub(super) files: BTreeSet<Vec<u8>>,
    /// The paths that the index holds as links, each by what it folds
    /// to, where the repository states that its system has no links: a
    /// plain file at one holds the link's text, as git takes it. Empty
    /// where the system has links.
    links: BTreeSet<Vec<u8>>,
    /// The repository's own folder, as the names under the top give it.
    own: Option<PathBuf>,
    /// What each folder listed, by the folder's path from the top, the
    /// top's own under no bytes.
    listed: BTreeMap<Vec<u8>, Listed>,
    /// The folders that the request in hand has passed.
    passed: BTreeSet<Vec<u8>>,
    /// What an earlier run kept of the folders, where the tree was given it:
    /// when that run began, and each folder's stamp then, so that a folder
    /// read again is told from one read again unchanged.
    kept: Option<(i128, BTreeMap<Vec<u8>, Stamp>)>,
    /// What the look ahead of the listing in hand read and looked at, as
    /// `ahead.rs` says: nothing outside a listing.
    ahead: Ahead,
}

impl Disk {
    /// Returns the memory of no folder under `top`, for a repository that
    /// folds names as `fold` says, whose index is `index` and in whose
    /// working tree a link stands as `links` says.
    ///
    /// Where a link stands as text, a path is a link's by the entry of
    /// the index whose mode git gives a file that is added there
    /// (`ce_mode_from_stat` and `index_name_pos_also_unmerged` of its
    /// `read-cache`): the path's one entry; or, where the path is not
    /// merged, its second stage, and else the first stage that it has.
    pub(super) fn under(top: PathBuf, fold: Fold, index: &gix::index::State, links: Links) -> Self {
        let mut tracked = BTreeSet::new();
        let mut pinned = BTreeSet::new();
        let mut files = BTreeSet::new();
        let mut as_text = BTreeSet::new();
        for entry in index.entries() {
            let key = fold.path_key(entry.path(index)).into_owned();
            let decides = !files.contains(&key) || entry.stage() == Stage::Ours;
            if links == Links::AsText && decides {
                if entry.mode == Mode::SYMLINK {
                    as_text.insert(key.clone());
                } else {
                    as_text.remove(&key);
                }
            }
            let ends = key.iter().enumerate().filter(|(_, byte)| **byte == b'/');
            for folder in ends.filter_map(|(at, _)| key.get(..at)) {
                if !tracked.contains(folder) {
                    tracked.insert(folder.to_vec());
                }
            }
            if entry.mode == Mode::COMMIT {
                pinned.insert(key.clone());
            }
            files.insert(key);
        }
        Self {
            own: nested::own(&top),
            top,
            fold,
            tracked,
            pinned,
            files,
            links: as_text,
            listed: BTreeMap::new(),
            passed: BTreeSet::new(),
            kept: None,
            ahead: Ahead::default(),
        }
    }

    /// Forgets which folders the last request passed, so that the request
    /// in hand looks once more at each folder above its paths.
    pub(super) fn afresh(&mut self) {
        self.passed.clear();
    }

    /// Returns the path `path` as it stands on disk, by its exact bytes.
    ///
    /// It returns nothing where no folder lists a part of the path by its
    /// exact bytes, where a part names a repository's own folder, or where
    /// a folder above the path is no plain folder: a link, a file, or a
    /// nested repository, beneath which the tree holds nothing.
    ///
    /// # Errors
    ///
    /// [`TreeError::Unreadable`], when a folder cannot be listed or what
    /// stands at a name cannot be looked at.
    pub(super) fn stands(&mut self, path: &TreePath) -> Result<Option<Found>, TreeError> {
        self.found(path.as_bytes(), Spelled::Exactly, Look::Reading)
    }

    /// Returns the path `path` of the index as it stands on disk: by its
    /// exact bytes, or, where a folder lists no such name, under the name
    /// that the folder does list and that the repository holds to be
    /// another spelling of it. Otherwise as [`Disk::stands`], save that
    /// what stands at a name, and at each folder above it, is taken from a
    /// folder taken from an earlier run, with no stamp, where its folder is
    /// one: the listing's own look.
    pub(super) fn tracked(
        &mut self,
        path: &TreePath,
        ahead: Option<Sighting>,
    ) -> Result<Option<Found>, TreeError> {
        self.ahead.file = ahead;
        let found = self.found(
            path.as_bytes(),
            Spelled::AsTheRepositoryFolds,
            Look::Listing,
        );
        self.ahead.file = None;
        found
    }

    /// Returns `path` as it stands on disk, each part looked for in its
    /// folder as `spelled` says, and looked at as `look` says.
    fn found(
        &mut self,
        path: &[u8],
        spelled: Spelled,
        look: Look,
    ) -> Result<Option<Found>, TreeError> {
        let mut place = self.top.clone();
        let mut on_disk: Vec<u8> = Vec::new();
        let mut parts = path.split(|byte| *byte == b'/').peekable();
        while let Some(part) = parts.next() {
            let above = on_disk.len();
            let Some(name) = self.name(&on_disk, &place, part, spelled)? else {
                return Ok(None);
            };
            let Ok(named) = gix::path::from_byte_slice(&name) else {
                return Ok(None);
            };
            place.push(named);
            if !on_disk.is_empty() {
                on_disk.push(b'/');
            }
            on_disk.extend_from_slice(&name);
            if parts.peek().is_none() {
                let folder = on_disk.get(..above).unwrap_or_default();
                if look == Look::Listing
                    && let Some(what) = self.recalled(folder, &name)
                {
                    let what = match what {
                        What::File => self.a_file(&on_disk),
                        What::Folder if self.nested(&on_disk, &place)? => What::Nested,
                        What::Folder => What::Folder,
                        What::Link | What::LinkText | What::Nested | What::Other => what,
                    };
                    let path = on_disk;
                    return Ok(Some(Found {
                        path,
                        place,
                        what,
                        stamp: None,
                    }));
                }
                let Some(sight) = self.last_looked_at(&place, &on_disk, path)? else {
                    return Ok(None);
                };
                let what = match sight {
                    Sight::File(_) => self.a_file(&on_disk),
                    Sight::Link => What::Link,
                    Sight::Other => What::Other,
                    Sight::Folder if self.nested(&on_disk, &place)? => What::Nested,
                    Sight::Folder => What::Folder,
                };
                let stamp = sight.stamp().filter(|_| what == What::File);
                let path = on_disk;
                return Ok(Some(Found {
                    path,
                    place,
                    what,
                    stamp,
                }));
            }
            if !self.passes(&on_disk, &place, look)? {
                return Ok(None);
            }
        }
        Ok(None)
    }

    /// Returns what a plain file at `path` is: the text of a link, where
    /// the repository states that its system has no links and the index
    /// holds the path as a link, as git takes such a file; and a file
    /// otherwise, as every file is that the index does not hold.
    pub(super) fn a_file(&self, path: &[u8]) -> What {
        if self.links.contains(self.fold.path_key(path).as_ref()) {
            What::LinkText
        } else {
            What::File
        }
    }

    /// Returns the name under which the folder at `place`, whose path is
    /// `folder`, lists `part`: `part` itself, where the folder lists a
    /// name of exactly those bytes; else, where `spelled` allows another
    /// spelling, the first name in the order of bytes that the repository
    /// holds to be one. A part that names a repository's own folder is no
    /// name of a working tree, in any case of its letters where the
    /// repository ignores case.
    fn name<'part>(
        &mut self,
        folder: &[u8],
        place: &Path,
        part: &'part [u8],
        spelled: Spelled,
    ) -> Result<Option<Cow<'part, [u8]>>, TreeError> {
        let fold = self.fold;
        if fold.own(part) {
            return Ok(None);
        }
        let names = &self.listing(folder, place)?.names;
        if names.contains_key(part) {
            return Ok(Some(Cow::Borrowed(part)));
        }
        if spelled == Spelled::Exactly || fold.none() {
            return Ok(None);
        }
        let key = fold.key(part);
        let other = names.keys().find(|name| fold.key(name) == key);
        Ok(other.cloned().map(Cow::Owned))
    }

    /// Returns what the folder at `place`, whose path is `folder`, listed
    /// when the tree first looked at it, looking now where it has not.
    pub(super) fn listing(&mut self, folder: &[u8], place: &Path) -> Result<&Listed, TreeError> {
        match self.listed.entry(folder.to_vec()) {
            Entry::Occupied(kept) => Ok(kept.into_mut()),
            Entry::Vacant(room) => {
                let listed = match self.ahead.take_read(folder) {
                    Some(read) => read?,
                    None => listed(&self.top, self.own.as_deref(), folder, place)?,
                };
                Ok(room.insert(listed))
            }
        }
    }

    /// Returns whether a path may pass the folder at `place`, whose path
    /// is `folder`: whether it is a folder itself, and no link to one, and
    /// no nested repository's top. A folder is looked at once in a
    /// request; for the listing, a folder whose own folder was taken from
    /// an earlier run is a folder where that run's read said so.
    fn passes(&mut self, folder: &[u8], place: &Path, look: Look) -> Result<bool, TreeError> {
        if self.passed.contains(folder) {
            return Ok(true);
        }
        let (above, name) = split(folder);
        let recalled = (look == Look::Listing)
            .then(|| self.recalled(above, name))
            .flatten();
        let plain = match recalled {
            Some(what) => what == What::Folder,
            None => self.looked_at(place, folder, Again::InTheWalk)? == Some(Sight::Folder),
        };
        let passed = plain && !self.nested(folder, place)?;
        if passed {
            self.passed.insert(folder.to_vec());
        }
        Ok(passed)
    }

    /// Returns whether the folder at `place`, whose path is `folder`, is
    /// the top of a nested repository, as git decides it. A path that the
    /// index holds as a nested repository is one, whatever the folder
    /// holds; a folder that the index holds paths beneath is none,
    /// whatever it holds; and any other folder is one where it held, when
    /// the tree first looked at it, a `.git` that is a repository's own
    /// folder, or a file that names one, and not the own folder of the
    /// repository that is read. So one tree gives one answer for
    /// a folder, whatever is made or emptied in it later.
    pub(super) fn nested(&mut self, folder: &[u8], place: &Path) -> Result<bool, TreeError> {
        let key = self.fold.path_key(folder);
        if self.pinned.contains(key.as_ref()) {
            return Ok(true);
        }
        if self.tracked.contains(key.as_ref()) {
            return Ok(false);
        }
        Ok(self.listing(folder, place)?.repository)
    }
}

/// Returns the folder of the path `path` and its last name: the top's own
/// path, no bytes, for a path of one name.
pub(super) fn split(path: &[u8]) -> (&[u8], &[u8]) {
    match path.iter().rposition(|byte| *byte == b'/') {
        Some(at) => (
            path.get(..at).unwrap_or_default(),
            path.get(at + 1..).unwrap_or_default(),
        ),
        None => (&[], path),
    }
}

/// Returns what the system says of what stands at `place`, whose path is
/// `path`, itself and not what a link there points at, or nothing where
/// nothing stands there.
pub(super) fn looked(place: &Path, path: &[u8]) -> Result<Option<Metadata>, TreeError> {
    match std::fs::symlink_metadata(place) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            Ok(None)
        }
        Err(error) => Err(failure::place(path, &error)),
    }
}
