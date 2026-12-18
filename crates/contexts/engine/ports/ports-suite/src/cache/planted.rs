// SPDX-License-Identifier: MIT OR Apache-2.0
//! The caches that lie, each in one way, which the checks' own tests hold
//! them to; with no lie, one keeps as the in-memory form does, and stands
//! for a store that the outside can damage or close to writing.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::ThreadId;
use std::time::SystemTime;

use facts::{ContentId, Extractor};
use impact::{Ran, Recorded, Recording};
use ports::{
    Cache, Caches, Extent, GraphKey, Kept, Place, SETTLED, Stamp, Stored, TreePath, nanoseconds,
};

pub(super) use super::lie::Lie;

/// Holds what was kept of one place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Held {
    /// The facts kept, by content id.
    facts: BTreeMap<ContentId, Vec<u8>>,
    /// Each path kept, with its stamp and its content id.
    paths: BTreeMap<TreePath, (Option<Stamp>, ContentId)>,
}

/// A recording kept, with the key that it was kept under.
type Keyed = (Vec<u8>, Recording);

/// Holds every place's last write, in the order written.
#[derive(Debug, Default)]
struct Store {
    /// What was kept of each place, by its repository, tree and extractor,
    /// with the start of the run that wrote it.
    places: BTreeMap<(PathBuf, PathBuf, Option<Extractor>), (Held, i128)>,
    /// The places in the order written, each once, the newest last.
    written: Vec<(PathBuf, PathBuf, Option<Extractor>)>,
    /// The graph kept for each place, by its repository and tree, with its
    /// key.
    graphs: BTreeMap<(PathBuf, PathBuf), (GraphKey, Vec<u8>)>,
    /// The memory of its folders kept for each place, by its repository,
    /// tree and extractor.
    folders: BTreeMap<(PathBuf, PathBuf, Option<Extractor>), Vec<u8>>,
    /// The recording kept for each place, by its repository, tree and
    /// extractor, with its key.
    recordings: BTreeMap<(PathBuf, PathBuf, Option<Extractor>), Keyed>,
}

/// Holds the caches that lie in one way, and whether the store is damaged
/// or closed to writing.
#[derive(Clone, Debug)]
pub(super) struct Planted {
    /// How it lies.
    lie: Lie,
    /// Every place's last write.
    store: Arc<Mutex<Store>>,
    /// Whether what was written is damaged.
    damaged: Arc<AtomicBool>,
    /// Whether the store is closed to writing.
    closed: Arc<AtomicBool>,
    /// The start of the run that these caches are given to.
    begun: i128,
}

/// Returns caches that lie as `lie` says.
pub(super) fn planted(lie: Lie) -> Planted {
    Planted {
        lie,
        store: Arc::default(),
        damaged: Arc::default(),
        closed: Arc::default(),
        begun: i128::MAX,
    }
}

impl Planted {
    /// Returns these caches, sharing their store, for a run that began at
    /// `begun`.
    pub(super) fn begun_at(&self, begun: SystemTime) -> Self {
        Self {
            begun: nanoseconds(begun),
            ..self.clone()
        }
    }

    /// Damages what was written.
    pub(super) fn damage(&self) {
        self.damaged.store(true, Ordering::SeqCst);
    }

    /// Closes the store to writing.
    pub(super) fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
    }

    /// Returns the key of `place` for `extractor`.
    fn key(&self, place: &Place, extractor: Extractor) -> (PathBuf, PathBuf, Option<Extractor>) {
        let extractor = (self.lie != Lie::IgnoresTheExtractor).then_some(extractor);
        (place.repository.clone(), place.tree.clone(), extractor)
    }

    /// Returns what a run of the place under `key` reads, with the start
    /// of the run that wrote it.
    fn read(&self, key: &(PathBuf, PathBuf, Option<Extractor>)) -> (Held, i128) {
        if self.damaged.load(Ordering::SeqCst) && self.lie != Lie::ReadsDamage {
            return (Held::default(), 0);
        }
        let Ok(store) = self.store.lock() else {
            return (Held::default(), 0);
        };
        if let Some((held, written)) = store.places.get(key) {
            return (held.clone(), *written);
        }
        let ours = |written: &&(PathBuf, PathBuf, Option<Extractor>)| {
            (self.lie == Lie::SeedsFromAnyRepository || written.0 == key.0) && written.2 == key.2
        };
        let mut candidates = store.written.iter().filter(ours);
        let seed = if self.lie == Lie::SeedsFromTheOldest {
            candidates.next()
        } else {
            candidates.next_back()
        };
        let Some((seed, written)) = seed.and_then(|seed| store.places.get(seed)) else {
            return (Held::default(), 0);
        };
        let paths = if self.lie == Lie::SeedsStamps {
            seed.paths.clone()
        } else {
            BTreeMap::new()
        };
        let mut facts = seed.facts.clone();
        if self.lie == Lie::StartsTreesFromEveryTree {
            let every = store.places.iter().filter(|(place, _)| ours(place));
            facts.extend(every.flat_map(|(_, (held, _))| held.facts.clone()));
        }
        (Held { facts, paths }, *written)
    }
}

impl Caches for Planted {
    type Cache = PlantedCache;

    fn at(&self, place: &Place, extractor: Extractor) -> Option<PlantedCache> {
        let key = self.key(place, extractor);
        let (read, written) = self.read(&key);
        Some(PlantedCache {
            read,
            written,
            caches: self.clone(),
            key,
            made_on: std::thread::current().id(),
            kept: Mutex::default(),
        })
    }

    fn begun(&self) -> i128 {
        self.begun
    }

    fn graph(&self, place: &Place, key: &GraphKey) -> Option<Vec<u8>> {
        if self.damaged.load(Ordering::SeqCst) && self.lie != Lie::ReadsDamage {
            return None;
        }
        let store = self.store.lock().ok()?;
        let (kept, graph) = store.graphs.get(&self.graph_at(place))?;
        let extent_aside = (kept.extractor, kept.context) == (key.extractor, key.context);
        let lies = self.lie == Lie::IgnoresTheGraphKey
            || (self.lie == Lie::IgnoresTheExtent && extent_aside);
        (kept == key || lies).then(|| graph.clone())
    }

    fn keep_graph(&self, place: &Place, key: &GraphKey, graph: &[u8]) -> Stored {
        if self.closed.load(Ordering::SeqCst) {
            if self.lie == Lie::DropsWhenClosed {
                self.store.lock().map(|mut store| store.graphs.clear()).ok();
            }
            if self.lie == Lie::SaysWrittenWhenClosed {
                return Stored::Written;
            }
            return Stored::NotWritten("the store is closed to writing".to_owned());
        }
        if self.lie == Lie::ForgetsGraphs {
            return Stored::Written;
        }
        if self.lie != Lie::StaysDamaged {
            self.damaged.store(false, Ordering::SeqCst);
        }
        let Ok(mut store) = self.store.lock() else {
            return Stored::NotWritten("a run stopped".to_owned());
        };
        store
            .graphs
            .insert(self.graph_at(place), (*key, graph.to_vec()));
        Stored::Written
    }

    fn folders(&self, place: &Place, extractor: Extractor) -> Option<Vec<u8>> {
        if self.damaged.load(Ordering::SeqCst) && self.lie != Lie::ReadsDamage {
            return None;
        }
        let store = self.store.lock().ok()?;
        store
            .folders
            .get(&self.folders_at(place, extractor))
            .cloned()
    }

    fn keep_folders(&self, place: &Place, extractor: Extractor, folders: &[u8]) -> Stored {
        if self.closed.load(Ordering::SeqCst) {
            if self.lie == Lie::DropsWhenClosed {
                self.store
                    .lock()
                    .map(|mut store| store.folders.clear())
                    .ok();
            }
            if self.lie == Lie::SaysWrittenWhenClosed {
                return Stored::Written;
            }
            return Stored::NotWritten("the store is closed to writing".to_owned());
        }
        if self.lie == Lie::ForgetsFolders {
            return Stored::Written;
        }
        if self.lie != Lie::StaysDamaged {
            self.damaged.store(false, Ordering::SeqCst);
        }
        let Ok(mut store) = self.store.lock() else {
            return Stored::NotWritten("a run stopped".to_owned());
        };
        store
            .folders
            .insert(self.folders_at(place, extractor), folders.to_vec());
        Stored::Written
    }

    fn recording(&self, place: &Place, extractor: Extractor, key: &[u8]) -> Option<Recording> {
        let store = self.store.lock().ok()?;
        let at = self.recording_at(place, extractor);
        if self.lie == Lie::RecordingsWhereNoneWasKept && !store.recordings.contains_key(&at) {
            let recorded = Recorded {
                name: "none was kept".to_owned(),
                revision: String::new(),
                ran: Ran::Part,
                actors: Vec::new(),
            };
            return Some(Recording::new(recorded, []));
        }
        let (kept_by, recording) = store.recordings.get(&at)?;
        let any = self.lie == Lie::RecordingsOfAnyKey;
        (any || kept_by.as_slice() == key).then(|| recording.clone())
    }

    fn keep_recording(
        &self,
        place: &Place,
        extractor: Extractor,
        key: &[u8],
        recording: &Recording,
    ) -> Stored {
        if self.lie == Lie::ForgetsRecordings {
            return Stored::Written;
        }
        let Ok(mut store) = self.store.lock() else {
            return Stored::NotWritten("a run stopped".to_owned());
        };
        let at = self.recording_at(place, extractor);
        if self.lie == Lie::KeepsTheFirstRecording && store.recordings.contains_key(&at) {
            return Stored::Written;
        }
        store
            .recordings
            .insert(at, (key.to_vec(), recording.clone()));
        Stored::Written
    }
}

impl Planted {
    /// Returns where the recording of `place` is kept for `extractor`: by
    /// its repository, its tree and the extractor, or, where it lies so, by
    /// its repository alone or with no extractor.
    fn recording_at(
        &self,
        place: &Place,
        extractor: Extractor,
    ) -> (PathBuf, PathBuf, Option<Extractor>) {
        let tree = if self.lie == Lie::KeepsRecordingsByRepository {
            PathBuf::new()
        } else {
            place.tree.clone()
        };
        let extractor = (self.lie != Lie::RecordingsOfAnyExtractor).then_some(extractor);
        (place.repository.clone(), tree, extractor)
    }

    /// Returns where the memory of the folders of `place` is kept for
    /// `extractor`: by its repository, its tree and the extractor, or,
    /// where it lies so, by its repository alone or with no extractor.
    fn folders_at(
        &self,
        place: &Place,
        extractor: Extractor,
    ) -> (PathBuf, PathBuf, Option<Extractor>) {
        let tree = if self.lie == Lie::KeepsFoldersByRepository {
            PathBuf::new()
        } else {
            place.tree.clone()
        };
        let extractor = (self.lie != Lie::FoldersOfAnyExtractor).then_some(extractor);
        (place.repository.clone(), tree, extractor)
    }

    /// Returns where the graph of `place` is kept: by its repository and
    /// its tree, or, where it lies so, by its repository alone.
    fn graph_at(&self, place: &Place) -> (PathBuf, PathBuf) {
        let tree = if self.lie == Lie::KeepsGraphsByRepository {
            PathBuf::new()
        } else {
            place.tree.clone()
        };
        (place.repository.clone(), tree)
    }
}

/// Is the cache of one place, lying as its caches do.
#[derive(Debug)]
pub(super) struct PlantedCache {
    /// The caches that gave it.
    caches: Planted,
    /// Its place's key.
    key: (PathBuf, PathBuf, Option<Extractor>),
    /// What was read.
    read: Held,
    /// The start of the run that wrote what was read.
    written: i128,
    /// The thread that made it.
    made_on: ThreadId,
    /// What this run keeps.
    kept: Mutex<Held>,
}

impl PlantedCache {
    /// Returns the facts kept by this run for `content`, where it reads back
    /// its own keeps.
    fn own(&self, content: &ContentId) -> Option<Vec<u8>> {
        let kept = self.kept.lock().ok()?;
        kept.facts.get(content).cloned()
    }

    /// Returns whether a stamp kept by the run that wrote what was read is
    /// trusted by this one.
    const fn trusted(&self, stamp: &Stamp) -> bool {
        trusts(self.caches.lie, self.written, self.caches.begun, stamp)
    }
}

impl Cache for PlantedCache {
    fn by_stamp(&self, path: &TreePath, stamp: &Stamp) -> Option<&[u8]> {
        if self.caches.lie == Lie::IgnoresThePath {
            let mut paths = self.read.paths.values();
            let found = paths.find(|(kept, _)| kept.as_ref() == Some(stamp));
            return found.and_then(|(_, content)| self.by_content(content));
        }
        match self.read.paths.get(path) {
            Some((Some(kept), content))
                if (kept == stamp && self.trusted(stamp))
                    || self.caches.lie == Lie::TrustsAnyStamp =>
            {
                self.by_content(content)
            }
            Some(_) | None => None,
        }
    }

    fn by_content(&self, content: &ContentId) -> Option<&[u8]> {
        if self.caches.lie == Lie::ReadsBackItsOwnKeeps && self.own(content).is_some() {
            // What the run kept is given back by leaking it, as this lie does.
            return self.own(content).map(|facts| &*facts.leak());
        }
        self.read.facts.get(content).map(Vec::as_slice)
    }

    fn keep(&self, path: &TreePath, stamp: Option<Stamp>, content: ContentId, facts: Kept) {
        if self.caches.lie == Lie::KeepsOnlyItsOwnThread
            && std::thread::current().id() != self.made_on
        {
            return;
        }
        let facts = match facts {
            Kept::AsRead => self.read.facts.get(&content).cloned(),
            Kept::Made(bytes) => Some(bytes),
        };
        if let (Some(facts), Ok(mut kept)) = (facts, self.kept.lock()) {
            kept.facts.insert(content, facts);
            kept.paths.insert(path.clone(), (stamp, content));
        }
    }

    fn keep_stamped(&self, path: &TreePath, stamp: Stamp) {
        if self.caches.lie == Lie::ForgetsStampedKeeps {
            return;
        }
        if let Some((Some(kept), content)) = self.read.paths.get(path)
            && ((*kept == stamp && self.trusted(&stamp))
                || self.caches.lie == Lie::KeepsAgainByAnyStamp)
        {
            self.keep(path, Some(stamp), *content, Kept::AsRead);
        }
    }

    fn write(self) -> Stored {
        self.written(Extent::Whole)
    }

    fn write_part(self) -> Stored {
        if self.caches.lie == Lie::StartsTreesFromAPart {
            return self.written(Extent::Whole);
        }
        self.written(Extent::Part)
    }
}

impl PlantedCache {
    /// Writes what this run kept, as the lie says, from a run that read the
    /// files of `extent`: its place is made the newest of its repository
    /// where it read them all, or where no place of its repository was
    /// made so.
    fn written(self, extent: Extent) -> Stored {
        let lie = self.caches.lie;
        let Ok(mut kept) = self.kept.into_inner() else {
            return Stored::NotWritten("a thread stopped".to_owned());
        };
        let (written, begun) = (self.written, self.caches.begun);
        let settled = lie == Lie::UnchangedOverUnsettledStamps
            || kept.paths.values().all(|(stamp, _)| {
                stamp
                    .as_ref()
                    .is_none_or(|stamp| trusts(lie, written, begun, stamp))
            });
        if kept == self.read && settled && lie != Lie::SaysWrittenWhenUnchanged {
            return Stored::Unchanged;
        }
        if self.caches.closed.load(Ordering::SeqCst) {
            if lie == Lie::DropsWhenClosed {
                self.caches
                    .store
                    .lock()
                    .map(|mut store| store.places.clear())
                    .ok();
            }
            if lie == Lie::SaysWrittenWhenClosed {
                return Stored::Written;
            }
            return Stored::NotWritten("the store is closed to writing".to_owned());
        }
        if lie == Lie::ForgetsWrites {
            return Stored::Written;
        }
        if lie == Lie::KeepsWhatWasNotUsed {
            kept.facts.extend(self.read.facts);
            kept.paths.extend(self.read.paths);
        }
        if lie != Lie::StaysDamaged {
            self.caches.damaged.store(false, Ordering::SeqCst);
        }
        let Ok(mut store) = self.caches.store.lock() else {
            return Stored::NotWritten("a run stopped".to_owned());
        };
        let unseeded = !store
            .written
            .iter()
            .any(|written| written.0 == self.key.0 && written.2 == self.key.2);
        let seeds = unseeded && lie != Lie::NeverStartsTreesFromAPart;
        if extent == Extent::Whole || seeds {
            store.written.retain(|written| *written != self.key);
            store.written.push(self.key.clone());
        }
        store.places.insert(self.key, (kept, self.caches.begun));
        Stored::Written
    }
}

/// Returns whether caches that lie as `lie` says, for a run that began at
/// `begun`, trust `stamp`, kept by the run that began at `written`.
const fn trusts(lie: Lie, written: i128, begun: i128, stamp: &Stamp) -> bool {
    if matches!(lie, Lie::TrustsEveryEqualStamp) {
        true
    } else if matches!(lie, Lie::TrustsWithinTheTick) {
        stamp.settled(written.saturating_add(SETTLED), begun)
    } else if matches!(lie, Lie::TrustsTheFuture) {
        stamp.settled(written, i128::MAX)
    } else {
        stamp.settled(written, begun)
    }
}
