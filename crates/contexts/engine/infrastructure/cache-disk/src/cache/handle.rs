// SPDX-License-Identifier: MIT OR Apache-2.0
//! The types of the cache on disk: the caches of a folder, and the cache
//! of one tree's place.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use facts::{ContentId, Extractor};
use impact::Recording;
use ports::{Cache, Caches, Extent, GraphKey, Kept, Place, Stamp, Stored, TreePath, nanoseconds};

use super::folder::{
    FOLDERS, GRAPH, NEWEST, PACK, RECORDING, REVISIONS, named, repository, repository_made,
};
use super::graph;
use super::kept::{files_named, kept_most_recent};
use super::newest::{newest, seeded};
use super::opened::{Found, Opened};
use super::pack::{Content, LARGEST, Pack, written};
use super::prune::pruned;
use super::recording::{from_laid, laid};

/// Gives the cache of each tree's place from one folder: a folder for each
/// codec's major and extractor, a folder in it for each repository, and in
/// that a pack for each tree, with the name of the repository's newest.
///
/// A tree's pack is read whole when its cache is given. A tree that has
/// none, or whose pack cannot be read, starts from the facts of its
/// repository's newest pack, by content id alone. A run's write is a whole
/// pack, renamed over the old, and names the tree as its repository's
/// newest, unless the run read a part of the tree's files and the newest
/// names a pack still kept, decided after the prune (`newest.rs`); once a
/// day at most, the prune removes what no run kept for 30 days.
/// Beside each pack, a tree's graph is kept under its key, in a file of
/// its own, read bounded and written whole as a pack is; a graph given
/// refreshes the time of both files once a day, as an unchanged write
/// does, and prunes as a write does, once a day at most. The memory of a
/// tree's folders is kept beside them the same way, as the bytes that the
/// tree gave, and its file's time is refreshed once a day when it is read;
/// and so is a recording of a run, in `<tree>.recording`, laid out under
/// the key that the run gives, so that one kept under another key, or that
/// cannot be read, is none.
///
/// The fixed revisions of a repository share one pack, `revisions.pack`,
/// which holds every path of the last run of one of them with its stamp,
/// and the facts that the run made and that its repository's newest pack
/// does not hold: the cache that it gives reads facts by content id from
/// both, and its write names no newest. The graph of each fixed revision
/// is kept in the folder `revisions`, under the id of its files, read and
/// written as a tree's graph is; a graph read is made the one read most
/// recently, by its file's time, and a write keeps the
/// [`REVISIONS_KEPT`](ports::REVISIONS_KEPT) read most recently and
/// removes the others, in a folder that holds the cache's tag.
///
/// The folder is the user's own: one that another user owns, or that the
/// group or others may write, is not used, and the run reads and writes
/// no cache, as git reads no repository that is not the user's own, since
/// another user could otherwise plant facts that change the answer, with a
/// seal that anyone computes; and so is each folder in it on the way to a
/// repository's, which is opened through no link. Each is opened once and
/// checked by its handle, and each file is read and written relative to
/// the handle that was checked, so that a folder put in the place of one
/// checked is never used. A relative path is not used. The folders above
/// the cache's own are not checked, as git does not check those above a
/// repository.
/// The folder that it makes holds the tag that marks it as a cache, and a
/// folder that it did not make is never pruned.
#[derive(Clone, Debug)]
pub struct DiskCaches {
    /// The folder, where one is known.
    root: Option<PathBuf>,
    /// When the run began, by the system's clock.
    begun: SystemTime,
}

impl DiskCaches {
    /// Returns the caches in `root` for a run that began at `begun`, which
    /// give no cache where no folder is known.
    #[must_use]
    pub const fn new(root: Option<PathBuf>, begun: SystemTime) -> Self {
        Self { root, begun }
    }

    /// Returns the bytes of the file that the last run of the tree at
    /// `place` kept beside its pack for `extractor`, its name ending in
    /// `ending`, and refreshes it: none where none can be read.
    fn beside(&self, place: &Place, extractor: Extractor, ending: &str) -> Option<Vec<u8>> {
        let root = self.root.as_ref()?;
        let Found::Opened(folder) = repository(root, extractor, &named(&place.repository)) else {
            return None;
        };
        let own = format!("{}{ending}", named(&place.tree));
        let bytes = folder.bounded(&own, LARGEST)?;
        folder.refreshed(&own, self.begun);
        Some(bytes)
    }

    /// Keeps `bytes`, which are `what`, beside the pack of the tree at
    /// `place` for `extractor`, in a file whose name ends in `ending`, in
    /// the place of any kept there, and says what the write did.
    fn kept_beside(
        &self,
        place: &Place,
        extractor: Extractor,
        ending: &str,
        bytes: &[u8],
        what: &str,
    ) -> Stored {
        let Some(root) = self.root.as_ref() else {
            return Stored::NotWritten("no folder of the cache is known".to_owned());
        };
        if u64::try_from(bytes.len()).map_or(true, |length| length > LARGEST) {
            return Stored::NotWritten(format!("{what} would be larger than a pack may be"));
        }
        let own = format!("{}{ending}", named(&place.tree));
        let done = repository_made(root, extractor, &named(&place.repository))
            .and_then(|folder| folder.whole(&own, bytes));
        match done {
            Ok(()) => Stored::Written,
            Err(why) => Stored::NotWritten(why),
        }
    }
}

impl Caches for DiskCaches {
    type Cache = DiskCache;

    fn at(&self, place: &Place, extractor: Extractor) -> Option<DiskCache> {
        let root = self.root.clone()?;
        let name = named(&place.repository);
        let folder = match repository(&root, extractor, &name) {
            Found::Opened(folder) => Some(folder),
            Found::Absent => None,
            Found::Refused => return None,
        };
        let tree = named(&place.tree);
        let read = folder
            .as_ref()
            .and_then(|folder| {
                read(folder, &format!("{tree}{PACK}"))
                    .or_else(|| newest(folder).map(Pack::without_paths))
            })
            .unwrap_or_default();
        Some(DiskCache {
            root,
            folder,
            repository: (extractor, name),
            tree,
            read,
            beside: Pack::default(),
            revisions: false,
            begun: self.begun,
            kept: Mutex::default(),
        })
    }

    fn begun(&self) -> i128 {
        nanoseconds(self.begun)
    }

    fn graph(&self, place: &Place, key: &GraphKey) -> Option<Vec<u8>> {
        let root = self.root.as_ref()?;
        let Found::Opened(folder) = repository(root, key.extractor, &named(&place.repository))
        else {
            return None;
        };
        let tree = named(&place.tree);
        let own = format!("{tree}{GRAPH}");
        let graph = graph::read(folder.bounded(&own, LARGEST)?, key)?;
        folder.refreshed(&own, self.begun);
        folder.refreshed(&format!("{tree}{PACK}"), self.begun);
        // A run that takes its graph writes no pack, so it prunes here, once a day at most, as a write does.
        pruned(root, self.begun);
        Some(graph)
    }

    fn keep_graph(&self, place: &Place, key: &GraphKey, graph: &[u8]) -> Stored {
        let Some(root) = self.root.as_ref() else {
            return Stored::NotWritten("no folder of the cache is known".to_owned());
        };
        let bytes = graph::written(key, graph);
        if u64::try_from(bytes.len()).map_or(true, |length| length > LARGEST) {
            return Stored::NotWritten("the graph would be larger than a pack may be".to_owned());
        }
        let own = format!("{}{GRAPH}", named(&place.tree));
        let done = repository_made(root, key.extractor, &named(&place.repository))
            .and_then(|folder| folder.whole(&own, &bytes));
        match done {
            Ok(()) => Stored::Written,
            Err(why) => Stored::NotWritten(why),
        }
    }

    fn folders(&self, place: &Place, extractor: Extractor) -> Option<Vec<u8>> {
        self.beside(place, extractor, FOLDERS)
    }

    fn of_revisions(&self, repository: &Path, extractor: Extractor) -> Option<DiskCache> {
        let root = self.root.clone()?;
        let name = named(repository);
        let folder = match super::folder::repository(&root, extractor, &name) {
            Found::Opened(folder) => Some(folder),
            Found::Absent => None,
            Found::Refused => return None,
        };
        let read = folder
            .as_ref()
            .and_then(|folder| read(folder, &format!("{REVISIONS}{PACK}")))
            .unwrap_or_default();
        let beside = folder
            .as_ref()
            .and_then(newest)
            .map_or_else(Pack::default, Pack::without_paths);
        Some(DiskCache {
            root,
            folder,
            repository: (extractor, name),
            tree: REVISIONS.to_owned(),
            read,
            beside,
            revisions: true,
            begun: self.begun,
            kept: Mutex::default(),
        })
    }

    fn revision_graph(&self, repository: &Path, files: &str, key: &GraphKey) -> Option<Vec<u8>> {
        let root = self.root.as_ref()?;
        if !files_named(files) {
            return None;
        }
        let Found::Opened(folder) =
            super::folder::repository(root, key.extractor, &named(repository))
        else {
            return None;
        };
        let Found::Opened(kept) = folder.below(REVISIONS) else {
            return None;
        };
        let own = format!("{files}{GRAPH}");
        let graph = graph::read(kept.bounded(&own, LARGEST)?, key)?;
        kept.touched(&own, self.begun);
        folder.refreshed(&format!("{REVISIONS}{PACK}"), self.begun);
        // A run that takes its graph writes no pack, so it prunes here, once a day at most, as a write does.
        pruned(root, self.begun);
        Some(graph)
    }

    fn keep_revision_graph(
        &self,
        repository: &Path,
        files: &str,
        key: &GraphKey,
        graph: &[u8],
    ) -> Stored {
        let Some(root) = self.root.as_ref() else {
            return Stored::NotWritten("no folder of the cache is known".to_owned());
        };
        if !files_named(files) {
            return Stored::NotWritten("the id of the files names no file".to_owned());
        }
        let bytes = graph::written(key, graph);
        if u64::try_from(bytes.len()).map_or(true, |length| length > LARGEST) {
            return Stored::NotWritten("the graph would be larger than a pack may be".to_owned());
        }
        let own = format!("{files}{GRAPH}");
        let done = repository_made(root, key.extractor, &named(repository))
            .and_then(|folder| folder.made_below(REVISIONS))
            .and_then(|kept| {
                kept.whole(&own, &bytes)?;
                kept.touched(&own, self.begun);
                kept_most_recent(root, &kept);
                Ok(())
            });
        match done {
            Ok(()) => Stored::Written,
            Err(why) => Stored::NotWritten(why),
        }
    }

    fn keep_folders(&self, place: &Place, extractor: Extractor, folders: &[u8]) -> Stored {
        self.kept_beside(
            place,
            extractor,
            FOLDERS,
            folders,
            "the memory of the folders",
        )
    }

    fn recording(&self, place: &Place, extractor: Extractor, key: &[u8]) -> Option<Recording> {
        from_laid(&self.beside(place, extractor, RECORDING)?, key)
    }

    fn keep_recording(
        &self,
        place: &Place,
        extractor: Extractor,
        key: &[u8],
        recording: &Recording,
    ) -> Stored {
        let bytes = laid(recording, key);
        self.kept_beside(place, extractor, RECORDING, &bytes, "the recording")
    }
}

/// Returns the pack `name` in `folder`, or none where it cannot be read.
fn read(folder: &Opened, name: &str) -> Option<Pack> {
    Pack::read(folder.bounded(name, LARGEST)?)
}

/// Holds what a run keeps: facts by content id, those that it made or none
/// for those kept as read, and each path with its content id and stamp.
#[derive(Debug, Default)]
struct Held {
    /// The facts kept, by content id.
    facts: BTreeMap<Content, Option<Vec<u8>>>,
    /// Each path kept.
    paths: BTreeMap<Vec<u8>, (Content, Option<Stamp>)>,
}

/// Is the cache on disk of one tree's place: its pack as read, and what
/// this run keeps for the next.
///
/// A stamp is trusted as the port says: only where the file's bytes and
/// record were last changed two seconds or more before the run that kept
/// it began, and not after this run began, so that a file written again
/// within one tick of the clock of the stamp's system is read anew.
#[derive(Debug)]
pub struct DiskCache {
    /// The cache's folder.
    root: PathBuf,
    /// The folder of the tree's repository, for its extractor, opened,
    /// where it stood when the cache was given.
    folder: Option<Opened>,
    /// The extractor and the name of the tree's repository, by which a
    /// write makes its folder where none stood.
    repository: (Extractor, String),
    /// The name of the tree's pack, without its ending.
    tree: String,
    /// What was read: the tree's pack, or its repository's newest with no
    /// path, or nothing; for the fixed revisions, their pack.
    read: Pack,
    /// For the fixed revisions, the repository's newest pack with no
    /// path, whose facts are read by content id beside what was read;
    /// empty otherwise.
    beside: Pack,
    /// Whether the cache is that of the fixed revisions, whose write names
    /// no newest.
    revisions: bool,
    /// When the run began.
    begun: SystemTime,
    /// What this run keeps.
    kept: Mutex<Held>,
}

impl DiskCache {
    /// Writes what this run kept, as [`Cache::write`] says, from a run that
    /// read the files of `extent`: its tree is named its repository's
    /// newest where it read them all and the pack is no fixed revisions'.
    fn written(self, extent: Extent) -> Stored {
        let Ok(held) = self.kept.lock() else {
            return Stored::NotWritten("a thread stopped while it kept facts".to_owned());
        };
        let own = format!("{}{PACK}", self.tree);
        let stored = if self.unchanged(&held) {
            if let Some(folder) = &self.folder {
                folder.refreshed(&own, self.begun);
            }
            Stored::Unchanged
        } else {
            let facts: BTreeMap<Content, &[u8]> = held
                .facts
                .iter()
                .filter_map(|(content, made)| {
                    Some((
                        *content,
                        made.as_deref().or_else(|| self.read.facts(content))?,
                    ))
                })
                .collect();
            let Some(bytes) = written(nanoseconds(self.begun), &facts, &held.paths) else {
                return Stored::NotWritten(
                    "the pack would be larger than a pack may be".to_owned(),
                );
            };
            let (extractor, name) = &self.repository;
            let made;
            let folder = match &self.folder {
                Some(folder) => folder,
                None => match repository_made(&self.root, *extractor, name) {
                    Ok(folder) => {
                        made = folder;
                        &made
                    }
                    Err(why) => return Stored::NotWritten(why),
                },
            };
            let done = folder.whole(&own, &bytes).and_then(|()| {
                if self.revisions || extent == Extent::Part {
                    return Ok(());
                }
                folder.whole(NEWEST, self.tree.as_bytes())
            });
            match done {
                Ok(()) => Stored::Written,
                Err(why) => return Stored::NotWritten(why),
            }
        };
        pruned(&self.root, self.begun);
        let (extractor, name) = &self.repository;
        if let (false, Found::Opened(folder)) =
            (self.revisions, repository(&self.root, *extractor, name))
        {
            seeded(&folder, &self.tree);
        }
        stored
    }

    /// Returns the facts kept for `content`, in what was read or, for the
    /// fixed revisions, in the newest pack beside it.
    fn facts(&self, content: &Content) -> Option<&[u8]> {
        self.read
            .facts(content)
            .or_else(|| self.beside.facts(content))
    }

    /// Returns whether `stamp`, kept as `kept`, is trusted.
    fn trusted(&self, kept: Option<Stamp>, stamp: &Stamp) -> bool {
        kept.as_ref() == Some(stamp) && stamp.settled(self.read.begun, nanoseconds(self.begun))
    }

    /// Returns whether what was kept is what was read, and every stamp kept
    /// is trusted, so that writing would change nothing.
    fn unchanged(&self, held: &Held) -> bool {
        let (facts, paths) = self.read.sizes();
        (held.facts.len(), held.paths.len()) == (facts, paths)
            && held
                .facts
                .keys()
                .all(|content| self.read.facts(content).is_some())
            && held.paths.iter().all(|(path, (content, stamp))| {
                self.read.path(path).is_some_and(|(kept, was)| {
                    kept == *content
                        && ((stamp.is_none() && was.is_none())
                            || stamp.as_ref().is_some_and(|stamp| self.trusted(was, stamp)))
                })
            })
    }
}

impl Cache for DiskCache {
    fn by_stamp(&self, path: &TreePath, stamp: &Stamp) -> Option<&[u8]> {
        let (content, kept) = self.read.path(path.as_bytes())?;
        self.trusted(kept, stamp)
            .then(|| self.facts(&content))
            .flatten()
    }

    fn by_content(&self, content: &ContentId) -> Option<&[u8]> {
        self.facts(content.bytes())
    }

    fn keep(&self, path: &TreePath, stamp: Option<Stamp>, content: ContentId, facts: Kept) {
        let content = *content.bytes();
        // Facts that the newest pack holds stay there: the path alone is kept, with their content id.
        let made = match facts {
            Kept::AsRead if self.read.facts(&content).is_some() => Some(None),
            Kept::AsRead if self.beside.facts(&content).is_some() => None,
            Kept::AsRead => return,
            Kept::Made(bytes) => Some(Some(bytes)),
        };
        if let Ok(mut held) = self.kept.lock() {
            if let Some(made) = made {
                held.facts.insert(content, made);
            }
            held.paths
                .insert(path.as_bytes().to_vec(), (content, stamp));
        }
    }

    fn keep_stamped(&self, path: &TreePath, stamp: Stamp) {
        if let Some((content, kept)) = self.read.path(path.as_bytes())
            && self.trusted(kept, &stamp)
        {
            let content = ContentId::from_digest(content);
            self.keep(path, Some(stamp), content, Kept::AsRead);
        }
    }

    fn write(self) -> Stored {
        self.written(Extent::Whole)
    }

    fn write_part(self) -> Stored {
        self.written(Extent::Part)
    }
}
