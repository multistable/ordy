// SPDX-License-Identifier: MIT OR Apache-2.0
//! The type of a tree at a fixed revision.

use std::collections::{BTreeMap, BTreeSet};

use ports::{
    Changes, Entry, Ignoring, Moved, Place, Revision, Stamp, Stands, Token, Tree, TreeError,
    TreePath,
};

use super::listed::{Listed, listed, object};
use super::named::resolved;
use super::objects::Objects;

/// Is the tree of files at a fixed revision of a repository, read from
/// its objects with no checkout.
///
/// It is the revision's tree object, every entry at every depth, as
/// `listed.rs` says: no index, disk, ignore rule, setting or replacement
/// of the repository takes part, so two revisions with one tree give the same
/// entries and bytes, under the one id of their files. A file's token is
/// the id of its object, which the history holds and no read computes,
/// and so is its stamp ([`Stamp::held`]): a file that two revisions both
/// hold under one id is never read twice for its facts. Its bytes are
/// read from the repository's objects when they are asked, on any
/// thread. The token of a nested tree is the commit that the revision
/// records there, which no object of the repository need hold.
///
/// It stands at its repository's common folder, the one that git keeps
/// for all its worktrees, as the system writes it with no link in it:
/// a fixed revision stands in no folder of its own, so its place's tree
/// is that folder too, and what a run keeps of it is found by its
/// repository and the id of its files.
pub struct FixedTree {
    /// The history's id of the revision.
    revision: String,
    /// The id of its tree, under which the history holds its files.
    files: String,
    /// Where it stands.
    place: Place,
    /// Every entry, in the order of the paths.
    entries: Vec<Entry>,
    /// The object of each file, by its path.
    objects: BTreeMap<TreePath, gix::ObjectId>,
    /// The commit that each nested tree is recorded at, by its path.
    nested: BTreeMap<TreePath, gix::ObjectId>,
    /// The path of each file that is recorded as one that may be run.
    executable: BTreeSet<TreePath>,
    /// The repository's objects.
    store: Objects,
}

/// Returns the tree of the revision that `name` names in `repository`,
/// reading every object as the history holds it: no replacement that the
/// repository keeps is followed, for the name's revision or beneath it.
///
/// # Errors
///
/// Those of `named.rs`, for a name that names no revision; and those of
/// `listed.rs`, for a revision whose tree cannot be listed:
/// [`TreeError::MissingObjects`] among them, where an object beneath it
/// is not held, and [`TreeError::InvalidPath`], where it records a path
/// that no checkout can hold; and [`TreeError::Unreadable`], where the
/// repository's objects cannot be opened.
pub(crate) fn fixed(repository: &gix::Repository, name: &str) -> Result<FixedTree, TreeError> {
    let mut repository = repository.clone();
    repository.objects.ignore_replacements = true;
    let (commit, tree) = resolved(&repository, name)?;
    let revision = commit.to_string();
    let folder = repository.objects.store_ref().path();
    let store =
        Objects::at(folder, repository.object_hash()).map_err(|error| TreeError::Unreadable {
            what: format!("The objects of revision `{revision}`"),
            why: error.to_string(),
        })?;
    let Listed {
        entries,
        files,
        nested,
        executable,
    } = listed(&store, repository.object_hash(), &revision, tree)?;
    let common = repository.common_dir();
    let common = std::fs::canonicalize(common).unwrap_or_else(|_| common.to_path_buf());
    Ok(FixedTree {
        revision,
        files: tree.to_string(),
        place: Place {
            repository: common.clone(),
            tree: common,
        },
        entries,
        objects: files,
        nested,
        executable,
        store,
    })
}

impl FixedTree {
    /// Returns the object of the file at `path`, or why there is none: a
    /// link or a nested tree stands there, or nothing does.
    fn file(&self, path: &TreePath) -> Result<&gix::ObjectId, TreeError> {
        if let Some(id) = self.objects.get(path) {
            return Ok(id);
        }
        let at = self
            .entries
            .binary_search_by(|entry| entry.path.cmp(path))
            .ok()
            .and_then(|at| self.entries.get(at));
        match at.map(|entry| &entry.stands) {
            Some(Stands::Link(_) | Stands::Nested) => {
                Err(TreeError::NotAFile { path: path.clone() })
            }
            Some(Stands::File) | None => Err(TreeError::NoSuchFile { path: path.clone() }),
        }
    }
}

impl Tree for FixedTree {
    fn revision(&self) -> Revision {
        Revision::Fixed(self.revision.clone())
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        Ok(self.entries.clone())
    }

    fn tokens(&self, paths: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        paths
            .iter()
            .map(|path| self.file(path).map(|id| Token::new(id.as_bytes())))
            .collect()
    }

    fn bytes(&self, path: &TreePath) -> Result<Vec<u8>, TreeError> {
        let id = self.file(path)?;
        let at = (self.revision.as_str(), path.as_bytes());
        object(&self.store, id, gix::objs::Kind::Blob, at)
    }

    fn nested(&self, path: &TreePath) -> Option<Token> {
        self.nested.get(path).map(|id| Token::new(id.to_string()))
    }

    fn executable(&self, path: &TreePath) -> bool {
        self.executable.contains(path)
    }

    fn place(&self) -> Option<Place> {
        Some(self.place.clone())
    }

    fn files_id(&self) -> Option<String> {
        Some(self.files.clone())
    }

    fn ignored(&self, path: &TreePath) -> Result<Option<Ignoring>, TreeError> {
        super::ignored::asked(self, path)
    }

    fn stamp(&self, path: &TreePath) -> Option<Stamp> {
        Stamp::held(self.objects.get(path)?.as_bytes())
    }

    /// Pairs the files that left a path of `base`, a tree of the same
    /// repository, with those that reached one of this revision as git's
    /// rename detection pairs them.
    fn changed_since<B: Tree>(&self, base: &B) -> Result<Changes, TreeError> {
        crate::changed::between(base, self)
    }

    /// Finds the moves from `base` as [`Tree::changed_since`] does, from the
    /// files that one of the two trees alone holds at their paths.
    fn moved_since<B: Tree>(&self, base: &B) -> Result<Vec<Moved>, TreeError> {
        crate::changed::moved(base, self)
    }
}
