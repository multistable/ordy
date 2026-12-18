// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of a cache: what stands for the cache on disk in
//! tests.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use facts::{ContentId, Extractor};
use impact::Recording;

use super::graph::{Extent, GraphKey};
use super::kept::{Kept, Stored};
use super::port::{Cache, Caches, REVISIONS_KEPT};
use crate::tree::{Place, Stamp, TreePath, nanoseconds};

/// Holds what was kept of one tree: facts by content id, and each path's
/// stamp, where it was given one, with the content id of its bytes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Held {
    /// The facts kept, as the codec's bytes, by content id.
    facts: BTreeMap<ContentId, Vec<u8>>,
    /// Each path kept, with its stamp and its content id.
    paths: BTreeMap<TreePath, (Option<Stamp>, ContentId)>,
}

/// Holds what every place's last write kept, and which tree of each
/// repository was written last.
#[derive(Debug, Default)]
struct Store {
    /// What was kept of each place, for each extractor, with the start of
    /// the run that wrote it.
    places: BTreeMap<(Place, Extractor), (Held, i128)>,
    /// The tree of each repository that was written last by a run that
    /// read every file, or first by one that read a part where no run read
    /// them all, for each extractor.
    last: BTreeMap<(PathBuf, Extractor), PathBuf>,
    /// The graph that each place's last run kept, with its key.
    graphs: BTreeMap<Place, (GraphKey, Vec<u8>)>,
    /// The memory of its folders that each place's last run kept, for
    /// each extractor.
    folders: BTreeMap<(Place, Extractor), Vec<u8>>,
    /// The recording that each place's last run kept, for each extractor,
    /// with its key.
    recordings: BTreeMap<(Place, Extractor), (Vec<u8>, Recording)>,
    /// What the last run of a fixed revision of each repository kept, for
    /// each extractor, with the start of the run that wrote it.
    revisions: BTreeMap<(PathBuf, Extractor), (Held, i128)>,
    /// The graph kept for each repository's fixed revisions of each id of
    /// their files, with its key and when it was last read or written, by
    /// the count of reads and writes of such graphs.
    revision_graphs: BTreeMap<(PathBuf, String), (GraphKey, Vec<u8>, u64)>,
    /// How many graphs of fixed revisions were read or written.
    touched: u64,
}

impl Store {
    /// Returns the facts of the tree of `repository` that was written last,
    /// for `extractor`, by content id: none where none was written.
    fn newest(&self, repository: &Path, extractor: Extractor) -> BTreeMap<ContentId, Vec<u8>> {
        self.last
            .get(&(repository.to_path_buf(), extractor))
            .and_then(|tree| {
                let place = Place {
                    repository: repository.to_path_buf(),
                    tree: tree.clone(),
                };
                self.places.get(&(place, extractor))
            })
            .map_or_else(BTreeMap::new, |(held, _)| held.facts.clone())
    }

    /// Returns the next count of the reads and writes of graphs of fixed
    /// revisions.
    const fn touch(&mut self) -> u64 {
        self.touched += 1;
        self.touched
    }
}

/// Names where a cache in memory writes: a tree's place, or the fixed
/// revisions of a repository.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Slot {
    /// The place of a tree.
    Place(Place),
    /// The fixed revisions of the repository that the folder names.
    Revisions(PathBuf),
}

/// Holds the caches of every place in memory: what a test states that
/// earlier runs kept, each file's facts, each place's graph, the memory
/// of its folders and the recording that its last run kept.
///
/// Its clones share one store, so a run's write is read by the next run
/// that a clone gives a cache to. A place that no run wrote starts from
/// the facts of the tree of its repository that was written last, the
/// newest, with no stamp. A stamp is trusted as the port says, between
/// the start of the run that kept it and that of the run that asks. The
/// fixed revisions of a repository share one cache, beside its newest
/// tree's facts, and keep the [`REVISIONS_KEPT`] graphs read most
/// recently.
#[derive(Clone, Debug)]
pub struct MemoryCaches {
    /// What every place's last write kept.
    store: Arc<Mutex<Store>>,
    /// The start of the run that these caches are given to, in
    /// nanoseconds since the Unix epoch.
    begun: i128,
}

impl Default for MemoryCaches {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryCaches {
    /// Returns caches that hold nothing, for runs that begin after every
    /// stamp that a test gives, so that each stamp they keep is trusted.
    #[must_use]
    pub fn new() -> Self {
        Self {
            store: Arc::default(),
            begun: i128::MAX,
        }
    }

    /// Returns these caches, sharing their store, for a run that began at
    /// `begun`.
    #[must_use]
    pub fn begun_at(&self, begun: SystemTime) -> Self {
        Self {
            store: Arc::clone(&self.store),
            begun: nanoseconds(begun),
        }
    }
}

impl Caches for MemoryCaches {
    type Cache = MemoryCache;

    fn at(&self, place: &Place, extractor: Extractor) -> Option<MemoryCache> {
        let (read, written) = self.store.lock().map_or_else(
            |_| (Held::default(), 0),
            |store| match store.places.get(&(place.clone(), extractor)) {
                Some((held, written)) => (held.clone(), *written),
                None => store
                    .last
                    .get(&(place.repository.clone(), extractor))
                    .and_then(|tree| {
                        let other = Place {
                            repository: place.repository.clone(),
                            tree: tree.clone(),
                        };
                        store.places.get(&(other, extractor))
                    })
                    .map_or_else(
                        || (Held::default(), 0),
                        |(other, _)| {
                            let facts = other.facts.clone();
                            let paths = BTreeMap::new();
                            (Held { facts, paths }, 0)
                        },
                    ),
            },
        );
        Some(MemoryCache {
            slot: Slot::Place(place.clone()),
            beside: BTreeMap::new(),
            extractor,
            store: Arc::clone(&self.store),
            read,
            written,
            begun: self.begun,
            kept: Mutex::new(Held::default()),
        })
    }

    fn begun(&self) -> i128 {
        self.begun
    }

    fn graph(&self, place: &Place, key: &GraphKey) -> Option<Vec<u8>> {
        let store = self.store.lock().ok()?;
        let (kept, graph) = store.graphs.get(place)?;
        (kept == key).then(|| graph.clone())
    }

    fn keep_graph(&self, place: &Place, key: &GraphKey, graph: &[u8]) -> Stored {
        let Ok(mut store) = self.store.lock() else {
            return Stored::NotWritten("a run stopped while it wrote the store".to_owned());
        };
        store.graphs.insert(place.clone(), (*key, graph.to_vec()));
        Stored::Written
    }

    fn folders(&self, place: &Place, extractor: Extractor) -> Option<Vec<u8>> {
        let store = self.store.lock().ok()?;
        store.folders.get(&(place.clone(), extractor)).cloned()
    }

    fn keep_folders(&self, place: &Place, extractor: Extractor, folders: &[u8]) -> Stored {
        let Ok(mut store) = self.store.lock() else {
            return Stored::NotWritten("a run stopped while it wrote the store".to_owned());
        };
        store
            .folders
            .insert((place.clone(), extractor), folders.to_vec());
        Stored::Written
    }

    fn recording(&self, place: &Place, extractor: Extractor, key: &[u8]) -> Option<Recording> {
        let store = self.store.lock().ok()?;
        let (kept_by, recording) = store.recordings.get(&(place.clone(), extractor))?;
        (kept_by.as_slice() == key).then(|| recording.clone())
    }

    fn keep_recording(
        &self,
        place: &Place,
        extractor: Extractor,
        key: &[u8],
        recording: &Recording,
    ) -> Stored {
        let Ok(mut store) = self.store.lock() else {
            return Stored::NotWritten("a run stopped while it wrote the store".to_owned());
        };
        store.recordings.insert(
            (place.clone(), extractor),
            (key.to_vec(), recording.clone()),
        );
        Stored::Written
    }

    fn of_revisions(&self, repository: &Path, extractor: Extractor) -> Option<MemoryCache> {
        let (read, written, beside) = self.store.lock().map_or_else(
            |_| (Held::default(), 0, BTreeMap::new()),
            |store| {
                let (read, written) = store
                    .revisions
                    .get(&(repository.to_path_buf(), extractor))
                    .cloned()
                    .unwrap_or_default();
                (read, written, store.newest(repository, extractor))
            },
        );
        Some(MemoryCache {
            slot: Slot::Revisions(repository.to_path_buf()),
            beside,
            extractor,
            store: Arc::clone(&self.store),
            read,
            written,
            begun: self.begun,
            kept: Mutex::new(Held::default()),
        })
    }

    fn revision_graph(&self, repository: &Path, files: &str, key: &GraphKey) -> Option<Vec<u8>> {
        let mut store = self.store.lock().ok()?;
        let at = (repository.to_path_buf(), files.to_owned());
        let (kept, _, _) = store.revision_graphs.get(&at)?;
        if kept != key {
            return None;
        }
        let now = store.touch();
        let (_, graph, read) = store.revision_graphs.get_mut(&at)?;
        *read = now;
        Some(graph.clone())
    }

    fn keep_revision_graph(
        &self,
        repository: &Path,
        files: &str,
        key: &GraphKey,
        graph: &[u8],
    ) -> Stored {
        let Ok(mut store) = self.store.lock() else {
            return Stored::NotWritten("a run stopped while it wrote the store".to_owned());
        };
        let now = store.touch();
        let at = (repository.to_path_buf(), files.to_owned());
        store
            .revision_graphs
            .insert(at, (*key, graph.to_vec(), now));
        let mut ages: Vec<(u64, String)> = store
            .revision_graphs
            .iter()
            .filter(|((kept, _), _)| kept == repository)
            .map(|((_, files), (_, _, read))| (*read, files.clone()))
            .collect();
        ages.sort_unstable_by(|one, other| other.cmp(one));
        for (_, files) in ages.into_iter().skip(REVISIONS_KEPT) {
            store
                .revision_graphs
                .remove(&(repository.to_path_buf(), files));
        }
        Stored::Written
    }
}

/// Is the cache in memory of one place, or of a repository's fixed
/// revisions.
#[derive(Debug)]
pub struct MemoryCache {
    /// Where it writes.
    slot: Slot,
    /// The facts of the repository's newest tree, by content id alone,
    /// beside what was read, for a cache of fixed revisions: none for a
    /// place's.
    beside: BTreeMap<ContentId, Vec<u8>>,
    /// The extractor whose facts it holds.
    extractor: Extractor,
    /// The store that its write goes to.
    store: Arc<Mutex<Store>>,
    /// What an earlier run kept, as read.
    read: Held,
    /// The start of the run that wrote what was read.
    written: i128,
    /// The start of this run.
    begun: i128,
    /// What this run keeps.
    kept: Mutex<Held>,
}

impl Cache for MemoryCache {
    fn by_stamp(&self, path: &TreePath, stamp: &Stamp) -> Option<&[u8]> {
        match self.read.paths.get(path) {
            Some((Some(kept), content)) if kept == stamp && self.trusted(stamp) => {
                self.by_content(content)
            }
            Some(_) | None => None,
        }
    }

    fn by_content(&self, content: &ContentId) -> Option<&[u8]> {
        self.read
            .facts
            .get(content)
            .or_else(|| self.beside.get(content))
            .map(Vec::as_slice)
    }

    fn keep(&self, path: &TreePath, stamp: Option<Stamp>, content: ContentId, facts: Kept) {
        let bytes = match facts {
            Kept::AsRead if self.beside.contains_key(&content) => None,
            Kept::AsRead => match self.read.facts.get(&content) {
                Some(bytes) => Some(bytes.clone()),
                None => return,
            },
            Kept::Made(bytes) => Some(bytes),
        };
        if let Ok(mut kept) = self.kept.lock() {
            if let Some(bytes) = bytes {
                kept.facts.insert(content, bytes);
            }
            kept.paths.insert(path.clone(), (stamp, content));
        }
    }

    fn keep_stamped(&self, path: &TreePath, stamp: Stamp) {
        if let Some((Some(kept), content)) = self.read.paths.get(path)
            && *kept == stamp
            && self.trusted(&stamp)
        {
            self.keep(path, Some(stamp), *content, Kept::AsRead);
        }
    }

    fn write(self) -> Stored {
        self.written(Extent::Whole)
    }

    fn write_part(self) -> Stored {
        self.written(Extent::Part)
    }
}

impl MemoryCache {
    /// Writes what this run kept, as [`Cache::write`] says, from a run that
    /// read the files of `extent`: its tree is made the one that a tree of
    /// its repository that no run wrote starts from where it read them all,
    /// or where no tree of its repository was made so.
    fn written(self, extent: Extent) -> Stored {
        let Ok(kept) = self.kept.into_inner() else {
            return Stored::NotWritten("a thread stopped while it kept facts".to_owned());
        };
        let (written, begun) = (self.written, self.begun);
        let settled = kept.paths.values().all(|(stamp, _)| {
            stamp
                .as_ref()
                .is_none_or(|stamp| stamp.settled(written, begun))
        });
        if kept == self.read && settled {
            return Stored::Unchanged;
        }
        let Ok(mut store) = self.store.lock() else {
            return Stored::NotWritten("a run stopped while it wrote the store".to_owned());
        };
        match self.slot {
            Slot::Place(place) => {
                let (repository, tree) = (place.repository.clone(), place.tree.clone());
                store
                    .places
                    .insert((place, self.extractor), (kept, self.begun));
                let last = (repository, self.extractor);
                if extent == Extent::Whole || !store.last.contains_key(&last) {
                    store.last.insert(last, tree);
                }
            }
            Slot::Revisions(repository) => {
                store
                    .revisions
                    .insert((repository, self.extractor), (kept, self.begun));
            }
        }
        Stored::Written
    }

    /// Returns whether a stamp kept by the run that wrote what was read is
    /// trusted by this one.
    const fn trusted(&self, stamp: &Stamp) -> bool {
        stamp.settled(self.written, self.begun)
    }
}
