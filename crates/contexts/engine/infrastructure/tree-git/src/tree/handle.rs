// SPDX-License-Identifier: MIT OR Apache-2.0
//! The type of a repository's tree.

use std::collections::BTreeMap;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError, RwLock};

use encoded::Writer;
use gix::bstr::ByteSlice;
use ports::{
    Changes, Entry, Ignoring, Moved, Place, Revision, Stamp, Token, Tree, TreeError, TreePath,
};

use super::disk::{Disk, Links, looked};
use super::failure::unreadable;
use super::fold::Fold;
use super::index;
use super::nested;
use super::rules::{self, Excludes};
use super::working;

/// Is the working tree of a repository, read from its index and the disk.
///
/// A tree is one reading. The index is read when the tree is made, from
/// the place that `index.rs` judges, with
/// the exclude rules that stand outside the working tree's folders, and
/// which names a folder lists is remembered from the tree's first look at
/// that folder, with whether it was then a nested repository, so that a
/// caller that lists the tree and then reads its files one by one lists
/// no folder twice. Every path that the tree lists
/// or reads is found through those names: a path that the tree lists is
/// one that it reads, and a name that reached a folder after the tree
/// looked there is no path of it, in a second listing as in a read. The
/// next tree, which
/// [`Repository::working_tree`](super::Repository::working_tree) gives,
/// finds it. A folder's own exclude rules are read at each listing from
/// the file that the folder listed as its `.gitignore` when the tree
/// first looked: rules written to a folder after that are the next
/// tree's. What stands at a name is looked at when it is asked for, and
/// so are the folders above it and a file's bytes: a file that changed
/// since the tree was made is read as it stands, one that is gone is
/// listed no longer, and a folder that became a link is passed no longer.
///
/// So two working trees of one repository give the same bytes for a path,
/// whenever each was made: a file that was edited between the two is told
/// as changed by neither, and they differ only by a name that reached or
/// left a folder after the first had looked there. What changed in a
/// folder since an earlier run is told by the tokens that the run
/// recorded, and not by a comparison of two working trees; the working
/// trees of two repositories are compared as any two trees are.
///
/// A file's token is the id that git gives its bytes as they stand on
/// disk, with no filter applied, which costs one read of the file. Such a
/// token is as strong as git's own ids of its objects, and decides only
/// whether a file changed: what is known of a file is kept under the
/// content id of its bytes. A nested tree's token is the commit that its
/// own repository stands at, as `commit` of `nested.rs` says, read when it
/// is asked.
///
/// The tree stands at its repository's common folder, the one that git
/// keeps for all its worktrees, and at its top, each as the system writes
/// it with no link in it. A file's stamp is what the system said of it
/// when the listing looked at it; for a file that the listing took from a
/// folder taken from a memory, what the system says of its path when the
/// stamp is first asked, once, outside the tree's memory of the disk, so
/// that stamps are asked side by side, and trusted by the stamp's own
/// device and record, which name the file's record whatever way led to it;
/// and for a file that no listing held, what the folders' names find when
/// it is asked.
///
/// A tree given the memory of its folders that an earlier run of its place
/// kept, by [`Tree::recall`], takes from it each folder whose stamp is the
/// same, and settled, and lists through it what a tree given none lists;
/// [`Tree::memory`] gives the memory of this listing's folders, where one
/// was read anew.
///
/// A tree answers several threads at once. A file that the last listing
/// looked at is read from what that listing saw, which the listing builds
/// whole and readers only read, so that no reader waits on another: it is
/// opened beneath the top, held by its handle since the tree was made,
/// where the system itself holds that no part of its path is a link, as
/// Linux does, and macOS from macOS 11, and without waiting, and its bytes
/// are read through that handle where it gives a regular file with the
/// stamp that the listing took, as `as_looked` of `working.rs` says. So
/// neither the file nor a folder above it is looked at again by its path.
/// Any other file, and one whose way now passes a link or whose stamp
/// moved, is found as any other path is: in the tree's memory of the disk,
/// one request at a time, the bytes read outside it. A top moved since the
/// tree was made is read where it went.
///
/// A listing is one request, and decides each path in turn; it looks at
/// and reads the folders that hold the index's paths, and looks at the
/// index's files, ahead on the tree's own threads, as many as the tree was
/// made with and eight at most, since past that a listing's wall falls
/// little while each thread more costs the system's time, started at its
/// first listing and kept for the next, as `disk/ahead.rs` says. A first
/// listing reads ahead; a remembered tree is listed as it stands, on the
/// listing's thread; and on one thread nothing is read ahead. How many
/// threads read ahead changes no entry, no stamp and no memory.
pub struct GitTree {
    /// How the repository names its objects, which a token is made by.
    hash: gix::hash::Kind,
    /// The repository's folder of objects, with the objects that stand
    /// for others, which a listing opens where it enters a folder whose
    /// rules a sparse checkout left off the disk.
    objects: (PathBuf, Vec<(gix::ObjectId, gix::ObjectId)>),
    /// The repository's index, as it stood when the tree was made.
    index: gix::index::File,
    /// The exclude rules that stand outside the working tree's folders,
    /// as they stood when the tree was made.
    rules: gix::ignore::Search,
    /// The bytes of the rules outside the folders, each after its name
    /// and its length, with which [`Tree::rules_read`] starts.
    outside: Vec<u8>,
    /// The bytes of the rules that the last listing read, as
    /// [`Tree::rules_read`] gives them: none where no listing was asked,
    /// and as [`material`] gives them otherwise.
    read: Mutex<Vec<u8>>,
    /// Which spellings of a name the repository holds to be one.
    fold: Fold,
    /// What says of a file that it may be run.
    marks: Marks,
    /// Where the tree stands.
    place: Place,
    /// What the last listing saw of each file that it holds, by its path:
    /// built whole by a listing, and only read until the next listing
    /// replaces it.
    seen: RwLock<BTreeMap<TreePath, Seen>>,
    /// The folder that the working tree stands in.
    top: PathBuf,
    /// How many repositories the tree was reached through, each nested in
    /// the one before: none for a tree that a caller asked for.
    within: usize,
    /// What the tree remembers of the disk's folders, one request at a
    /// time.
    disk: Mutex<Disk>,
    /// How many threads a listing reads ahead on.
    threads: NonZeroUsize,
    /// The threads that a listing reads ahead on, once the first listing
    /// has started them: none on one thread, or where the system gave none.
    ahead: OnceLock<Option<rayon::ThreadPool>>,
    /// The top folder, held by its handle from when the tree was made:
    /// none where it could not be opened.
    #[cfg(unix)]
    held: Option<handles::Folder>,
}

/// Names what says of a file of a working tree that it may be run, as git
/// reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Marks {
    /// The file's own mode on the disk: the bit of its owner.
    OfTheDisk,
    /// The mode at which the index records the file, and none for a file
    /// that it does not hold: where the repository's own `core.fileMode` is
    /// false, or the system keeps no such bit.
    OfTheIndex,
}

/// The bit of a mode on the disk that says that a file's owner may run it.
const OWNER_RUNS: u32 = 0o100;

/// Says what a listing saw of a file that it holds.
enum Seen {
    /// The listing looked at the file, through the names of the folders
    /// above it: what the system said of it then.
    Looked(Stamp),
    /// The listing took the file from a folder taken from a memory, and
    /// did not look at it: what the system says of its path when its
    /// stamp is first asked or its token read, once, which no read trusts,
    /// since that look may pass no folder's names.
    Recalled(OnceLock<Stamp>),
}

impl Seen {
    /// Returns what a listing saw of a file whose stamp it took, `stamp`,
    /// none where it took the file from a memory.
    fn of(stamp: Option<Stamp>) -> Self {
        stamp.map_or_else(|| Self::Recalled(OnceLock::new()), Self::Looked)
    }
}

impl GitTree {
    /// Returns the working tree of `repository`, which stands in the
    /// folder `top`, folds names as `fold` says, and ignores what the file
    /// `stated` names, a path from the top, where the way to it stays
    /// under the top, beside what its own files name, in which a link
    /// stands as `links` says and a file may be run as `marks` says, and
    /// whose listing reads ahead on `threads` threads.
    pub(super) fn working(
        repository: &gix::Repository,
        top: PathBuf,
        fold: Fold,
        stated: Option<&Path>,
        (links, marks): (Links, Marks),
        threads: NonZeroUsize,
    ) -> Result<Self, TreeError> {
        let index = index::judged(repository)?;
        let (rules, outside) = rules::outside(repository, &top, stated)?;
        let written =
            |folder: &Path| std::fs::canonicalize(folder).unwrap_or_else(|_| folder.to_path_buf());
        let place = Place {
            repository: written(repository.common_dir()),
            tree: written(&top),
        };
        let disk = Mutex::new(Disk::under(top.clone(), fold, &index, links));
        Ok(Self {
            #[cfg(unix)]
            held: handles::Folder::at(&top).ok(),
            top,
            within: 0,
            place,
            seen: RwLock::default(),
            hash: repository.object_hash(),
            objects: (
                repository.objects.store_ref().path().to_path_buf(),
                repository.objects.store_ref().replacements().collect(),
            ),
            index,
            rules,
            outside,
            read: Mutex::default(),
            fold,
            marks,
            disk,
            threads,
            ahead: OnceLock::new(),
        })
    }

    /// Returns the same tree, as one reached through `within` repositories.
    pub(super) const fn within(mut self, within: usize) -> Self {
        self.within = within;
        self
    }

    /// Returns the threads that a listing reads ahead on, started at the
    /// first listing as [`started`] starts them.
    fn ahead(&self) -> Option<&rayon::ThreadPool> {
        self.ahead.get_or_init(|| started(self.threads)).as_ref()
    }

    /// Returns what `asked` gives with the rules of one listing, those
    /// outside the folders to start with, and the disk.
    ///
    /// The rules of a folder that a sparse checkout left off the disk are
    /// read when a folder is entered, and of no other folder; the index
    /// says which, and the objects are opened for the first of them, on
    /// this thread, so that a listing with none opens no object.
    fn with_rules<T>(
        &self,
        asked: impl FnOnce(&mut Excludes<'_>, &mut Disk) -> Result<T, TreeError>,
    ) -> Result<T, TreeError> {
        let objects = std::cell::OnceCell::new();
        let left_off = |file: &[u8]| {
            rules::read_left_off(&self.index, file, &objects, || {
                let (folder, replaced) = &self.objects;
                gix::odb::at_opts(
                    folder.clone(),
                    self.hash,
                    replaced.iter().copied(),
                    gix::odb::store::init::Options::default(),
                )
            })
        };
        let mut rules = Excludes::over(&left_off, &self.rules, self.fold);
        asked(&mut rules, &mut *self.disk()?)
    }

    /// Returns the tree's memory of the disk, for one request, once the
    /// request before it is done.
    fn disk(&self) -> Result<MutexGuard<'_, Disk>, TreeError> {
        let mut disk = self
            .disk
            .lock()
            .map_err(|error| unreadable("The working tree", &error))?;
        disk.afresh();
        Ok(disk)
    }

    /// Returns the bytes of the file at `path` where the last listing
    /// looked at it and the file that opens there beneath the top is that
    /// one, unchanged, as [`working::as_looked`] says; none otherwise, and
    /// on a system other than Unix, where they are found as for any path.
    /// What the listing saw is let go before the file is opened.
    fn as_listed(&self, path: &TreePath) -> Option<Result<Vec<u8>, TreeError>> {
        let looked = match self.seen.read().ok()?.get(path)? {
            Seen::Looked(stamp) => *stamp,
            Seen::Recalled(_) => return None,
        };
        #[cfg(unix)]
        return working::as_looked(self.held.as_ref()?, path, looked);
        #[cfg(not(unix))]
        {
            let _ = looked;
            None
        }
    }

    /// Returns the stamp of the file at `path` that a listing took from a
    /// memory, `asked`, asked of its path once, outside the tree's memory
    /// of the disk, so that stamps are asked side by side: the stamp's
    /// device and record name the file it was taken of.
    fn asked(&self, path: &TreePath, asked: &OnceLock<Stamp>) -> Option<Stamp> {
        if let Some(stamp) = asked.get() {
            return Some(*stamp);
        }
        let place = self
            .top
            .join(gix::path::from_byte_slice(path.as_bytes()).ok()?);
        let metadata = looked(&place, path.as_bytes()).ok()??;
        let stamp = metadata.is_file().then(|| Stamp::of(&metadata))?;
        Some(*asked.get_or_init(|| stamp))
    }
}

impl Tree for GitTree {
    fn revision(&self) -> Revision {
        Revision::Working
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        let mut stamps = BTreeMap::new();
        let (entries, stated) = self.with_rules(|rules, disk| {
            let entries = working::entries(&self.index, rules, disk, &mut stamps, || self.ahead())?;
            Ok((entries, rules.take_read()))
        })?;
        let read = material(self.hash, &self.outside, &stated)?;
        let seen = stamps
            .into_iter()
            .map(|(path, stamp)| (path, Seen::of(stamp)))
            .collect();
        if let Ok(mut kept) = self.seen.write() {
            *kept = seen;
        }
        if let Ok(mut kept) = self.read.lock() {
            *kept = read;
        }
        Ok(entries)
    }

    fn ignored(&self, path: &TreePath) -> Result<Option<Ignoring>, TreeError> {
        self.with_rules(|rules, disk| working::ignored(rules, disk, path))
    }

    fn rules_read(&self) -> Vec<u8> {
        self.read
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn tokens(&self, paths: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        // A file taken from a memory is looked at here at the latest, so its
        // stamp is kept, and no question of its mode looks again.
        let seen = self.seen.read().ok();
        let looked = |path: &TreePath, stamp: Stamp| {
            if let Some(Seen::Recalled(asked)) = seen.as_ref().and_then(|seen| seen.get(path)) {
                asked.get_or_init(|| stamp);
            }
        };
        working::tokens(self.hash, &self.index, &mut *self.disk()?, paths, looked)
    }

    fn nested(&self, path: &TreePath) -> Option<Token> {
        let recorded = self.index.entry_by_path(path.as_bytes().as_bstr());
        let recorded = recorded.filter(|entry| entry.mode == gix::index::entry::Mode::COMMIT);
        let pinned = recorded.map(|entry| Token::new(entry.id.to_string()));
        let place = gix::path::from_byte_slice(path.as_bytes()).ok()?;
        nested::commit(&self.top, &self.top.join(place), pinned, self.within)
    }

    fn executable(&self, path: &TreePath) -> bool {
        match self.marks {
            Marks::OfTheDisk => self
                .stamp(path)
                .is_some_and(|stamp| stamp.mode & OWNER_RUNS != 0),
            Marks::OfTheIndex => {
                let recorded = self.index.entry_by_path(path.as_bytes().as_bstr());
                recorded.is_some_and(|it| it.mode == gix::index::entry::Mode::FILE_EXECUTABLE)
            }
        }
    }

    fn bytes(&self, path: &TreePath) -> Result<Vec<u8>, TreeError> {
        let bytes = if let Some(read) = self.as_listed(path) {
            read?
        } else {
            // The memory of the disk is let go before the bytes are read.
            let found = self.disk()?.stands(path)?;
            working::read(&working::place(found, path)?, path)?
        };
        Ok(working::held(self.hash, &self.index, path, bytes))
    }

    fn place(&self) -> Option<Place> {
        Some(self.place.clone())
    }

    /// Gives what the system says of the file, and nothing of the index:
    /// where the index records a file anew with other line ends alone, the
    /// stamp stays, though the file then holds other bytes. What an earlier
    /// run kept under it is of the same text, which a parser reads alike.
    fn stamp(&self, path: &TreePath) -> Option<Stamp> {
        {
            let seen = self.seen.read().ok()?;
            match seen.get(path) {
                Some(Seen::Looked(stamp)) => return Some(*stamp),
                Some(Seen::Recalled(asked)) => return self.asked(path, asked),
                None => {}
            }
        }
        self.disk().ok()?.stands(path).ok()??.stamp
    }

    fn recall(&self, memory: &[u8], begun: i128) {
        if let Ok(mut disk) = self.disk.lock() {
            disk.recall(memory, begun);
        }
    }

    fn memory(&self, begun: i128) -> Option<Vec<u8>> {
        self.disk.lock().ok()?.memory(begun)
    }

    /// Pairs the files that left a path of `base`, a tree of the same
    /// repository, with those that reached one of this tree as git's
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

/// The most threads that a listing reads ahead on: past eight, the wall of
/// a listing of tens of thousands of files falls little.
pub(super) const AHEAD: usize = 8;

/// Returns the threads that a listing of a tree made with `threads`
/// threads reads ahead on: as many, and [`AHEAD`] at most; none for one
/// thread, or where the system gives none, and the listing then reads
/// nothing ahead.
pub(super) fn started(threads: NonZeroUsize) -> Option<rayon::ThreadPool> {
    let threads = threads.get().min(AHEAD);
    (threads > 1)
        .then(|| {
            rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .ok()
        })
        .flatten()
}

/// Returns the bytes of the rules that a listing read, as
/// [`Tree::rules_read`] gives them: `outside`, the rules outside the
/// folders, then how many folders' own files of rules `stated` holds, and
/// each one's path and token, the id that git gives its bytes by the
/// object hash `hash`, in the order of their paths.
///
/// # Errors
///
/// [`TreeError::Unreadable`], where the git library gives no id of a
/// file's bytes.
fn material(
    hash: gix::hash::Kind,
    outside: &[u8],
    stated: &[(Vec<u8>, Vec<u8>)],
) -> Result<Vec<u8>, TreeError> {
    let mut material = Writer::default();
    material.run(outside);
    material.count(stated.len());
    for (path, bytes) in stated {
        let token = gix::objs::compute_hash(hash, gix::objs::Kind::Blob, bytes)
            .map_err(|error| unreadable("A folder's exclude rules", &error))?;
        material.run(path);
        material.run(token.as_bytes());
    }
    Ok(material.into_bytes())
}
