// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the look ahead asks of the system and what it keeps of a look:
//! [`Asked`], a look at a path and the read of a folder, which [`System`]
//! asks of the disk and a test counts; [`Sight`], what one look saw as a
//! listing reads it; and [`Glance`], what it keeps of a look at a folder.

use std::fs::Metadata;
use std::path::Path;

use ports::{Stamp, TreeError};

use crate::tree::disk::listing::listed;
use crate::tree::disk::{Listed, looked};

/// Is what the look ahead asks of the system: what stands at a path, and
/// what a folder lists. [`System`] asks the disk.
pub(super) trait Asked: Sync {
    /// Returns what a look at `place`, whose path is `path`, saw.
    ///
    /// # Errors
    ///
    /// As [`looked`].
    fn look(&self, place: &Path, path: &[u8]) -> Sighting;

    /// Returns what the folder at `place`, whose path is `folder`, lists,
    /// in the working tree whose top is `top` and whose repository's own
    /// folder is `own`.
    ///
    /// # Errors
    ///
    /// As a folder's read refuses.
    fn read(
        &self,
        top: &Path,
        own: Option<&Path>,
        folder: &[u8],
        place: &Path,
    ) -> Result<Listed, TreeError>;
}

/// Asks the disk what the look ahead asks.
pub(super) struct System;

impl Asked for System {
    fn look(&self, place: &Path, path: &[u8]) -> Sighting {
        seen(place, path)
    }

    fn read(
        &self,
        top: &Path,
        own: Option<&Path>,
        folder: &[u8],
        place: &Path,
    ) -> Result<Listed, TreeError> {
        listed(top, own, folder, place)
    }
}

/// Says what one look at a path saw, as a listing reads it: a file with
/// its stamp, a link, a folder, or something else, such as a socket or a
/// pipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::tree) enum Sight {
    /// A file, with what the system said of it.
    File(Stamp),
    /// A symbolic link.
    Link,
    /// A folder.
    Folder,
    /// Anything else.
    Other,
}

impl Sight {
    /// Returns what `metadata`, what the system said of what stands at a
    /// path itself, saw.
    pub(in crate::tree) fn of(metadata: &Metadata) -> Self {
        if metadata.is_file() {
            Self::File(Stamp::of(metadata))
        } else if metadata.is_symlink() {
            Self::Link
        } else if metadata.is_dir() {
            Self::Folder
        } else {
            Self::Other
        }
    }

    /// Returns the stamp of a file, and none of anything else.
    pub(in crate::tree) const fn stamp(self) -> Option<Stamp> {
        match self {
            Self::File(stamp) => Some(stamp),
            Self::Link | Self::Folder | Self::Other => None,
        }
    }
}

/// What one look at a path gave: what it saw, none where nothing stood
/// there, or why the system would not say.
pub(in crate::tree) type Sighting = Result<Option<Sight>, TreeError>;

/// Holds what a look at a folder saw, in a word where it saw a folder, as
/// it nearly always does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Glance {
    /// A folder.
    Folder,
    /// Anything else, or why the system would not say.
    Else(Box<Sighting>),
}

impl Glance {
    /// Returns what `sighting` saw, in a word where it saw a folder.
    pub(super) fn of(sighting: Sighting) -> Self {
        match sighting {
            Ok(Some(Sight::Folder)) => Self::Folder,
            Ok(Some(Sight::File(_) | Sight::Link | Sight::Other) | None) | Err(_) => {
                Self::Else(Box::new(sighting))
            }
        }
    }

    /// Returns what the look saw.
    pub(super) fn sighting(self) -> Sighting {
        match self {
            Self::Folder => Ok(Some(Sight::Folder)),
            Self::Else(sighting) => *sighting,
        }
    }
}

/// Returns whether the look ahead reads a folder after `look`, its look
/// at it: where it saw a folder there, or did not look, as at the top and
/// where a memory says that a folder stands there; never where it saw a
/// link, through which a read would leave the tree, or anything else.
pub(super) fn read_after(look: Option<&Sighting>) -> bool {
    match look {
        Some(Ok(Some(Sight::Folder))) | None => true,
        Some(Ok(Some(Sight::File(_) | Sight::Link | Sight::Other) | None) | Err(_)) => false,
    }
}

/// Returns what a look at `place`, whose path is `path`, saw.
///
/// # Errors
///
/// As [`looked`].
pub(super) fn seen(place: &Path, path: &[u8]) -> Sighting {
    Ok(looked(place, path)?.as_ref().map(Sight::of))
}
