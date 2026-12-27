// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a profile and a question take from the graph that the last run of the tree's place kept: the answer is the one that a run with no cache gives, whether the graph is taken, where nothing that linking reads changed, or not, where anything that the key holds changed. `kept_stamps.rs` holds the stamps, the record and the place.

use std::collections::BTreeMap;
use std::num::NonZeroU32;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use facts::{Cap, Extractor, ParseStatus, Unparsed};
use ports::{
    Caches, Changes, Entry, GraphKey, Ignoring, MemoryCache, MemoryCaches, MemoryParser,
    MemoryProjects, MemoryTree, Place, Reading, Revision, Stamp, StatedRoot, Stored, Token, Tree,
    TreeError, TreePath, WorkingTrees,
};

use super::importing;
use crate::build::Threads;
use crate::engine::{Asked, Building, Engine, Outside};
use crate::profile::Profile;
use crate::question::{Members, Question, Unasked};

/// The files of the tree, each with its bytes: a project that states the root `src`, a package `shop` whose `cart.py` imports `shop.price`, which imports `os`, and a file that is no file of the codebase.
pub(super) const FILES: [(&str, &str); 5] = [
    ("pyproject.toml", "[project]\n"),
    ("src/shop/__init__.py", "\n"),
    ("src/shop/cart.py", "import shop.price\n"),
    ("src/shop/price.py", "import os\n"),
    ("README.md", "# shop\n"),
];

/// Returns the place that the tree stands at.
pub(super) fn here() -> Place {
    Place {
        repository: PathBuf::from("/shop/.git"),
        tree: PathBuf::from("/shop"),
    }
}

/// Holds a tree in memory at a place, with the stamps that a test gives in place of its own, counting how many files' bytes it is asked for.
#[derive(Clone, Debug)]
pub(super) struct Stamped {
    /// The tree.
    pub(super) tree: MemoryTree,
    /// The stamp that each of these paths is given in place of its own.
    pub(super) stamps: BTreeMap<TreePath, Stamp>,
    /// How many files' bytes it was asked for.
    pub(super) read: Arc<AtomicUsize>,
}

impl Tree for Stamped {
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
        self.read.fetch_add(1, Ordering::SeqCst);
        self.tree.bytes(path)
    }

    fn place(&self) -> Option<Place> {
        self.tree.place()
    }

    fn ignored(&self, path: &TreePath) -> Result<Option<Ignoring>, TreeError> {
        self.tree.ignored(path)
    }

    fn rules_read(&self) -> Vec<u8> {
        self.tree.rules_read()
    }

    fn stamp(&self, path: &TreePath) -> Option<Stamp> {
        self.stamps
            .get(path)
            .copied()
            .or_else(|| self.tree.stamp(path))
    }

    fn changed_since<B: Tree>(&self, base: &B) -> Result<Changes, TreeError> {
        self.tree.changed_since(base)
    }
}

impl WorkingTrees for Stamped {
    type Tree = Self;
    type History = ports::MemoryRevisions;

    fn working_tree(&self, _: &Path) -> Result<Self, TreeError> {
        Ok(self.clone())
    }
}

/// Returns the tree of `files`, `links` and `nested`, each by its path, standing at `place` where one is given, whose rules ignore `src/shop/version.py`, which no import names, so that the key holds some rules.
pub(super) fn tree(
    files: &[(&str, &str)],
    links: &[(&str, &str)],
    nested: &[&str],
    place: Option<Place>,
) -> Stamped {
    let mut tree = MemoryTree::new(Revision::Working);
    for (path, bytes) in files {
        tree = tree
            .with_file(TreePath::new(*path).unwrap(), *bytes)
            .unwrap();
    }
    for (path, target) in links {
        tree = tree
            .with_link(TreePath::new(*path).unwrap(), target.as_bytes())
            .unwrap();
    }
    for path in nested {
        tree = tree.with_nested(TreePath::new(*path).unwrap()).unwrap();
    }
    if let Some(place) = place {
        tree = tree.standing_at(place);
    }
    let ignored = TreePath::new("src/shop/version.py").unwrap();
    tree = tree.ignoring(ignored, ".gitignore", NonZeroU32::MIN);
    Stamped {
        tree,
        stamps: BTreeMap::new(),
        read: Arc::default(),
    }
}

/// Returns the tree of `FILES` and a link `src/shop/alias.py` to `cart.py`, at the place `here`.
pub(super) fn shop() -> Stamped {
    tree(
        &FILES,
        &[("src/shop/alias.py", "cart.py")],
        &[],
        Some(here()),
    )
}

/// Holds caches in memory, counting how many times a cache of a tree's facts was asked for: none where a run took the graph that was kept.
#[derive(Clone, Debug, Default)]
pub(super) struct Counted {
    /// The caches.
    pub(super) caches: MemoryCaches,
    /// How many times a cache of a tree's facts was asked for.
    pub(super) asked: Arc<AtomicUsize>,
}

impl Counted {
    /// Returns how many times a cache of a tree's facts was asked for.
    pub(super) fn asked(&self) -> usize {
        self.asked.load(Ordering::SeqCst)
    }
}

impl Caches for Counted {
    type Cache = MemoryCache;

    fn at(&self, place: &Place, extractor: Extractor) -> Option<MemoryCache> {
        self.asked.fetch_add(1, Ordering::SeqCst);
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
        self.caches.keep_folders(place, extractor, folders)
    }
}

/// Returns the parser that reads each file of `FILES` and of the trees made from it.
pub(super) fn parser() -> MemoryParser {
    MemoryParser::new(importing(&[]))
        .with(b"import shop.price\n", importing(&["shop.price"]))
        .with(b"import os\n", importing(&["os"]))
        .with(b"import shop.cart\n", importing(&["shop.cart"]))
}

/// Returns the reader that reads the project's file as stating the root `src`.
pub(super) fn projects() -> MemoryProjects {
    MemoryProjects::new().with(
        b"[project]\n",
        Reading::Roots(vec![StatedRoot::itself("src")]),
    )
}

/// What a run answers: the profile, and the reach of `src/shop/cart.py`.
pub(super) type Answers = (Result<Profile, Unasked>, Result<Members, Unasked>);

/// Returns what the engine over `tree`, `parser`, `projects` and `caches` answers of `asked`.
pub(super) fn answers<C: Caches + Send + Sync>(
    tree: &Stamped,
    parser: &MemoryParser,
    projects: &MemoryProjects,
    caches: C,
    asked: &Asked,
) -> Answers {
    let building = Building::new(Outside {
        trees: tree.clone(),
        parser: parser.clone(),
        projects: projects.clone(),
        caches,
        threads: Threads::ONE,
    });
    let question = Question {
        asked: "src/shop/cart.py".to_owned(),
        ..Question::default()
    };
    (building.profile(asked), building.reach(asked, &question))
}

/// Returns what a run with caches that hold nothing answers of the tree `tree`.
pub(super) fn fresh(tree: &Stamped) -> Answers {
    answers(
        tree,
        &parser(),
        &projects(),
        MemoryCaches::new(),
        &Asked::at("shop"),
    )
}

/// The engine answers from the graph kept where nothing that linking reads changed, and the answer is the one that a run with no cache gives.
///
/// Scenario: the tree `shop`, standing at a place, is answered with counted caches in memory that hold nothing; then answered again with the same caches, and a third time.
///
/// Expected behavior:
/// - the first run asks for the cache of the tree's facts, once for the profile and once for the question, the profile keeping the graph that the question then takes;
/// - the second and the third ask for none: both take the graph kept;
/// - each answer is the one that a run with caches that hold nothing gives, and the profile and the reach are answered.
#[test]
fn the_engine_answers_from_the_graph_kept_where_nothing_that_linking_reads_changed() {
    let (tree, caches) = (shop(), Counted::default());
    let run = || {
        answers(
            &tree,
            &parser(),
            &projects(),
            caches.clone(),
            &Asked::at("shop"),
        )
    };

    let first = run();
    let after_first = caches.asked();
    let second = run();
    let third = run();

    assert_eq!(after_first, 1);
    assert_eq!(caches.asked(), 1);
    let expected = fresh(&tree);
    assert!(expected.0.is_ok() && expected.1.is_ok());
    assert_eq!([&first, &second, &third], [&expected; 3]);
}

/// The link of the tree `shop`.
const ALIAS: [(&str, &str); 1] = [("src/shop/alias.py", "cart.py")];

/// The links of the tree whose `price.py` is made a link to `cart.py`.
const LINKED: [(&str, &str); 2] = [
    ("src/shop/alias.py", "cart.py"),
    ("src/shop/price.py", "cart.py"),
];

/// The link of the tree whose `alias.py` leads to `price.py`.
const LED: [(&str, &str); 1] = [("src/shop/alias.py", "price.py")];

/// One change of the tree: what changed, the files, the links and the nested trees of the tree changed.
type Change<'a> = (
    &'a str,
    Vec<(&'a str, &'a str)>,
    &'a [(&'a str, &'a str)],
    &'a [&'a str],
);

/// Returns the tree `shop` changed one way each, by what changed: `cart.py`'s bytes edited to import `shop.cart`; a file `src/shop/tax.py` added; `price.py` removed; `price.py` moved to `src/shop/cost.py`; `price.py` made a link to `cart.py`; the link `alias.py` led to `price.py`; a nested tree added at `vendor`; a file that is no file of the codebase, `NOTES.txt`, added; and the project's file's bytes changed.
fn changed() -> Vec<(&'static str, Stamped)> {
    let edited = |path: &str, bytes: &'static str| -> Vec<(&'static str, &'static str)> {
        FILES
            .iter()
            .map(|(at, was)| (*at, if *at == path { bytes } else { *was }))
            .collect()
    };
    let without = |path: &str| -> Vec<(&'static str, &'static str)> {
        FILES
            .iter()
            .copied()
            .filter(|(at, _)| *at != path)
            .collect()
    };
    let with = |more: &[(&'static str, &'static str)]| -> Vec<(&'static str, &'static str)> {
        FILES.iter().copied().chain(more.iter().copied()).collect()
    };
    let moved = [
        without("src/shop/price.py"),
        vec![("src/shop/cost.py", "import os\n")],
    ];
    let changes: [Change<'static>; 9] = [
        (
            "edited",
            edited("src/shop/cart.py", "import shop.cart\n"),
            &ALIAS,
            &[],
        ),
        (
            "added",
            with(&[("src/shop/tax.py", "import os\n")]),
            &ALIAS,
            &[],
        ),
        ("removed", without("src/shop/price.py"), &ALIAS, &[]),
        ("moved", moved.concat(), &ALIAS, &[]),
        ("made a link", without("src/shop/price.py"), &LINKED, &[]),
        ("led elsewhere", FILES.to_vec(), &LED, &[]),
        ("nested", FILES.to_vec(), &ALIAS, &["vendor"]),
        (
            "no file of the codebase",
            with(&[("NOTES.txt", "notes\n")]),
            &ALIAS,
            &[],
        ),
        ("project", edited("pyproject.toml", "[tool]\n"), &ALIAS, &[]),
    ];
    changes
        .into_iter()
        .map(|(what, files, links, nested)| (what, tree(&files, links, nested, Some(here()))))
        .collect()
}

/// Each change that the key holds is answered anew, as a run with no cache answers it, and the graph linked is kept for the run after.
///
/// Scenario: the members are the nine trees of `changed`, the tree `shop` changed one way each: `cart.py`'s bytes edited, a file added, one removed, one moved, one made a link, a link led elsewhere, a nested tree added, a file that is no file of the codebase added, and the project's file's bytes changed, which reads as stating nothing. For each, the unchanged tree primes counted caches in memory, then the changed tree is answered twice.
///
/// Expected behavior:
/// - for each member, the first answer of the changed tree asks for the cache of the tree's facts, and the second asks for none;
/// - each answer is the one that a run with caches that hold nothing gives for the changed tree.
#[test]
fn each_change_that_the_key_holds_is_answered_anew_and_kept_for_the_next_run() {
    let members = changed();

    for (member, changed) in members {
        let caches = Counted::default();
        let run = |tree: &Stamped| {
            answers(
                tree,
                &parser(),
                &projects(),
                caches.clone(),
                &Asked::at("shop"),
            )
        };
        let _ = run(&shop());
        let primed = caches.asked();
        let first = run(&changed);
        let after_first = caches.asked();
        let second = run(&changed);

        assert_eq!(
            (after_first - primed, caches.asked() - after_first),
            (1, 0),
            "{member}"
        );
        let expected = fresh(&changed);
        assert_eq!((&first, &second), (&expected, &expected), "{member}");
    }
}

/// A graph kept by another reader, from another extractor's facts or under other roots is not taken, and the answer is a run with no cache's.
///
/// Scenario: the members are three runs that differ from the one that primed counted caches in memory with the tree `shop`: a reader that states another number, 1; a parser of another extractor, 2; and the root `.` given, under which the graph differs from the one under `src`, which the project states. Each is answered after the caches are primed.
///
/// Expected behavior:
/// - each member asks for the cache of the tree's facts;
/// - each answer is the one that the same run with caches that hold nothing gives.
#[test]
fn a_graph_kept_by_another_reader_extractor_or_roots_is_not_taken() {
    let tree = shop();
    let rooted = Asked::at("shop").with_roots([".".to_owned()]);
    let mut other = importing(&[]);
    other.header.extractor = Extractor::new(2);
    let others = MemoryParser::new(other)
        .with(b"import shop.price\n", importing(&["shop.price"]))
        .with(b"import os\n", importing(&["os"]));
    let members: [(&str, MemoryParser, MemoryProjects, &Asked); 3] = [
        (
            "reader",
            parser(),
            projects().with_reader(1),
            &Asked::at("shop"),
        ),
        ("extractor", others, projects(), &Asked::at("shop")),
        ("roots", parser(), projects(), &rooted),
    ];

    for (member, parser_of, projects_of, asked) in members {
        let caches = Counted::default();
        let _ = answers(
            &tree,
            &parser(),
            &projects(),
            caches.clone(),
            &Asked::at("shop"),
        );
        let primed = caches.asked();

        let answered = answers(&tree, &parser_of, &projects_of, caches.clone(), asked);

        assert_eq!(caches.asked() - primed, 1, "{member}");
        let expected = answers(&tree, &parser_of, &projects_of, MemoryCaches::new(), asked);
        assert_eq!(answered, expected, "{member}");
    }
}

/// On a graph taken, the files not admitted and the capped ones come back in their places.
///
/// Scenario: the tree `shop` with two files more under `src/shop`: `broken.py`, which the grammar refuses, and `deep.py`, a part of which passes a cap of depth, is answered with counted caches in memory that hold nothing, then answered again.
///
/// Expected behavior:
/// - the second run asks for no cache of the tree's facts: it takes the graph kept;
/// - in both, the files not admitted are `src/shop/broken.py` alone, and the capped files `src/shop/deep.py` alone;
/// - each answer is the one that a run with caches that hold nothing gives.
#[test]
fn on_a_graph_taken_the_files_not_admitted_and_the_capped_ones_come_back_in_their_places() {
    let line = NonZeroU32::MIN;
    let mut broken = importing(&[]);
    broken.header.parse = ParseStatus::Invalid(vec![Unparsed {
        line,
        message: "expected an expression".to_owned(),
    }]);
    let mut deep = importing(&[]);
    deep.header.caps = vec![Cap::Depth { bound: 64, line }];
    let parser = parser()
        .with(b"def (\n", broken)
        .with(b"if a:\n  pass\n", deep);
    let mut files = FILES.to_vec();
    files.extend([
        ("src/shop/broken.py", "def (\n"),
        ("src/shop/deep.py", "if a:\n  pass\n"),
    ]);
    let tree = tree(&files, &ALIAS, &[], Some(here()));
    let caches = Counted::default();
    let run = |caches: Counted| answers(&tree, &parser, &projects(), caches, &Asked::at("shop"));

    let first = run(caches.clone());
    let after_first = caches.asked();
    let second = run(caches.clone());

    assert_eq!((after_first, caches.asked()), (1, 1));
    let unread = |answers: &Answers| {
        answers.0.as_ref().ok().map(|profile| {
            let unread = profile.unread();
            (unread.not_admitted().to_vec(), unread.capped().to_vec())
        })
    };
    let expected = (
        vec!["src/shop/broken.py".to_owned()],
        vec!["src/shop/deep.py".to_owned()],
    );
    assert_eq!(unread(&first), Some(expected.clone()));
    assert_eq!(unread(&second), Some(expected));
    let none = answers(
        &tree,
        &parser,
        &projects(),
        MemoryCaches::new(),
        &Asked::at("shop"),
    );
    assert_eq!((&first, &second), (&none, &none));
}
