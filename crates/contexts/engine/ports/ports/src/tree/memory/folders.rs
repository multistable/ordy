// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of a disk: the working tree, the history, or the
//! refusal that stands at each folder that a test names.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use written::Written;

use super::super::error::TreeError;
use super::super::port::WorkingTrees;
use super::super::revision::Revision;
use super::{MemoryRevisions, MemoryTree};

/// Holds, in memory, what stands at each folder that a test names: what a
/// test states that a disk holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemoryFolders {
    /// The working tree that stands at each folder.
    trees: BTreeMap<PathBuf, MemoryTree>,
    /// The places at which a file stands, and no folder.
    files: BTreeSet<PathBuf>,
    /// The folders that are there and cannot be read.
    unreadable: BTreeSet<PathBuf>,
    /// The history of the repository at each folder that holds one.
    histories: BTreeMap<PathBuf, MemoryRevisions>,
}

impl MemoryFolders {
    /// Returns a disk at which nothing stands.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the disk with `tree` as what stands at `folder`.
    #[must_use]
    pub fn with(mut self, folder: impl Into<PathBuf>, tree: MemoryTree) -> Self {
        self.trees.insert(folder.into(), tree);
        self
    }

    /// Returns the disk with a file at `place`, where no folder stands.
    #[must_use]
    pub fn with_file(mut self, place: impl Into<PathBuf>) -> Self {
        self.files.insert(place.into());
        self
    }

    /// Returns the disk with a folder at `folder` that cannot be read.
    #[must_use]
    pub fn with_unreadable(mut self, folder: impl Into<PathBuf>) -> Self {
        self.unreadable.insert(folder.into());
        self
    }

    /// Returns the disk with `history` as the history of the repository at
    /// `folder`.
    #[must_use]
    pub fn with_history(mut self, folder: impl Into<PathBuf>, history: MemoryRevisions) -> Self {
        self.histories.insert(folder.into(), history);
        self
    }
}

impl WorkingTrees for MemoryFolders {
    type Tree = MemoryTree;
    type History = MemoryRevisions;

    /// Gives the history that the disk holds at `folder`; a folder that
    /// holds none is refused as the working tree at it is, and one at
    /// which a tree stands as in no repository.
    fn history(&self, folder: &Path) -> Result<MemoryRevisions, TreeError> {
        if let Some(history) = self.histories.get(folder) {
            return Ok(history.clone());
        }
        self.working_tree(folder)?;
        let folder = Written(folder.as_os_str().as_encoded_bytes()).to_string();
        Err(TreeError::NoRepository { folder })
    }

    fn working_tree(&self, folder: &Path) -> Result<MemoryTree, TreeError> {
        let named = Written(folder.as_os_str().as_encoded_bytes()).to_string();
        if let Some(tree) = self.trees.get(folder) {
            Ok(tree.clone().at(Revision::Working))
        } else if self.files.contains(folder) {
            Err(TreeError::NotAFolder { folder: named })
        } else if self.unreadable.contains(folder) {
            Err(TreeError::Unreadable {
                what: format!("The folder `{named}`"),
                why: "the disk in memory holds it as unreadable".to_owned(),
            })
        } else {
            Err(TreeError::NoSuchFolder { folder: named })
        }
    }

    /// Gives the tree at the nearest of `folder` and the folders above it
    /// at which a tree stands, and the rest of `folder` from there; a place
    /// at which a file stands, a folder that cannot be read, and a folder
    /// beneath no tree are refused as the working tree at each is.
    fn holding(&self, folder: &Path) -> Result<(MemoryTree, String), TreeError> {
        let held = if self.files.contains(folder) || self.unreadable.contains(folder) {
            None
        } else {
            folder
                .ancestors()
                .find_map(|above| self.trees.get_key_value(above))
        };
        let Some((top, tree)) = held else {
            return self.working_tree(folder).map(|tree| (tree, String::new()));
        };
        let home = home(folder, top)?;
        Ok((tree.clone().at(Revision::Working), home))
    }

    /// Gives the history at the nearest of `folder` and the folders above
    /// it at which a tree or a history stands, and the rest of `folder`
    /// from there; a place at which a file stands, a folder that cannot be
    /// read, and a folder beneath neither are refused as the history at
    /// each is, and so is a tree that has no history.
    fn history_holding(&self, folder: &Path) -> Result<(MemoryRevisions, String), TreeError> {
        let held = if self.files.contains(folder) || self.unreadable.contains(folder) {
            None
        } else {
            folder.ancestors().find(|above| {
                self.trees.contains_key(*above) || self.histories.contains_key(*above)
            })
        };
        let Some(top) = held else {
            return self.history(folder).map(|history| (history, String::new()));
        };
        let home = home(folder, top)?;
        Ok((self.history(top)?, home))
    }
}

/// Returns the path of `folder` from `top`, the folder at or above it at
/// which a tree or a history stands, its names joined by `/`: empty where
/// `folder` is `top`.
///
/// # Errors
///
/// [`TreeError::InsideRepository`], with the top, where a name of that
/// path is no text.
fn home(folder: &Path, top: &Path) -> Result<String, TreeError> {
    let rest = folder.strip_prefix(top).unwrap_or(folder);
    let names: Option<Vec<&str>> = rest.iter().map(std::ffi::OsStr::to_str).collect();
    names
        .map(|names| names.join("/"))
        .ok_or_else(|| TreeError::InsideRepository {
            folder: Written(folder.as_os_str().as_encoded_bytes()).to_string(),
            top: Written(top.as_os_str().as_encoded_bytes()).to_string(),
            resolved: true,
        })
}
