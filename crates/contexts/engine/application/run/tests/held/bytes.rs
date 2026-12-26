// SPDX-License-Identifier: MIT OR Apache-2.0
//! The bytes that a run holds while it reads its files' facts, where every
//! file read for the key of the graph kept changed: counted by this
//! binary's allocator, which no other test shares, at each file's facts.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use facts::{ContentId, Extractor, Facts, Header, ParseStatus};
use ordy_run::{Asked, Building, Engine, Outside, Threads};
use peak_alloc::PeakAlloc;
use ports::{
    Entry, MemoryCaches, MemoryParser, MemoryProjects, MemoryTree, Parser, Place, Reading,
    Revision, Stamp, StatedRoot, Token, Tree, TreeError, TreePath, WorkingTrees,
};

/// The allocator of this binary: the system's, with a count of the bytes
/// that are allocated.
#[global_allocator]
static ALLOCATED: PeakAlloc = PeakAlloc;

/// How many files of the codebase the tree holds.
const FILES: usize = 16;

/// The bytes of each file: a mebibyte.
const SIZE: usize = 1 << 20;

/// Holds a tree in memory that each run is given without a copy of its
/// files' bytes, so that what a run holds is its own.
#[derive(Clone, Debug)]
struct Shared(Arc<MemoryTree>);

impl Tree for Shared {
    fn revision(&self) -> Revision {
        self.0.revision()
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        self.0.entries()
    }

    fn tokens(&self, paths: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        self.0.tokens(paths)
    }

    fn bytes(&self, path: &TreePath) -> Result<Vec<u8>, TreeError> {
        self.0.bytes(path)
    }

    fn place(&self) -> Option<Place> {
        self.0.place()
    }

    fn stamp(&self, path: &TreePath) -> Option<Stamp> {
        self.0.stamp(path)
    }
}

impl WorkingTrees for Shared {
    type Tree = Self;
    type History = ports::MemoryRevisions;

    fn working_tree(&self, _: &Path) -> Result<Self, TreeError> {
        Ok(self.clone())
    }
}

/// Holds a parser in memory that notes, at each file's facts, the bytes
/// allocated at that moment, and keeps the most.
#[derive(Clone, Debug)]
struct Counting {
    /// The parser.
    parser: MemoryParser,
    /// The most bytes allocated at a file's facts.
    most: Arc<AtomicUsize>,
}

impl Parser for Counting {
    fn facts(&self, bytes: &[u8]) -> Facts {
        self.most
            .fetch_max(ALLOCATED.current_usage(), Ordering::SeqCst);
        self.parser.facts(bytes)
    }

    fn extractor(&self) -> Extractor {
        self.parser.extractor()
    }

    fn stack(&self) -> usize {
        self.parser.stack()
    }
}

/// Returns the facts of a file that says nothing, read by the extractor 1.
fn blank() -> Facts {
    Facts {
        header: Header {
            extractor: Extractor::new(1),
            content: ContentId::of(b""),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        enclosures: Vec::new(),
        definitions: Vec::new(),
        imports: Vec::new(),
        lazy_modules: Vec::new(),
        all: Vec::new(),
        strings: Vec::new(),
        chains: Vec::new(),
        fixtures: Vec::new(),
        requests: Vec::new(),
        pytest_plugins: Vec::new(),
        pragmas: Vec::new(),
        folded: Vec::new(),
        catching: Vec::new(),
        installs: false,
        main_guards: Vec::new(),
        calls: Vec::new(),
        pragmas_within: Vec::new(),
        named_guards: Vec::new(),
    }
}

/// Returns the tree of the project at `/big`, whose file states the root
/// `src`, and `FILES` files of `SIZE` bytes in its package `big`, each
/// filled with `fill`: none where a path is refused, which these never are.
fn tree(fill: u8) -> Option<Shared> {
    let place = Place {
        repository: PathBuf::from("/big/.git"),
        tree: PathBuf::from("/big"),
    };
    let project = TreePath::new("pyproject.toml").ok()?;
    let mut tree = MemoryTree::new(Revision::Working)
        .standing_at(place)
        .with_file(project, "[project]\n")
        .ok()?;
    for at in 0..FILES {
        let mut bytes = vec![fill; SIZE];
        if let Some(last) = bytes.last_mut() {
            *last = b'\n';
        }
        let path = TreePath::new(format!("src/big/m{at:02}.py")).ok()?;
        tree = tree.with_file(path, bytes).ok()?;
    }
    Some(Shared(Arc::new(tree)))
}

/// A run in which every file changed since the graph kept holds, at each file's facts, at most the one file's bytes beyond what it held before.
///
/// Scenario: a tree of 16 files of a mebibyte each, under a project that states the root `src`, is profiled on one thread with caches in memory, which keep its graph; then every file is rewritten with other bytes of the same size, and the tree is profiled again with the same caches, its parser noting the bytes allocated at each file's facts.
///
/// Expected behavior:
/// - the second run answers;
/// - at no file's facts does it hold one and a half files' bytes beyond what it held before it began: the reading for the key ends at the first file that differs from its row, and each file's bytes are let go once its facts are made.
#[test]
fn a_run_lets_each_file_s_bytes_go_once_its_facts_are_made() {
    let caches = MemoryCaches::new();
    let counting = Counting {
        parser: MemoryParser::new(blank()),
        most: Arc::default(),
    };
    let run = |tree: Shared| {
        Building::new(Outside {
            trees: tree,
            parser: counting.clone(),
            projects: MemoryProjects::new().with(
                b"[project]\n",
                Reading::Roots(vec![StatedRoot::itself("src")]),
            ),
            caches: caches.clone(),
            threads: Threads::ONE,
        })
        .profile(&Asked::at("big"))
    };
    let _ = run(tree(b'a').unwrap()).unwrap();
    counting.most.store(0, Ordering::SeqCst);
    let edited = tree(b'b').unwrap();
    let before = ALLOCATED.current_usage();

    let answered = run(edited);

    assert!(answered.is_ok(), "the second run answers");
    let most = counting.most.load(Ordering::SeqCst).saturating_sub(before);
    assert!(
        most < SIZE + SIZE / 2,
        "at a file's facts, {most} bytes beyond"
    );
}
