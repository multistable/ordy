// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a warm run asks of its tree, counted: the profile and each question read through the cache, give the tree the memory of its folders that the last run kept, ask each needed file's stamp once and no file's bytes, and keep no memory anew.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use facts::Extractor;
use ports::{
    Caches, Changes, Entry, GraphKey, MemoryCache, MemoryCaches, Place, Revision, Stamp, Stored,
    Token, Tree, TreeError, TreePath, WorkingTrees,
};

use super::kept_graph::{Stamped, parser, projects, shop};
use crate::build::Threads;
use crate::engine::{Asked, Building, Engine, Outside};
use crate::question::Question;

/// The memory of its folders that the tree gives where it was given none.
const MEMORY: &[u8] = b"the folders";

/// Holds a tree that counts the stamps that it is asked for, and the
/// memory of its folders that it was given: it keeps one where it was
/// given none, and none where it was given its own.
#[derive(Clone, Debug)]
struct Remembering {
    /// The tree, which counts the files whose bytes it is asked for.
    tree: Stamped,
    /// How many stamps it was asked for.
    stamps: Arc<AtomicUsize>,
    /// The memory that it was last given.
    given: Arc<Mutex<Option<Vec<u8>>>>,
}

impl Tree for Remembering {
    fn revision(&self) -> Revision {
        self.tree.revision()
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        self.tree.entries()
    }

    fn tokens(&self, paths: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        self.tree.tokens(paths)
    }

    fn bytes(&self, path: &TreePath) -> Result<Vec<u8>, TreeError> {
        self.tree.bytes(path)
    }

    fn place(&self) -> Option<Place> {
        self.tree.place()
    }

    fn stamp(&self, path: &TreePath) -> Option<Stamp> {
        self.stamps.fetch_add(1, Ordering::SeqCst);
        self.tree.stamp(path)
    }

    fn recall(&self, memory: &[u8], _: i128) {
        *self.given.lock().unwrap() = Some(memory.to_vec());
    }

    fn memory(&self, _: i128) -> Option<Vec<u8>> {
        let own = self.given.lock().unwrap().as_deref() == Some(MEMORY);
        (!own).then(|| MEMORY.to_vec())
    }

    fn changed_since<B: Tree>(&self, base: &B) -> Result<Changes, TreeError> {
        self.tree.changed_since(base)
    }
}

impl WorkingTrees for Remembering {
    type Tree = Self;
    type History = ports::MemoryRevisions;

    fn working_tree(&self, _: &Path) -> Result<Self, TreeError> {
        Ok(Self {
            given: Arc::default(),
            ..self.clone()
        })
    }
}

/// Holds caches in memory that count each memory of folders kept.
#[derive(Clone, Debug, Default)]
struct Keeping {
    /// The caches.
    caches: MemoryCaches,
    /// How many memories of folders were kept.
    kept: Arc<AtomicUsize>,
}

impl Caches for Keeping {
    type Cache = MemoryCache;

    fn at(&self, place: &Place, extractor: Extractor) -> Option<MemoryCache> {
        self.caches.at(place, extractor)
    }

    fn begun(&self) -> i128 {
        self.caches.begun()
    }

    fn graph(&self, place: &Place, key: &GraphKey) -> Option<Vec<u8>> {
        self.caches.graph(place, key)
    }

    fn keep_graph(&self, place: &Place, key: &GraphKey, graph: &[u8]) -> Stored {
        self.caches.keep_graph(place, key, graph)
    }

    fn folders(&self, place: &Place, extractor: Extractor) -> Option<Vec<u8>> {
        self.caches.folders(place, extractor)
    }

    fn keep_folders(&self, place: &Place, extractor: Extractor, folders: &[u8]) -> Stored {
        self.kept.fetch_add(1, Ordering::SeqCst);
        self.caches.keep_folders(place, extractor, folders)
    }
}

/// A warm profile, `why`, `reach` and `dependents` read through the cache: each gives the tree the memory kept, asks each needed file's stamp once and no file's bytes but those of the configuration, which may give the roots, and keeps no memory anew.
///
/// Scenario: the tree `shop`, at a place, counting the stamps and the bytes that it is asked for and keeping a memory of its folders where it was given none, is profiled once with counting caches in memory; then a profile, `why` from `src/shop/cart.py` to `src/shop/price.py`, `reach` of `src/shop/cart.py` and `dependents` of `src/shop/price.py` are each answered with the same caches, the counts set to naught before each.
///
/// Expected behavior:
/// - the first run keeps one memory of folders;
/// - each warm run answers, is given the memory kept, asks four stamps, one for each file that linking reads, `pyproject.toml`, `__init__.py`, `cart.py` and `price.py`, asks for the bytes of the two files of the top that may hold the configuration alone, `ordy.toml`, which does not stand, and `pyproject.toml`, for the roots that it may give, and keeps no memory.
#[test]
fn a_warm_run_reads_through_the_cache_asking_each_stamp_once_and_no_bytes_but_the_configuration_s()
{
    let tree = Remembering {
        tree: shop(),
        stamps: Arc::default(),
        given: Arc::default(),
    };
    let caches = Keeping::default();
    let building = Building::new(Outside {
        trees: tree.clone(),
        parser: parser(),
        projects: projects(),
        caches: caches.clone(),
        threads: Threads::ONE,
    });
    let asked = Asked::at("shop");
    let of = |asked: &str, to: Option<&str>| Question {
        asked: asked.to_owned(),
        to: to.map(str::to_owned),
        ..Question::default()
    };
    let _ = building.profile(&asked).unwrap();
    let first_kept = caches.kept.swap(0, Ordering::SeqCst);
    let mut counted = Vec::new();
    let mut count = |answered: bool| {
        counted.push((
            answered,
            tree.stamps.swap(0, Ordering::SeqCst),
            tree.tree.read.swap(0, Ordering::SeqCst),
            caches.kept.swap(0, Ordering::SeqCst),
        ));
    };
    let _ = tree.stamps.swap(0, Ordering::SeqCst);
    let _ = tree.tree.read.swap(0, Ordering::SeqCst);

    count(building.profile(&asked).is_ok());
    count(
        building
            .why(&asked, &of("src/shop/cart.py", Some("src/shop/price.py")))
            .is_ok(),
    );
    count(
        building
            .reach(&asked, &of("src/shop/cart.py", None))
            .is_ok(),
    );
    count(
        building
            .dependents(&asked, &of("src/shop/price.py", None))
            .is_ok(),
    );

    assert_eq!(first_kept, 1);
    assert_eq!(counted, vec![(true, 4, 2, 0); 4]);
}
