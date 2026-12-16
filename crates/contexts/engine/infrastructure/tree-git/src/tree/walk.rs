// SPDX-License-Identifier: MIT OR Apache-2.0
//! The walk of a working tree's untracked paths, folder by folder through
//! the names that the tree remembers, as git walks a working tree.

use std::collections::BTreeSet;
use std::path::PathBuf;

use ports::{Stamp, TreeError, TreePath};

use super::disk::{Again, Disk, Found, Sight, What, split};
use super::failure;
use super::place::at_most;
use super::rules::MOST;

/// Is what the walk of the untracked paths asks of a working tree's
/// exclude rules: it hands over each folder's own rules as it comes to the
/// folder, and asks of each path beneath whether a rule ignores it. Every
/// path is given as the repository holds its name.
pub(super) trait Rules {
    /// Takes the rules of the folder `folder`, which stands `depth`
    /// folders beneath the top and which the walk is at from now on:
    /// `stated` is the bytes of its `.gitignore`, where it lists one that
    /// is a file.
    ///
    /// # Errors
    ///
    /// [`TreeError::Unreadable`], when the rules cannot be taken.
    fn enter(
        &mut self,
        depth: usize,
        folder: &[u8],
        stated: Option<&[u8]>,
    ) -> Result<(), TreeError>;

    /// Returns whether a rule ignores `path`, at which `what` stands, a
    /// folder or something else, in the folder that the walk is at.
    fn ignores(&self, path: &[u8], what: What) -> bool;
}

/// Is a folder or a name that the walk of the untracked paths is at.
struct Walked {
    /// Its path from the top, by the bytes under which the folders list
    /// its parts, the top's own under no bytes.
    path: Vec<u8>,
    /// What its path folds to.
    key: Vec<u8>,
    /// Where it stands.
    place: PathBuf,
    /// How many folders beneath the top it stands, the top at none.
    depth: usize,
}

/// Returns the path of `name` in the folder whose path is `folder`, the
/// top's own being no bytes.
pub(in crate::tree) fn joined(folder: &[u8], name: &[u8]) -> Vec<u8> {
    let mut path = Vec::with_capacity(folder.len() + 1 + name.len());
    if !folder.is_empty() {
        path.extend_from_slice(folder);
        path.push(b'/');
    }
    path.extend_from_slice(name);
    path
}

impl Disk {
    /// Returns each untracked path of the working tree that no exclude
    /// rule ignores, as it stands on disk: a file, a link or a nested
    /// repository, found folder by folder through the names that each
    /// folder listed when the tree first looked at it.
    ///
    /// As git walks a working tree: a repository's own folder is passed
    /// over; a path that the index holds is the index's to list, a nested
    /// repository's among them, unless it is one of `replaced`, the
    /// index's paths at which a folder stands now; a folder that a rule
    /// ignores is not gone down into, whatever it holds; and a nested
    /// repository is named, and not entered. Each folder's own rules, the
    /// one of its names that git opens as its `.gitignore`, are read under
    /// the bytes of that name and handed to `rules` before anything
    /// beneath the folder is asked.
    ///
    /// # Errors
    ///
    /// As [`Disk::stands`], for each folder that the walk goes down into
    /// and each rules file that it reads, and as `rules` fails.
    pub(super) fn untracked(
        &mut self,
        replaced: &BTreeSet<Vec<u8>>,
        rules: &mut dyn Rules,
    ) -> Result<Vec<Found>, TreeError> {
        let mut found = Vec::new();
        let mut folders = vec![Walked {
            path: Vec::new(),
            key: Vec::new(),
            place: self.top.clone(),
            depth: 0,
        }];
        while let Some(folder) = folders.pop() {
            let listed = self.listing(&folder.path, &folder.place)?;
            let held: Vec<Vec<u8>> = listed.names.keys().cloned().collect();
            let named = listed.rules.clone();
            let stated = self.stated(&folder, named.as_deref())?;
            let as_held = self.fold.path_held(&folder.path);
            rules.enter(folder.depth, &as_held, stated.as_deref())?;
            for name in held {
                let Ok(on_disk) = gix::path::from_byte_slice(&name) else {
                    continue;
                };
                if self.fold.own(&name) {
                    continue;
                }
                let below = Walked {
                    path: joined(&folder.path, &name),
                    key: joined(&folder.key, &self.fold.key(&name)),
                    place: folder.place.join(on_disk),
                    depth: folder.depth + 1,
                };
                match self.met(&below, replaced, rules)? {
                    Some((What::Folder, _)) => folders.push(below),
                    Some((what, stamp)) => found.push(Found {
                        path: below.path,
                        place: below.place,
                        what,
                        stamp,
                    }),
                    None => {}
                }
            }
        }
        Ok(found)
    }

    /// Returns the bytes of the rules that the folder at `folder` states
    /// of itself, as the walk reads them where it goes down into it: none
    /// where no plain folder stands at that path by its exact bytes, as
    /// where a link, a file or a nested repository stands there, or
    /// nothing does.
    ///
    /// # Errors
    ///
    /// As [`Disk::stands`], and as a folder's own rules fail the walk.
    pub(super) fn rules_of(&mut self, folder: &[u8]) -> Result<Option<Vec<u8>>, TreeError> {
        let (path, place) = if folder.is_empty() {
            (Vec::new(), self.top.clone())
        } else {
            let Ok(asked) = TreePath::new(folder.to_vec()) else {
                return Ok(None);
            };
            match self.stands(&asked)? {
                Some(found) if found.what == What::Folder => (found.path, found.place),
                Some(_) | None => return Ok(None),
            }
        };
        let named = self.listing(&path, &place)?.rules.clone();
        let walked = Walked {
            path,
            key: Vec::new(),
            place,
            depth: 0,
        };
        self.stated(&walked, named.as_deref())
    }

    /// Returns the bytes of the rules that `folder` states of itself: of
    /// the file `named`, the one of the names that it listed that git
    /// opens as its `.gitignore`. A link or a folder of that name states
    /// nothing, as git reads none; and so does a file that holds a link's
    /// text, which is the link for the rules as it is for the listing,
    /// where git, on a system without links, reads the text as rules:
    /// `a_rules_file_that_is_a_link_s_text_states_no_rules` holds it. A
    /// file that cannot be read, or that holds more than a file of rules
    /// may, fails the listing.
    fn stated(
        &mut self,
        folder: &Walked,
        named: Option<&[u8]>,
    ) -> Result<Option<Vec<u8>>, TreeError> {
        let Some(name) = named else {
            return Ok(None);
        };
        let Ok(on_disk) = gix::path::from_byte_slice(name) else {
            return Ok(None);
        };
        let (path, place) = (joined(&folder.path, name), folder.place.join(on_disk));
        match self.looked_at(&place, &path, Again::Not)? {
            Some(Sight::File(_)) if self.a_file(&path) == What::File => at_most(&place, MOST)
                .map(Some)
                .map_err(|error| failure::place(&path, &error)),
            Some(Sight::File(_) | Sight::Link | Sight::Folder | Sight::Other) | None => Ok(None),
        }
    }

    /// Returns what the walk of the untracked paths met at `at`, where it
    /// is the walk's to hold or to go down into: a file, which is never
    /// a link's text since the index does not hold it, a link or a
    /// nested repository, or a folder, with a file's stamp; and nothing
    /// where the index holds the path, a rule ignores it, or neither of
    /// those stands there.
    fn met(
        &mut self,
        at: &Walked,
        replaced: &BTreeSet<Vec<u8>>,
        rules: &dyn Rules,
    ) -> Result<Option<(What, Option<Stamp>)>, TreeError> {
        if self.files.contains(&at.key) && !replaced.contains(&at.path) {
            return Ok(None);
        }
        // A name of a folder taken from a memory is what that folder's read
        // said, and its stamp, where it is a file, is asked when it is needed.
        let (above, name) = split(&at.path);
        let (what, stamp) = match self.recalled(above, name) {
            Some(What::File) => (What::File, None),
            Some(What::Link) => (What::Link, None),
            Some(What::Folder) => (What::Folder, None),
            Some(What::LinkText | What::Nested | What::Other) => return Ok(None),
            None => match self.looked_at(&at.place, &at.path, Again::Not)? {
                Some(Sight::File(stamp)) => (What::File, Some(stamp)),
                Some(Sight::Link) => (What::Link, None),
                Some(Sight::Folder) => (What::Folder, None),
                Some(Sight::Other) | None => return Ok(None),
            },
        };
        if rules.ignores(&self.fold.path_held(&at.path), what) {
            return Ok(None);
        }
        if what == What::Folder && self.nested(&at.path, &at.place)? {
            return Ok(Some((What::Nested, None)));
        }
        Ok(Some((what, stamp)))
    }
}
