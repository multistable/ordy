// SPDX-License-Identifier: MIT OR Apache-2.0
//! The working tree of a repository, read from its index and the disk:
//! what stands in it, each file's token and its bytes, and which of the
//! repository's own rules ignores a path, as git decides it where it walks
//! down to the path: a folder on the way that a rule ignores is not gone
//! down into, so its rule ignores everything beneath it.
//!
//! Its files are the paths of the index that stand on disk, together with
//! the untracked paths that the repository's own exclude rules do not
//! ignore: what `git ls-files --cached --others --exclude-standard` lists
//! where no file outside the repository takes part, a user's own or one
//! that the repository's configuration states, and where that
//! configuration includes no file; less the tracked files that stand on
//! disk no longer. So a tracked file that an ignore pattern matches is
//! listed, and so is an untracked file that only a file outside the
//! repository, or one that its configuration includes, names. The
//! listing says what the tree holds; the bytes and the token of any file
//! under the working tree's folder are given, those of an ignored file
//! too.
//!
//! Each path is listed under the bytes by which its folders list it, and
//! once. A tracked file that was renamed only in a way that the
//! repository holds to be no change, by case or by Unicode normalisation,
//! is listed under the name on disk, where git names it as its index
//! does. The untracked paths are found by this crate's own walk of the
//! names that the folders listed, as git walks a working tree, and each
//! folder's `.gitignore` is read under the name that the folder listed:
//! the library only parses the rules and says whether one ignores a path,
//! which the tests of `tests/it/working.rs` and `tests/it/rules.rs` hold
//! against what git lists.
//! So every path that the listing holds is one that the same tree reads,
//! and a folder that cannot be listed is a refusal, and never an empty
//! folder.
//!
//! A checkout on a system without links is read as git reads it. Where
//! the repository's own configuration states `core.symlinks = false`,
//! git writes each link as a plain file that holds the link's text, and
//! takes a plain file for the link wherever the index holds the path as
//! a link (`ce_match_stat_basic` of its `read-cache.c`, and
//! `ce_mode_from_stat`). So such a file is listed as a link, its target
//! the file's bytes, and is no file whose bytes or token are given: the
//! checkout lists what a checkout with links lists. An untracked file
//! is a file; a link that stands at such a path is the link; and where
//! the setting is true, or not stated in the repository's own
//! configuration, a plain file at a link's path is a file, as for git.
//! The bytes are held to [`TARGET`] by the read itself. A file past it
//! fails the listing by its name: git takes a file of any size for the
//! link, a target cut at the bound would be another target, and a file
//! whose size decided its kind would be listed two ways. A file there
//! that the system does not let be read fails the listing too, by its
//! name, where git names the path as changed: a link whose target is
//! not known is no entry. And such a file is the link for a folder's
//! rules as for the listing: where it stands as a folder's `.gitignore`
//! it states no rules, as a link there states none, so that a folder's
//! own rules are the same on every system, where git, on a system
//! without links, reads the text as rules. The tests of
//! `tests/it/links/taken.rs` and `tests/it/links/rules.rs` hold these.
//!
//! What is not read: nothing is read through a link, so a path with a link
//! among the folders above it is not listed, and a link is named with its
//! target; a submodule, and any nested repository, is named and not
//! entered; nothing of a repository's own folder is a path; a path of the
//! index that does not stand on disk is not listed, whatever a sparse
//! checkout or its skip-worktree bit says of it, and a folder that a
//! sparse index holds in place of its files is none; the assume-unchanged
//! bit is not consulted, since every file that is asked for is read from
//! disk; and no filter is applied, so a file that another filter of git's
//! than its line ends rewrote reads with the bytes on disk. A file whose
//! line ends git wrote anew as it checked it out reads as its object does,
//! as [`held`] says.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
#[cfg(unix)]
use std::io::Read;
use std::path::{Path, PathBuf};

use gix::bstr::ByteSlice;
use ports::{Entry, Ignoring, Stamp, Stands, Token, TreeError, TreePath, lf_ends};

use super::disk::{AT_ONCE, Disk, Found, What};
use super::failure::file;
use super::place::at_most;
use super::rules::Excludes;
use super::walk::Rules;

/// How many bytes a link's target holds at most, wherever the tree is
/// read: one less than the longest path that Linux reads, 4,096 bytes
/// with its end, which is the longest target that a link holds on the
/// systems that this crate is tested on.
pub(crate) const TARGET: usize = 4095;

/// Returns every entry of the working tree, in the order of their paths:
/// the paths of `index` that stand on disk, and the untracked paths that
/// `rules` do not ignore; with the look ahead of the threads that `ahead`
/// starts, where the memory of the tree's folders leaves it anything, as
/// `disk/ahead.rs` says, which changes no entry.
pub(super) fn entries<'pool>(
    index: &gix::index::State,
    rules: &mut dyn Rules,
    disk: &mut Disk,
    stamps: &mut BTreeMap<TreePath, Option<Stamp>>,
    ahead: impl FnOnce() -> Option<&'pool rayon::ThreadPool>,
) -> Result<Vec<Entry>, TreeError> {
    let pool = disk.look_ahead(ahead);
    let listed = listing(index, rules, disk, stamps, pool);
    disk.forget_ahead();
    listed
}

/// Returns every entry of the working tree as [`entries`] does, each path
/// decided in turn, the files of each [`AT_ONCE`] of the index's paths
/// looked at ahead on `ahead`'s threads, where it is given, before they
/// are decided.
fn listing(
    index: &gix::index::State,
    rules: &mut dyn Rules,
    disk: &mut Disk,
    stamps: &mut BTreeMap<TreePath, Option<Stamp>>,
    ahead: Option<&rayon::ThreadPool>,
) -> Result<Vec<Entry>, TreeError> {
    let mut held: BTreeMap<TreePath, Stands> = BTreeMap::new();
    // The index's paths at which a folder stands now: what is beneath one
    // is the walk's to find.
    let mut replaced = BTreeSet::new();
    let mut decide = |path: Result<TreePath, TreeError>, look, disk: &mut Disk| {
        match disk.tracked(&path?, look)? {
            Some(found) if found.what == What::Folder => {
                replaced.insert(found.path);
            }
            Some(found) => hold(&mut held, stamps, found)?,
            None => {}
        }
        Ok::<(), TreeError>(())
    };
    for window in index.entries().chunks(AT_ONCE) {
        // A folder that a sparse index holds in place of its files never
        // stands on disk, and its path, which ends in `/`, is no path.
        let paths = window
            .iter()
            .filter(|tracked| !tracked.mode.is_sparse())
            .map(|tracked| TreePath::new(tracked.path(index).to_vec()));
        match ahead {
            Some(pool) => {
                let paths: Vec<Result<TreePath, TreeError>> = paths.collect();
                let looks = disk.look_at_files(pool, &paths);
                for (path, look) in paths.into_iter().zip(looks) {
                    decide(path, look, disk)?;
                }
            }
            None => {
                for path in paths {
                    decide(path, None, disk)?;
                }
            }
        }
    }
    for found in disk.untracked(&replaced, rules)? {
        hold(&mut held, stamps, found)?;
    }
    Ok(held
        .into_iter()
        .map(|(path, stands)| Entry { path, stands })
        .collect())
}

/// Holds what was found on disk as an entry, under the bytes by which the
/// disk lists it, where it is a file, a link or a nested repository, with
/// a file's stamp in `stamps`, or none where the listing took it from a
/// folder taken from a memory and did not look at it; a path that is held
/// already stays as it is.
fn hold(
    held: &mut BTreeMap<TreePath, Stands>,
    stamps: &mut BTreeMap<TreePath, Option<Stamp>>,
    found: Found,
) -> Result<(), TreeError> {
    let path = TreePath::new(found.path)?;
    if found.what == What::File && !held.contains_key(&path) {
        stamps.insert(path.clone(), found.stamp);
    }
    let stands = match found.what {
        What::File => Stands::File,
        What::Link => Stands::Link(target(&found.place, &path)?),
        What::LinkText => Stands::Link(text(&found.place, &path)?),
        What::Nested => Stands::Nested,
        What::Folder | What::Other => return Ok(()),
    };
    held.entry(path).or_insert(stands);
    Ok(())
}

/// Returns the token of the file at each of `paths`, in their order: the
/// id that git gives the bytes that the file holds, as [`held`] says with
/// `hash` and `index`. Tells `looked` the stamp of each file, as it was
/// looked at before its bytes were read.
pub(super) fn tokens(
    hash: gix::hash::Kind,
    index: &gix::index::State,
    disk: &mut Disk,
    paths: &[TreePath],
    looked: impl Fn(&TreePath, Stamp),
) -> Result<Vec<Token>, TreeError> {
    paths
        .iter()
        .map(|path| {
            let found = disk.stands(path)?;
            if let Some(stamp) = found.as_ref().and_then(|found| found.stamp) {
                looked(path, stamp);
            }
            let bytes = held(hash, index, path, read(&place(found, path)?, path)?);
            gix::objs::compute_hash(hash, gix::objs::Kind::Blob, &bytes)
                .map(|id| Token::new(id.as_bytes()))
                .map_err(|error| file(path, &error))
        })
        .collect()
}

/// Returns what the file at `path` holds, whose bytes on disk are `bytes`:
/// the object that `index` records there, where the file is that one once
/// each CRLF is read as LF ([`lf_ends`]), and otherwise those bytes.
///
/// Git writes the line ends of a text anew as it checks it out, where a
/// setting or an attribute asks for it, and only ever an LF as CRLF: so a
/// clean checkout holds what its commit does, under the same ids. The
/// object is known by its id, which `hash` gives the bytes so read, and is
/// not read itself. No setting and no attribute is, since an answer that
/// changes with who asks cannot be compared: so an edit that writes a
/// file's LF as CRLF, and nothing else, is none until git records it.
pub(super) fn held(
    hash: gix::hash::Kind,
    index: &gix::index::State,
    path: &TreePath,
    bytes: Vec<u8>,
) -> Vec<u8> {
    let Cow::Owned(read) = lf_ends(&bytes) else {
        return bytes;
    };
    let recorded = index.entry_by_path(path.as_bytes().as_bstr());
    let id = gix::objs::compute_hash(hash, gix::objs::Kind::Blob, &read);
    if recorded.is_some_and(|entry| id.is_ok_and(|id| id == entry.id)) {
        read
    } else {
        bytes
    }
}

/// Returns where the file at `path` stands on disk, as `found` says what
/// stands there, whose bytes [`read`] gives, or why it is no file of the
/// working tree: nothing stands there
/// by that exact name, or a folder does, or a folder above it is no plain
/// folder; or a link, a file that holds a link's text or a nested
/// repository stands there.
pub(super) fn place(found: Option<Found>, path: &TreePath) -> Result<PathBuf, TreeError> {
    match found.map(|found| (found.place, found.what)) {
        Some((place, What::File)) => Ok(place),
        Some((_, What::Link | What::LinkText | What::Nested)) => {
            Err(TreeError::NotAFile { path: path.clone() })
        }
        Some((_, What::Folder | What::Other)) | None => {
            Err(TreeError::NoSuchFile { path: path.clone() })
        }
    }
}

/// Returns the bytes of the file at `place`, the file at `path`, as they
/// stand on disk.
pub(super) fn read(place: &Path, path: &TreePath) -> Result<Vec<u8>, TreeError> {
    std::fs::read(place).map_err(|error| file(path, &error))
}

/// Returns the bytes of the file at `path` beneath `top`, the working
/// tree's top held by its handle, where what opens there is the file that
/// a listing looked at, unchanged: opened where the system holds that no
/// part of the path is a link, without waiting for a pipe's other end, and
/// read where its handle says a regular file with the stamp that the
/// listing took, `looked`, its device and record, size, times and mode
/// alike. None where it cannot be opened so, as where a link stands on its
/// way or the system cannot say so, or where its handle says anything
/// else: the path is then found as [`place`] finds it.
///
/// So neither the folders above the file nor the file are looked at by
/// their path again, and nothing is read through a link: a file removed
/// since the listing opens no more, one replaced opens another record, a
/// pipe is no regular file, and a write moves the stamp, save within one
/// tick of the system's clock, as `Stamp` says, where the file is read as
/// it stands all the same.
#[cfg(unix)]
pub(super) fn as_looked(
    top: &handles::Folder,
    path: &TreePath,
    looked: Stamp,
) -> Option<Result<Vec<u8>, TreeError>> {
    let opened = top
        .beneath(gix::path::from_byte_slice(path.as_bytes()).ok()?)
        .ok()?;
    // The listing's stamp is a regular file's: its mode holds what the
    // record is, so a handle with that stamp is a regular file.
    let now = opened.metadata().ok()?;
    if Stamp::of(&now) != looked {
        return None;
    }
    Some(whole(opened, path))
}

/// Returns every byte that `opened`, the file at `path`, gives, or the
/// refusal of its read in the words of [`read`].
#[cfg(unix)]
pub(super) fn whole(mut opened: impl Read, path: &TreePath) -> Result<Vec<u8>, TreeError> {
    let mut bytes = Vec::new();
    let read = opened.read_to_end(&mut bytes);
    read.map(|_| bytes).map_err(|error| file(path, &error))
}

/// Returns the target of the link at `place`, as the link states it.
fn target(place: &Path, path: &TreePath) -> Result<Vec<u8>, TreeError> {
    let target = std::fs::read_link(place).map_err(|error| file(path, &error))?;
    match gix::path::into_bstr(target) {
        Ok(target) => Ok(target.into_owned().into()),
        Err(error) => Err(file(path, &error)),
    }
}

/// Returns the target of the link whose text the file at `place` holds:
/// the file's bytes, as git takes them, where they are [`TARGET`] or
/// fewer.
fn text(place: &Path, path: &TreePath) -> Result<Vec<u8>, TreeError> {
    at_most(place, TARGET).map_err(|error| file(path, &error))
}

/// Returns which rule of `rules`, the rules that stand outside the
/// folders, with each folder's own as `disk` gives them, ignores `path`:
/// the rule that ignores the first folder on its way that a rule ignores,
/// or else the rule that ignores the path itself, read as a file; none
/// where no rule does. Each folder's own rules are taken before what
/// stands in it is asked, as the walk takes them, and a folder that does
/// not stand on disk states none.
///
/// # Errors
///
/// As [`Disk::rules_of`] and as `rules` fail, for a folder on the way.
pub(super) fn ignored(
    rules: &mut Excludes<'_>,
    disk: &mut Disk,
    path: &TreePath,
) -> Result<Option<Ignoring>, TreeError> {
    let parts: Vec<&[u8]> = path.as_bytes().split(|byte| *byte == b'/').collect();
    let mut folder: Vec<u8> = Vec::new();
    for (depth, part) in parts.iter().enumerate() {
        let stated = disk.rules_of(&folder)?;
        let held = disk.fold.path_held(&folder);
        rules.enter(depth, &held, stated.as_deref())?;
        if !folder.is_empty() {
            folder.push(b'/');
        }
        folder.extend_from_slice(part);
        let what = if depth + 1 == parts.len() {
            What::File
        } else {
            What::Folder
        };
        if let Some(rule) = rules.matching(&disk.fold.path_held(&folder), what) {
            return Ok(Some(rule));
        }
    }
    Ok(None)
}
