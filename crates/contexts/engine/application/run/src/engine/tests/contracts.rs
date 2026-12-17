// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a check in the compatible reading reads of a tree: the facts of the files that its root packages' folders may hold and of every `__init__.py`, every other file standing unread; the answer of a build that reads every file; and a graph kept apart from the whole tree's (2.11 of `docs/spec/compat.md`).

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use compat::{Given, Pair, Report, Verdict};
use facts::{Extractor, Facts};
use graph::{Graph, Head, InTurn};
use ports::{
    Changes, Entry, Ignoring, MemoryCaches, MemoryParser, Parser, Place, Revision, Stamp, Token,
    Tree, TreeError, TreePath, WorkingTrees,
};

use super::importing;
use super::kept_graph::{Counted, Stamped, here, projects, tree};
use crate::build::{Reads, Threads};
use crate::compatible::Unchecked;
use crate::engine::{Asked, Building, Engine, Outside, Unanswered};

/// The contracts of the tree: the package `shop`, with external packages; `shop.cart` and `shop.basket` forbidden to import `shop.price` and `tools`.
const CONTRACTS: &str = "[importlinter]\nroot_package = shop\ninclude_external_packages = True\n\n[importlinter:contract:apart]\nname = apart\ntype = forbidden\nsource_modules =\n    shop.cart\n    shop.basket\nforbidden_modules =\n    shop.price\n    tools\n";

/// The files of the tree, each with its bytes: a project that states the root `src`, the contracts, a package `shop` whose `cart.py` imports `shop.price` and whose `basket.py` imports `tools.log`; beside it, in the root, a package `tools` whose `log.py` and `audit.py` import each other; and a test that imports `shop.cart`.
const FILES: [(&str, &str); 10] = [
    ("pyproject.toml", "[project]\n"),
    (".importlinter", CONTRACTS),
    ("src/shop/__init__.py", "\n"),
    ("src/shop/cart.py", "import shop.price\n"),
    ("src/shop/price.py", "import os\n"),
    ("src/shop/basket.py", "import tools.log\n"),
    ("src/tools/__init__.py", "\n"),
    ("src/tools/log.py", "import tools.audit\n"),
    ("src/tools/audit.py", "import tools.log\n"),
    ("tests/test_cart.py", "import shop.cart\n"),
];

/// Returns the parser that reads each file of `FILES`.
fn parser() -> MemoryParser {
    MemoryParser::new(importing(&[]))
        .with(b"import shop.price\n", importing(&["shop.price"]))
        .with(b"import os\n", importing(&["os"]))
        .with(b"import tools.log\n", importing(&["tools.log"]))
        .with(b"import tools.audit\n", importing(&["tools.audit"]))
        .with(b"import shop.cart\n", importing(&["shop.cart"]))
}

/// Holds a tree that refuses the bytes of the file at one path.
#[derive(Clone, Debug)]
struct Locked {
    /// The tree.
    tree: Stamped,
    /// The path of the file whose bytes it refuses.
    locked: &'static str,
}

impl Tree for Locked {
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
        if path.to_string() == self.locked {
            return Err(TreeError::Unreadable {
                what: format!("The file `{path}`"),
                why: "it is locked".to_owned(),
            });
        }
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
        self.tree.stamp(path)
    }

    fn changed_since<B: Tree>(&self, base: &B) -> Result<Changes, TreeError> {
        self.tree.changed_since(base)
    }
}

impl WorkingTrees for Locked {
    type Tree = Self;
    type History = ports::MemoryRevisions;

    fn working_tree(&self, _: &Path) -> Result<Self, TreeError> {
        Ok(self.clone())
    }
}

/// Returns the engine over the tree of `FILES` standing at the place `here`, that locks the file at `locked`, where one is given, with `caches`.
fn engine<C>(
    locked: &'static str,
    caches: C,
) -> Building<Locked, MemoryParser, ports::MemoryProjects, C> {
    let tree = Locked {
        tree: tree(&FILES, &[], &[], Some(here())),
        locked,
    };
    Building::new(Outside {
        trees: tree,
        parser: parser(),
        projects: projects(),
        caches,
        threads: Threads::ONE,
    })
}

/// Returns the report of `CONTRACTS` on the graph of the tree of `FILES` that a build reading every file gives, judged as a check judges it.
fn whole() -> Report {
    let building = engine("", MemoryCaches::new());
    let tree = building.outside().trees.clone();
    let (snapshot, _, linked) = building.built("shop", &tree, &[]).unwrap();
    let folders: Vec<String> = linked
        .found
        .roots()
        .into_iter()
        .map(|root| root.folder)
        .collect();
    let options = compat::options(&Given::Ini(CONTRACTS.to_owned()))
        .unwrap()
        .unwrap();
    compat::check(&Graph::<Head>::of(&snapshot), &folders, &options, &InTurn).unwrap()
}

/// A check answers as a build that reads every file does, while it reads the facts of the root packages' files and of every `__init__.py` alone.
///
/// Scenario: the tree of `FILES`, whose package `shop` imports `shop.price` and `tools.log`, a file beside the package, is checked with caches that hold nothing; its contracts are also judged on the graph of a build that reads every file.
///
/// Expected behavior:
/// - the check reads `.importlinter`, and its one contract is broken by the pairs `shop.basket` to `tools` and `shop.cart` to `shop.price`, each of one chain, its import;
/// - its report is the one that the graph of a build that reads every file gives.
#[test]
fn a_check_answers_as_a_build_that_reads_every_file_does() {
    let checked = engine("", MemoryCaches::new())
        .check(&Asked::at("shop"), None)
        .unwrap();

    assert_eq!(checked.file, ".importlinter");
    let contract = checked.report.contracts.first().unwrap();
    assert_eq!(contract.verdict, Verdict::Broken);
    let pair = |importer: &str, imported: &str| Pair {
        importer: importer.to_owned(),
        imported: imported.to_owned(),
        chains: vec![vec![importer.to_owned(), imported.to_owned()]],
    };
    assert_eq!(
        contract.pairs,
        [
            pair("shop.basket", "tools"),
            pair("shop.cart", "shop.price")
        ]
    );
    assert_eq!(checked.report, whole());
}

/// A file outside the root packages' folders that cannot be read refuses no check, and a file inside them refuses it, as it refuses a profile.
///
/// Scenario: the tree of `FILES` is asked a profile and checked with the bytes of `tests/test_cart.py` refused, then of `src/tools/audit.py`, files outside the package's folder, and then of `src/shop/price.py`, a file inside it.
///
/// Expected behavior:
/// - each profile is refused as unreadable;
/// - the check of each tree with a file outside the folder refused is answered with the report that a build reading every file of the unlocked tree gives;
/// - the check of the tree with `src/shop/price.py` refused is refused as unreadable, and so is its profile.
#[test]
fn a_file_outside_the_root_packages_that_cannot_be_read_refuses_no_check() {
    let unreadable = |result: Result<_, _>| matches!(result, Err(Unanswered::Unreadable { .. }));

    for locked in ["tests/test_cart.py", "src/tools/audit.py"] {
        let building = engine(locked, MemoryCaches::new());

        assert!(unreadable(building.profile(&Asked::at("shop"))), "{locked}");
        let checked = building.check(&Asked::at("shop"), None).unwrap();
        assert_eq!(checked.report, whole(), "{locked}");
    }
    let building = engine("src/shop/price.py", MemoryCaches::new());
    assert!(unreadable(building.profile(&Asked::at("shop"))));
    assert!(matches!(
        building.check(&Asked::at("shop"), None),
        Err(Unchecked::Unanswered(Unanswered::Unreadable { .. }))
    ));
}

/// A graph that a check of its packages keeps is taken by the next check, never by a profile, and a check takes the graph that a profile keeps.
///
/// Scenario: the tree of `FILES`, standing at a place, with counted caches in memory that hold nothing, is checked twice, then asked its profile twice, then checked once more.
///
/// Expected behavior:
/// - the first check asks for the cache of the tree's facts, and the second asks for none: it takes the graph that the first kept;
/// - the first profile asks for it, and its profile is the one that a run with caches that hold nothing gives, the cycle of `src/tools/audit.py` and `src/tools/log.py`, files that the check did not read, among it; the second profile asks for none;
/// - the last check asks for none either: it takes the graph that the profile kept; and every check answers alike.
#[test]
fn a_check_takes_the_graph_that_a_profile_keeps_and_a_profile_never_takes_a_check_s() {
    let caches = Counted::default();
    let building = engine("", caches.clone());
    let asked = Asked::at("shop");

    let first = building.check(&asked, None).unwrap();
    let after_first = caches.asked();
    let second = building.check(&asked, None).unwrap();
    let after_second = caches.asked();
    let profile = building.profile(&asked).unwrap();
    let after_profile = caches.asked();
    let again = building.profile(&asked).unwrap();
    let after_again = caches.asked();
    let last = building.check(&asked, None).unwrap();

    assert_eq!(
        (
            after_first,
            after_second,
            after_profile,
            after_again,
            caches.asked()
        ),
        (1, 1, 2, 2, 2)
    );
    let fresh = engine("", MemoryCaches::new()).profile(&asked).unwrap();
    let cycles: Vec<&[String]> = profile
        .cycles()
        .iter()
        .map(crate::profile::Cycle::files)
        .collect();
    assert_eq!(cycles, [["src/tools/audit.py", "src/tools/log.py"]]);
    assert_eq!((&profile, &again), (&fresh, &fresh));
    assert_eq!((&second, &last), (&first, &first));
}

/// A build that reads the root packages' files gives every file of the codebase the kind and the module name that a build reading every file gives, an `__init__.py` outside the packages that extends its path among what it reads.
///
/// Scenario: a tree under the roots given `src` then `lib`, whose `src/tools/__init__.py`, outside the package `shop`, binds `__path__`, so that `lib/tools/extra.py` is the module `tools.extra`, is built reading every file, and reading the files that the folder of `shop` may hold and every `__init__.py`.
///
/// Expected behavior:
/// - both graphs hold the same files, each of the same kind;
/// - each file has the same module name in both, `lib/tools/extra.py` the name `tools.extra`.
#[test]
fn a_build_of_the_root_packages_gives_every_file_the_module_name_that_a_whole_build_gives() {
    let files = [
        ("pyproject.toml", "[project]\n"),
        ("src/shop/__init__.py", "\n"),
        ("src/shop/cart.py", "import tools.extra\n"),
        ("src/tools/__init__.py", "__path__ = []\n"),
        ("lib/tools/extra.py", "\n"),
    ];
    let mut extends = importing(&[]);
    extends.definitions = vec![facts::Definition {
        defined: facts::Defined::Assignment,
        name: "__path__".to_owned(),
        place: facts::Place {
            line: std::num::NonZeroU32::MIN,
            column: std::num::NonZeroU32::MIN,
        },
        within: None,
    }];
    let building = Building::new(Outside {
        trees: tree(&files, &[], &[], None),
        parser: parser()
            .with(b"import tools.extra\n", importing(&["tools.extra"]))
            .with(b"__path__ = []\n", extends),
        projects: projects(),
        caches: MemoryCaches::new(),
        threads: Threads::ONE,
    });
    let tree = building.outside().trees.clone();
    let given = ["src".to_owned(), "lib".to_owned()];
    let entries = building.entries_of("shop", &tree).unwrap();
    let through = super::super::building::through("shop", &entries).unwrap();
    let packages = compat::Packages::of(
        &compat::options(&Given::Ini(
            "[importlinter]\nroot_package = shop\n".to_owned(),
        ))
        .unwrap()
        .unwrap(),
    );
    let built = |reads| {
        let listed = (entries.as_slice(), &through);
        let (snapshot, _, _) = building
            .built_reading("shop", &tree, listed, (&given, reads), None)
            .unwrap();
        snapshot
    };
    let (whole, part) = (built(Reads::Every), built(Reads::Packages(&packages)));
    let named = |snapshot: &graph::Snapshot| -> Vec<(String, Option<String>, Option<graph::Kind>)> {
        let graph = Graph::<Head>::of(snapshot);
        graph
            .files()
            .map(|file| {
                let path = graph.path(file).unwrap_or_default().to_owned();
                (
                    path,
                    graph.module(file).map(str::to_owned),
                    graph.kind(file),
                )
            })
            .collect()
    };

    assert_eq!(named(&part), named(&whole));
    let extra = named(&whole)
        .into_iter()
        .find(|(path, _, _)| path == "lib/tools/extra.py");
    assert_eq!(
        extra.and_then(|(_, module, _)| module),
        Some("tools.extra".to_owned())
    );
}

/// Reads as the in-memory parser that it holds, counting the files that it reads.
#[derive(Clone, Debug)]
struct Parsing {
    /// The parser that it reads as.
    parser: MemoryParser,
    /// How many files it read.
    parsed: Arc<AtomicUsize>,
}

impl Parsing {
    /// Returns how many files it read since it was last asked, and starts the count again.
    fn parsed(&self) -> usize {
        self.parsed.swap(0, Ordering::SeqCst)
    }
}

impl Parser for Parsing {
    fn facts(&self, bytes: &[u8]) -> Facts {
        self.parsed.fetch_add(1, Ordering::SeqCst);
        self.parser.facts(bytes)
    }

    fn extractor(&self) -> Extractor {
        self.parser.extractor()
    }

    fn stack(&self) -> usize {
        self.parser.stack()
    }
}

/// A check and a profile that alternate on one tree read the facts of no file whose bytes did not change since a run kept them: a check links anew the whole graph that a profile kept, and the profile after it takes it.
///
/// Scenario: the tree of `FILES`, standing at a place, with counted caches in memory that hold nothing, is asked its profile; then its `src/shop/price.py` is edited, and the tree is checked, asked its profile, and checked again.
///
/// Expected behavior:
/// - the first profile reads each of the eight Python files;
/// - the check reads one, the file edited, and asks for the cache of the tree's facts, linking the whole graph anew;
/// - the profile after it reads none and asks for nothing: it takes the graph that the check kept;
/// - the last check reads none and asks for nothing either;
/// - the profile and each check answer as a run of the edited tree with caches that hold nothing does.
#[test]
fn a_check_and_a_profile_that_alternate_read_no_file_whose_bytes_did_not_change() {
    let parsing = Parsing {
        parser: parser(),
        parsed: Arc::default(),
    };
    let caches = Counted::default();
    let edited: Vec<(&str, &str)> = FILES
        .iter()
        .map(|(path, bytes)| match *path {
            "src/shop/price.py" => (*path, "import shop.basket\n"),
            _ => (*path, *bytes),
        })
        .collect();
    let over = |files: &[(&str, &str)], parser: Parsing, caches| {
        Building::new(Outside {
            trees: tree(files, &[], &[], Some(here())),
            parser,
            projects: projects(),
            caches,
            threads: Threads::ONE,
        })
    };
    let asked = Asked::at("shop");
    let _ = over(&FILES, parsing.clone(), caches.clone())
        .profile(&asked)
        .unwrap();
    let primed = (parsing.parsed(), caches.asked());
    let building = over(&edited, parsing.clone(), caches.clone());

    let first = building.check(&asked, None).unwrap();
    let after_first = (parsing.parsed(), caches.asked());
    let profile = building.profile(&asked).unwrap();
    let after_profile = (parsing.parsed(), caches.asked());
    let last = building.check(&asked, None).unwrap();
    let after_last = (parsing.parsed(), caches.asked());

    assert_eq!(primed, (8, 1));
    assert_eq!(
        (after_first, after_profile, after_last),
        ((1, 2), (0, 2), (0, 2))
    );
    let fresh = over(&edited, parsing.clone(), Counted::default());
    assert_eq!(profile, fresh.profile(&asked).unwrap());
    let checked = fresh.check(&asked, None).unwrap();
    assert_eq!((&first, &last), (&checked, &checked));
}

/// A check whose whole build is refused falls back to its packages, answers as a check of a cache that holds nothing does, and keeps the facts of the files that it does not read for the next run.
///
/// Scenario: the tree of `FILES`, standing at a place, with counted caches in memory that hold nothing, is asked its profile; then its `src/shop/price.py` is edited and its `tests/test_cart.py` given the stamp of a later change, and the tree is checked with the bytes of `tests/test_cart.py` refused; then the same tree, its bytes readable, is asked its profile.
///
/// Expected behavior:
/// - the check reads the file edited twice: in its whole build, which is refused at `tests/test_cart.py`, and again in the build of its packages, since a refused build keeps nothing;
/// - it answers as a check of the edited tree with caches that hold nothing;
/// - the profile reads one file, `tests/test_cart.py`, whose stamp changed, and none of `src/tools/log.py` and `src/tools/audit.py`, which the check did not read;
/// - the profile is the one that a run of the tree with caches that hold nothing gives.
#[test]
fn a_check_whose_whole_build_is_refused_falls_back_to_its_packages_and_keeps_what_it_does_not_read()
{
    let parsing = Parsing {
        parser: parser(),
        parsed: Arc::default(),
    };
    let caches = Counted::default();
    let edited: Vec<(&str, &str)> = FILES
        .iter()
        .map(|(path, bytes)| match *path {
            "src/shop/price.py" => (*path, "import shop.basket\n"),
            _ => (*path, *bytes),
        })
        .collect();
    let mut touched = tree(&edited, &[], &[], Some(here()));
    let test = TreePath::new("tests/test_cart.py").unwrap();
    let mut later = touched.tree.stamp(&test).unwrap();
    later.modified += 1_000_000_000;
    touched.stamps.insert(test, later);
    let over = |tree: &Stamped, locked: &'static str, caches| {
        Building::new(Outside {
            trees: Locked {
                tree: tree.clone(),
                locked,
            },
            parser: parsing.clone(),
            projects: projects(),
            caches,
            threads: Threads::ONE,
        })
    };
    let asked = Asked::at("shop");
    let primed = tree(&FILES, &[], &[], Some(here()));
    let _ = over(&primed, "", caches.clone()).profile(&asked).unwrap();
    let _ = parsing.parsed();

    let checked = over(&touched, "tests/test_cart.py", caches.clone())
        .check(&asked, None)
        .unwrap();
    let after_check = parsing.parsed();
    let profile = over(&touched, "", caches.clone()).profile(&asked).unwrap();
    let after_profile = parsing.parsed();

    assert_eq!((after_check, after_profile), (2, 1));
    let fresh = over(&touched, "", Counted::default());
    assert_eq!(checked, fresh.check(&asked, None).unwrap());
    assert_eq!(profile, fresh.profile(&asked).unwrap());
}
