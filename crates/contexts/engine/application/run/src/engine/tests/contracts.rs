// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a check in the compatible reading reads of a tree: the facts of the files that its root packages' folders may hold and of every `__init__.py`, every other file standing unread; and the answer of a build that reads every file; `contracts/kept.rs` holds what a check keeps for the next run (2.11 of `docs/spec/compat.md`).

use std::collections::BTreeMap;
use std::path::Path;

use compat::{Given, Pair, Report, Verdict};
use graph::{Graph, Head, InTurn};
use ports::{
    Changes, Entry, Ignoring, MemoryCaches, MemoryParser, MemoryProjects, Place, Revision, Stamp,
    Token, Tool, Tree, TreeError, TreePath, Value, WorkingTrees,
};

use super::importing;
use super::kept_graph::{Stamped, here, projects, tree};
use crate::build::{Reads, Threads};
use crate::compatible::{Checked, Unchecked};
use crate::engine::{Asked, Building, Engine, Outside, Unanswered};
use crate::question::Unasked;

mod kept;
mod named;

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
    let unreadable = |result: Result<_, _>| {
        matches!(
            result,
            Err(Unasked::Unanswered(Unanswered::Unreadable { .. }))
        )
    };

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
            "[importlinter]\nroot_package = shop\n\n[importlinter:contract:any]\nname = any\n"
                .to_owned(),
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

/// Returns the contract of `CONTRACTS` as a TOML table holds it: the
/// session's options and its `contracts`, an array of one table, with
/// `root` as its root package where one is given.
fn tabled(root: Option<&str>) -> Tool {
    let text = |text: &str| Value::Text(text.to_owned());
    let list = |texts: &[&str]| Value::List(texts.iter().map(|one| text(one)).collect());
    let contract = Value::Table(BTreeMap::from([
        ("id".to_owned(), text("apart")),
        ("name".to_owned(), text("apart")),
        ("type".to_owned(), text("forbidden")),
        (
            "source_modules".to_owned(),
            list(&["shop.cart", "shop.basket"]),
        ),
        (
            "forbidden_modules".to_owned(),
            list(&["shop.price", "tools"]),
        ),
    ]));
    let mut table = BTreeMap::from([
        ("include_external_packages".to_owned(), Value::Boolean(true)),
        ("contracts".to_owned(), Value::List(vec![contract])),
    ]);
    if let Some(root) = root {
        table.insert("root_package".to_owned(), text(root));
    }
    table
}

/// Returns the check of the tree of `FILES` without `.importlinter` and with `more`, each TOML file of it read by `projects`, of the file that `named` names, where it names one.
fn checked_toml(
    more: &[(&'static str, &'static str)],
    projects: MemoryProjects,
    named: Option<&str>,
) -> Result<Checked, Unchecked> {
    let files: Vec<(&str, &str)> = FILES
        .iter()
        .copied()
        .filter(|(path, _)| *path != ".importlinter")
        .chain(more.iter().copied())
        .collect();
    let building = Building::new(Outside {
        trees: Locked {
            tree: tree(&files, &[], &[], Some(here())),
            locked: "",
        },
        parser: parser(),
        projects,
        caches: MemoryCaches::new(),
        threads: Threads::ONE,
    });
    building.check(&Asked::at("shop"), named)
}

/// `importlinter.toml` is read after the other three files, in both of its forms, as 2.18 reads it: its `[tool.importlinter]`, or else its own top where that names a root package; and so is another TOML file that `--config` names; a `pyproject.toml`'s own top is never read so.
///
/// Scenario: the tree of `FILES` with no `.importlinter`, whose `pyproject.toml` holds the contracts of `CONTRACTS` at its top, beside an `importlinter.toml` that holds them at its top, then one that holds them under `[tool.importlinter]`, then one that holds them at its top with no root package; and the first under another name, named by `--config`.
///
/// Expected behavior:
/// - the first two are read from `importlinter.toml`, with the report of `CONTRACTS`;
/// - the third is no file of contracts, nor is `pyproject.toml`, so the check is refused `no_contract_file`;
/// - the file that `--config` names is read, with the same report.
#[test]
fn importlinter_toml_is_read_in_both_its_forms_after_the_other_files() {
    let top = projects().with_table(b"[project]\n", &[], tabled(Some("shop")));
    let read = |bytes: &'static str, named: Option<&'static str>| {
        let path = named.unwrap_or("importlinter.toml");
        let projects = top
            .clone()
            .with_table(b"flat\n", &[], tabled(Some("shop")))
            .with_tool(b"tool\n", "importlinter", tabled(Some("shop")))
            .with_table(b"bare\n", &[], tabled(None));
        checked_toml(&[(path, bytes)], projects, named)
    };

    let flat = read("flat\n", None).unwrap();
    let tool = read("tool\n", None).unwrap();
    let bare = read("bare\n", None);
    let named = read("flat\n", Some("contracts.toml")).unwrap();

    assert_eq!(
        (flat.file.as_str(), &flat.report),
        ("importlinter.toml", &whole())
    );
    assert_eq!(
        (tool.file.as_str(), &tool.report),
        ("importlinter.toml", &whole())
    );
    assert!(matches!(bare, Err(Unchecked::NoFile { .. })), "{bare:?}");
    assert_eq!(
        (named.file.as_str(), &named.report),
        ("contracts.toml", &whole())
    );
}
