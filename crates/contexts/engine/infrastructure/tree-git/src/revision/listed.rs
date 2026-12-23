// SPDX-License-Identifier: MIT OR Apache-2.0
//! A fixed revision's tree, listed from its tree objects: every entry at
//! every depth, and each file's object.
//!
//! A tree at a fixed revision holds exactly the entries of its tree
//! objects: a file for each entry of a file's mode, executable or not,
//! which it says beside, whose bytes and token are its object's; a link
//! for each entry of a link's mode, whose target is its object's bytes;
//! and a nested tree for each entry of a submodule's. No index, disk,
//! stamp, ignore rule or setting takes part, so the same tree id lists the
//! same entries wherever it is read, and no filter is applied: a file
//! reads with the bytes that git stores, which a checkout's filters may
//! rewrite.
//!
//! A name is taken as its bytes, so two names that differ only by case
//! or by Unicode normalisation are two entries, and so is a name that is
//! no UTF-8. A path that some checkout of git refuses refuses the
//! revision, by the program's own list, the same on every machine: each
//! name that git refuses under any of its protections, as the library's
//! check of a part reads it with the protections of Windows, NTFS and
//! HFS+ all on, and a link whose target is longer than [`TARGET`].
//!
//! Every object beneath the revision is looked for, a file's by whether
//! the repository holds it, so that a revision whose objects are not all
//! held is refused whatever a run kept of it, naming the least path, in
//! the tree's order, whose object is absent.

use std::collections::{BTreeMap, BTreeSet};

use gix::bstr::ByteSlice as _;
use gix::objs::tree::EntryKind;
use gix::validate::path::component;
use ports::{Entry, Stands, TreeError, TreePath};
use written::Written;

use super::objects::Objects;
use crate::tree::TARGET;

/// Holds a fixed revision's tree as listed: every entry in the order of
/// its path, the object of each file, and the commit of each nested tree.
pub(super) struct Listed {
    /// Every entry, in the order of the paths, byte by byte.
    pub(super) entries: Vec<Entry>,
    /// The object of each file, by its path.
    pub(super) files: BTreeMap<TreePath, gix::ObjectId>,
    /// The commit that each nested tree is recorded at, by its path.
    pub(super) nested: BTreeMap<TreePath, gix::ObjectId>,
    /// The path of each file that is recorded as one that may be run.
    pub(super) executable: BTreeSet<TreePath>,
}

/// Returns the refusal of the listing of `revision`, where the object at
/// `path`, the top for an empty path, cannot be read as `why` says.
fn unreadable(revision: &str, path: &[u8], why: &dyn std::fmt::Display) -> TreeError {
    let what = if path.is_empty() {
        format!("The top tree of revision `{revision}`")
    } else {
        format!(
            "The tree object at `{}` of revision `{revision}`",
            Written(path)
        )
    };
    TreeError::Unreadable {
        what,
        why: why.to_string(),
    }
}

/// Returns the bytes of the object `id`, that of `path` of `revision`,
/// which must be of `kind`: none where the repository does not hold it.
///
/// # Errors
///
/// [`TreeError::Unreadable`], where it cannot be read, in the system's
/// words or in this crate's, or is of another kind.
fn found(
    objects: &Objects,
    id: &gix::oid,
    wanted: gix::objs::Kind,
    (revision, path): (&str, &[u8]),
) -> Result<Option<Vec<u8>>, TreeError> {
    match objects.read(id) {
        Ok(Some((kind, bytes))) if kind == wanted => Ok(Some(bytes)),
        Ok(Some((kind, _))) => Err(unreadable(
            revision,
            path,
            &format!("it is a {kind} where a {wanted} was named"),
        )),
        Ok(None) => Ok(None),
        Err(error) => Err(unreadable(
            revision,
            path,
            &crate::tree::in_no_words_of_a_file(&error, "the git library does not give it"),
        )),
    }
}

/// Returns the bytes of the object `id`, that of `path` of `revision`,
/// which must be of `kind`.
///
/// # Errors
///
/// [`TreeError::MissingObjects`], where the repository does not hold it;
/// [`TreeError::Unreadable`], as [`found`] says.
pub(super) fn object(
    objects: &Objects,
    id: &gix::oid,
    wanted: gix::objs::Kind,
    (revision, path): (&str, &[u8]),
) -> Result<Vec<u8>, TreeError> {
    found(objects, id, wanted, (revision, path))?.ok_or_else(|| TreeError::MissingObjects {
        revision: revision.to_owned(),
        path: TreePath::new(path).ok(),
    })
}

/// Returns `folder` and `name` joined by `/`, or `name` alone under the
/// top.
fn joined(folder: &[u8], name: &[u8]) -> Vec<u8> {
    if folder.is_empty() {
        return name.to_vec();
    }
    let mut path = Vec::with_capacity(folder.len() + 1 + name.len());
    path.extend_from_slice(folder);
    path.push(b'/');
    path.extend_from_slice(name);
    path
}

/// Returns the refusal of `revision`, which records `path`, which no
/// checkout can hold, as `why` says.
fn invalid(revision: &str, path: &[u8], why: &str) -> TreeError {
    TreeError::InvalidPath {
        revision: revision.to_owned(),
        path: Written(path).to_string(),
        why: why.to_owned(),
    }
}

/// Returns why some checkout of git refuses a part, as the library's
/// check `refused` says, in the program's words.
fn why(refused: &component::Error) -> &'static str {
    match refused {
        component::Error::Empty | component::Error::Relative => "a part is empty, `.` or `..`",
        component::Error::PathSeparator => "a name holds `/` or `\\`",
        component::Error::WindowsPathPrefix => "a name's second character is `:`, as a drive's is",
        component::Error::WindowsReservedName => "a part is a name that Windows keeps for a device",
        component::Error::WindowsIllegalCharacter => {
            "a part holds a byte that Windows refuses in a name, or ends in a space or a `.`"
        }
        component::Error::DotGitDir => {
            "a part is named `.git`, a repository's own folder, as some file system reads the name"
        }
        component::Error::SymlinkedGitModules => {
            "a link is named `.gitmodules`, as some file system reads the name"
        }
        // The library's list of refusals may grow; one that the program does not name yet is still a refusal of some checkout.
        _ => "some checkout of git refuses the name",
    }
}

/// Returns the path of the entry `name` at `path`, a link where `mode` is
/// a link's, where every checkout of git can hold it.
///
/// # Errors
///
/// [`TreeError::InvalidPath`], where some checkout refuses it, by the
/// program's own list: the library's check of a part with every
/// protection on.
fn checked(
    revision: &str,
    name: &[u8],
    path: &[u8],
    mode: Option<component::Mode>,
) -> Result<TreePath, TreeError> {
    let protected = component::Options {
        protect_windows: true,
        protect_hfs: true,
        protect_ntfs: true,
    };
    if let Err(refused) = gix::validate::path::component(name.as_bstr(), mode, protected) {
        return Err(invalid(revision, path, why(&refused)));
    }
    TreePath::new(path).map_err(|_| invalid(revision, path, "a part is empty, `.` or `..`"))
}

/// Holds a walk of a revision's tree: what it listed, and the least path
/// whose object is absent.
struct Walk<'a> {
    /// The repository's objects.
    objects: &'a Objects,
    /// The history's id of the revision.
    revision: &'a str,
    /// Every entry listed, in the order of the walk.
    held: Vec<(TreePath, Stands)>,
    /// The object of each file, by its path.
    files: BTreeMap<TreePath, gix::ObjectId>,
    /// The commit that each nested tree is recorded at, by its path.
    nested: BTreeMap<TreePath, gix::ObjectId>,
    /// The path of each file that is recorded as one that may be run.
    executable: BTreeSet<TreePath>,
    /// The least path, in the tree's order, whose object is absent: empty
    /// for the top.
    missing: Option<Vec<u8>>,
}

impl Walk<'_> {
    /// Notes that the object at `path` is absent.
    fn lacks(&mut self, path: Vec<u8>) {
        if self.missing.as_ref().is_none_or(|least| path < *least) {
            self.missing = Some(path);
        }
    }

    /// Returns the bytes of the object `id` at `path`, of `kind`, or none,
    /// noting it as absent, where the repository does not hold it.
    fn read(
        &mut self,
        id: &gix::oid,
        kind: gix::objs::Kind,
        path: &[u8],
    ) -> Result<Option<Vec<u8>>, TreeError> {
        let bytes = found(self.objects, id, kind, (self.revision, path))?;
        if bytes.is_none() {
            self.lacks(path.to_vec());
        }
        Ok(bytes)
    }

    /// Lists the entry of the tree object at `folder` whose name is `name`,
    /// whose mode is `kind` and whose object is `id`, pushing a folder onto
    /// `folders`.
    fn entry(
        &mut self,
        (folder, name): (&[u8], &[u8]),
        kind: EntryKind,
        id: gix::ObjectId,
        folders: &mut Vec<(Vec<u8>, gix::ObjectId)>,
    ) -> Result<(), TreeError> {
        let path = joined(folder, name);
        let link = (kind == EntryKind::Link).then_some(component::Mode::Symlink);
        let at = checked(self.revision, name, &path, link)?;
        match kind {
            EntryKind::Tree => folders.push((path, id)),
            EntryKind::Blob | EntryKind::BlobExecutable => {
                if !self.objects.holds(&id) {
                    self.lacks(path);
                }
                if kind == EntryKind::BlobExecutable {
                    self.executable.insert(at.clone());
                }
                self.files.insert(at.clone(), id);
                self.held.push((at, Stands::File));
            }
            EntryKind::Link => {
                let Some(target) = self.read(&id, gix::objs::Kind::Blob, &path)? else {
                    return Ok(());
                };
                if target.len() > TARGET {
                    let why = format!("its target holds more than {TARGET} bytes");
                    return Err(invalid(self.revision, &path, &why));
                }
                self.held.push((at, Stands::Link(target)));
            }
            EntryKind::Commit => {
                self.nested.insert(at.clone(), id);
                self.held.push((at, Stands::Nested));
            }
        }
        Ok(())
    }
}

/// Returns the tree of `revision` whose top is the tree object `top`,
/// listed from `objects`, whose ids are of the hash `hash`.
///
/// # Errors
///
/// [`TreeError::MissingObjects`], where an object beneath the revision
/// is not held, naming the least such path; [`TreeError::InvalidPath`],
/// for a path that some checkout of git refuses; [`TreeError::Unreadable`],
/// for an object that cannot be read.
pub(super) fn listed(
    objects: &Objects,
    hash: gix::hash::Kind,
    revision: &str,
    top: gix::ObjectId,
) -> Result<Listed, TreeError> {
    let mut walk = Walk {
        objects,
        revision,
        held: Vec::new(),
        files: BTreeMap::new(),
        nested: BTreeMap::new(),
        executable: BTreeSet::new(),
        missing: None,
    };
    let mut folders = vec![(Vec::new(), top)];
    while let Some((folder, id)) = folders.pop() {
        let Some(bytes) = walk.read(&id, gix::objs::Kind::Tree, &folder)? else {
            continue;
        };
        for entry in gix::objs::TreeRefIter::from_bytes(&bytes, hash) {
            let entry = entry.map_err(|_| unreadable(revision, &folder, &"it is no tree"))?;
            let (name, kind) = (entry.filename.as_ref(), entry.mode.kind());
            walk.entry((&folder, name), kind, entry.oid.to_owned(), &mut folders)?;
        }
    }
    if let Some(path) = walk.missing {
        return Err(TreeError::MissingObjects {
            revision: revision.to_owned(),
            path: TreePath::new(path).ok(),
        });
    }
    let mut held = walk.held;
    held.sort_by(|one, other| one.0.cmp(&other.0));
    let entries = held
        .into_iter()
        .map(|(path, stands)| Entry { path, stands })
        .collect();
    Ok(Listed {
        entries,
        files: walk.files,
        nested: walk.nested,
        executable: walk.executable,
    })
}
