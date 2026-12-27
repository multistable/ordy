// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine in memory, the engine that builds the graph asked over the in-memory forms of the ports, and what a question is asked of; `refused.rs`, each refusal of a working tree; `marked.rs`, the external packages of the standard library; `questions.rs`, the questions `why`, `reach` and `dependents`; `kept.rs`, what a profile keeps for the next run; `kept_graph.rs` and `kept_stamps.rs`, the graph that a run takes from the last run of its place, and when it does not; `contracts.rs`, what a check in the compatible reading reads, and the graph that it keeps apart; `typical.rs`, what a profile says of a typical change; `taken.rs`, what a cut takes, held to the text written again.

use std::collections::BTreeMap;
use std::num::NonZeroU32;

use facts::{
    Body, ContentId, Defined, Definition, Enclosure, Extractor, Facts, Header, Import, Imported,
    Origin, ParseStatus, Place, Unparsed, Within,
};
use graph::Twice;
use ports::{
    MemoryCaches, MemoryFolders, MemoryParser, MemoryProjects, MemoryTree, Reading, Revision,
    StatedRoot, TreePath,
};

use super::frozen::answered;
use super::{Asked, Building, Engine, InMemory, Outside, Unanswered};
use crate::build::{AsRead, Stated, Threads};
use crate::profile::{
    Cycle, Dropped, Files, LeftOut, NotThrough, Passed, Profile, Root, Source, Unread, Why,
};
use crate::question::Unasked;

mod contracts;
mod kept;
mod kept_folders;
mod kept_graph;
mod kept_stamps;
mod marked;
mod possible;
mod questions;
mod refused;
mod revisions;
mod taken;
mod typical;

/// Returns a profile of `source` source files and nothing else.
fn of(source: u64) -> Profile {
    Profile::working(
        [0; 32],
        Files {
            source,
            test: 0,
            through_links: 0,
        },
        Vec::new(),
        Unread::default(),
    )
}

/// The engine in memory answers the profile that it was given for a folder, and the last one given.
///
/// Scenario: an engine in memory is given a profile for `.` and one for `src`, and then another for `src`; the profile of each folder is asked.
///
/// Expected behavior:
/// - the profile of `.` is the one given for it;
/// - the profile of `src` is the second one given for it.
#[test]
fn the_engine_in_memory_answers_the_profile_that_it_was_given_for_a_folder() {
    let engine = InMemory::new()
        .with_profile(".", of(1))
        .with_profile("src", of(2))
        .with_profile("src", of(3));

    assert_eq!(engine.profile(&Asked::at(".")), Ok(of(1)));
    assert_eq!(engine.profile(&Asked::at("src")), Ok(of(3)));
}

/// A folder that the engine in memory was given no answer for is not there.
///
/// Scenario: an engine in memory that holds `src` alone is asked the profile of `nope`, and one that holds nothing the profile of the current folder.
///
/// Expected behavior:
/// - each is unanswered for no such folder, with the folder as it was asked;
/// - the text of the first says that `nope` names no folder, and what to do.
#[test]
fn a_folder_that_the_engine_in_memory_was_given_no_answer_for_is_not_there() {
    let engine = InMemory::new().with_profile("src", of(1));

    let unanswered = engine.profile(&Asked::at("nope")).unwrap_err();

    assert_eq!(
        unanswered,
        Unasked::Unanswered(Unanswered::NoSuchFolder {
            folder: "nope".to_owned()
        })
    );
    assert_eq!(
        InMemory::new().profile(&Asked::here()),
        Err(Unasked::Unanswered(Unanswered::NoSuchFolder {
            folder: ".".to_owned()
        }))
    );
    assert_eq!(
        unanswered.to_string(),
        "`nope` names no folder. Ask of a folder that is there."
    );
}

/// A question that names no folder is asked of the current one, and one that names a folder of that folder, whole and as it was given.
///
/// Scenario: the graph asked is made with no folder, with a path of 300 characters, and with a path that opens and ends with a space.
///
/// Expected behavior:
/// - the first is asked of `.`;
/// - the second is asked of the path as it was given, all 300 characters of it;
/// - the third is asked of the path with both its spaces.
#[test]
fn a_question_that_names_no_folder_is_asked_of_the_current_one() {
    let long = "a".repeat(300);

    assert_eq!(Asked::here().folder(), ".");
    assert_eq!(Asked::here(), Asked::at("."));
    assert_eq!(Asked::at(long.clone()).folder(), long);
    assert_eq!(Asked::at(" src ").folder(), " src ");
}

/// Returns the facts of a file that the grammar admits whole and that imports each of `modules`, at its top level.
fn importing(modules: &[&str]) -> Facts {
    let place = Place {
        line: NonZeroU32::MIN,
        column: NonZeroU32::MIN,
    };
    Facts {
        header: Header {
            extractor: Extractor::new(1),
            content: ContentId::of(b""),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        enclosures: Vec::new(),
        definitions: Vec::new(),
        imports: modules
            .iter()
            .map(|module| Import {
                imported: Imported::Module {
                    module: (*module).to_owned(),
                    alias: None,
                },
                place,
                within: None,
                lazy: false,
                used_while_loading: None,
            })
            .collect(),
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

/// Returns the facts of the shop's four files that say more than their imports at the top level: the package's `__init__.py`, which imports `billing.invoice` and binds `rates`; `tax.py`, which takes `rates` from `billing`; `totals.py`, which imports `billing.invoice` in the body of its function `total`; and `broken.py`, which the grammar refuses.
fn said() -> [Facts; 4] {
    let place = Place {
        line: NonZeroU32::MIN,
        column: NonZeroU32::MIN,
    };
    let mut package = importing(&["billing.invoice"]);
    package.definitions = vec![Definition {
        defined: Defined::Assignment,
        name: "rates".to_owned(),
        place,
        within: None,
    }];
    let mut tax = importing(&[]);
    tax.imports = vec![Import {
        imported: Imported::Name {
            origin: Origin::Absolute {
                module: "billing".to_owned(),
            },
            name: "rates".to_owned(),
            alias: None,
        },
        place,
        within: None,
        lazy: false,
        used_while_loading: None,
    }];
    let mut later = importing(&["billing.invoice"]);
    later.enclosures = vec![Enclosure {
        within: Within::Body(Body::Function {
            name: "total".to_owned(),
        }),
        inside: None,
    }];
    if let Some(import) = later.imports.first_mut() {
        import.within = Some(0);
    }
    let mut refused = importing(&[]);
    refused.header.parse = ParseStatus::Invalid(vec![Unparsed {
        line: NonZeroU32::MIN,
        message: "expected an expression".to_owned(),
    }]);
    [package, tax, later, refused]
}

/// Returns the outside of a shop: at `shop`, a working tree with a `pyproject.toml` at its top and a package `billing` whose `invoice.py` and `ledger.py` import each other; whose `invoice.py` also imports `billing.totals`, and whose `totals.py` imports `billing.invoice` in the body of its function `total`, which loads later; and whose `__init__.py` imports `billing.invoice`, which loads the package on the way, and binds the name `rates`, so that `tax.py`'s `from billing import rates` may take the name and never load `rates.py`, which imports `billing.tax`. Beside it, `app.py` imports `billing.missing` and `tests.test_app`; `tests/test_app.py` imports `app`; `broken.py` is refused by the grammar; and a link `venv`. Each file's bytes are its own, and the parser reads each as its facts say; the reader of projects' files reads the shop's `pyproject.toml` as a form that this version does not read.
fn shop() -> Outside<MemoryFolders, MemoryParser, MemoryProjects, MemoryCaches> {
    let [package, tax, later, refused] = said();
    let files: [(&str, &str, Facts); 9] = [
        (
            "billing/__init__.py",
            "import billing.invoice\nrates = 1\n",
            package,
        ),
        ("billing/tax.py", "from billing import rates\n", tax),
        (
            "billing/rates.py",
            "import billing.tax\n",
            importing(&["billing.tax"]),
        ),
        (
            "billing/invoice.py",
            "import billing.ledger, billing.totals\n",
            importing(&["billing.ledger", "billing.totals"]),
        ),
        (
            "billing/ledger.py",
            "import billing.invoice\n",
            importing(&["billing.invoice"]),
        ),
        (
            "billing/totals.py",
            "def total():\n    import billing.invoice\n",
            later,
        ),
        (
            "app.py",
            "import billing.missing, tests.test_app\n",
            importing(&["billing.missing", "tests.test_app"]),
        ),
        ("tests/test_app.py", "import app\n", importing(&["app"])),
        ("broken.py", "def (\n", refused),
    ];
    let mut tree = MemoryTree::new(Revision::Working)
        .with_link(TreePath::new("venv").unwrap(), "/opt/env")
        .and_then(|tree| tree.with_file(TreePath::new("pyproject.toml").unwrap(), "[project]\n"))
        .unwrap();
    let mut parser = MemoryParser::new(importing(&[]));
    for (path, bytes, facts) in files {
        tree = tree.with_file(TreePath::new(path).unwrap(), bytes).unwrap();
        parser = parser.with(bytes.as_bytes(), facts);
    }
    Outside {
        trees: MemoryFolders::new()
            .with("shop", tree)
            .with_file("notes.txt")
            .with_unreadable("locked"),
        parser,
        projects: MemoryProjects::new().with(
            b"[project]\n",
            Reading::NotRead("`setup.py` stands beside the file".to_owned()),
        ),
        threads: Threads::ONE,
        caches: MemoryCaches::new(),
    }
}

/// The engine builds the profile of the working tree at the folder asked: its files of each kind, its roots with the project passed over, what its statements name outside it, its one cycle at import and the one that only possible edges close, and what was not read whole and was left out.
///
/// Scenario: the engine over the outside of a shop is asked the profile of `shop`.
///
/// Expected behavior:
/// - the profile is of the files as they stand;
/// - it holds 8 source files and 1 test file, `tests/test_app.py`;
/// - its one cycle holds `billing/invoice.py` and `billing/ledger.py`, and neither the package's `__init__.py`, joined by the package that loads on the way, nor `totals.py`, joined by an import that loads later, nor `app.py`, joined to a test file, nor `tax.py` and `rates.py`, joined only on the possible graph;
/// - the one cycle that only possible edges close holds `billing/rates.py` and `billing/tax.py`;
/// - the file not admitted is `broken.py`, no file is capped, and the one missing import is `app.py`'s `billing.missing`, of one statement, and no statement names an external package;
/// - the one link left out is `venv`, as leading outside the tree, and nothing else is left out;
/// - the one root is the top, inferred, and the top's project is passed over by its `pyproject.toml`, for a form that is not read.
#[test]
fn the_engine_builds_the_profile_of_the_working_tree_at_the_folder_asked() {
    let engine = Building::new(shop());

    let profile = engine.profile(&Asked::at("shop")).unwrap();

    assert_eq!(profile.revision(), &Revision::Working);
    assert_eq!(
        profile.files(),
        Files {
            source: 8,
            test: 1,
            through_links: 0
        }
    );
    let cycles: Vec<&[String]> = profile.cycles().iter().map(Cycle::files).collect();
    assert_eq!(cycles, [["billing/invoice.py", "billing/ledger.py"]]);
    assert_eq!(profile.unread().not_admitted(), ["broken.py"]);
    assert_eq!(profile.unread().capped(), Vec::<String>::new());
    let possible: Vec<&[String]> = profile.possible().iter().map(Cycle::files).collect();
    assert_eq!(possible, [["billing/rates.py", "billing/tax.py"]]);
    let imports = profile.imports();
    assert_eq!(
        (
            imports.missing_statements(),
            imports.missing_names(),
            imports.external()
        ),
        (1, 1, 0)
    );
    assert_eq!(
        profile.unread().left_out(),
        &LeftOut::new(
            vec![("venv".to_owned(), NotThrough::Outside)],
            Vec::new(),
            Vec::new()
        )
    );
    assert_eq!(
        profile.roots().used(),
        [Root {
            folder: ".".to_owned(),
            source: Source::Inferred
        }]
    );
    assert_eq!(
        profile.roots().passed(),
        [Passed {
            file: "pyproject.toml".to_owned(),
            why: Why::Form("`setup.py` stands beside the file".to_owned())
        }]
    );
}

/// The engine answers a given root under which no file of the codebase stands as a graph it could not build, a fault of its own.
///
/// Scenario: the engine over the outside of a shop is asked the profile of `shop` with the roots `billing` and `lib`, given in that order, and then with the root `billing` alone.
///
/// Expected behavior:
/// - the first is unanswered as a graph that could not be built, with the folder `shop` and the graph's own text of the root `lib`, which was given;
/// - the second is answered, with the same 9 files.
#[test]
fn the_engine_answers_a_given_root_that_holds_no_file_as_a_graph_it_could_not_build() {
    let engine = Building::new(shop());
    let roots =
        |roots: &[&str]| Asked::at("shop").with_roots(roots.iter().map(|root| (*root).to_owned()));

    let lib = engine.profile(&roots(&["billing", "lib"]));
    let billing = engine.profile(&roots(&["billing"])).unwrap();

    assert_eq!(
        lib,
        Err(Unasked::Unanswered(Unanswered::Unbuilt {
            folder: "shop".to_owned(),
            why: "The root `lib` was given, and no file of the codebase stands under it. Give a folder that holds a file that ends in `.py`, or give no root.".to_owned()
        }))
    );
    assert_eq!(
        billing.files(),
        Files {
            source: 8,
            test: 1,
            through_links: 0
        }
    );
}

/// The engine passes over a project whose file is invalid, roots it where it infers, and names it with why; and drops each stated root that holds no file, naming it with the file that states it, rooting the project where it infers where none of its stated roots holds a file.
///
/// Scenario: the engine over the outside of a shop is asked the profile of `shop`, with the reader of projects' files reading the shop's `pyproject.toml` as stating the root `nowhere` alone, which holds no file; then as an invalid file, `no TOML`; and then as stating `nowhere`, the top and `gone`.
///
/// Expected behavior:
/// - each gives the one cycle of the shop;
/// - the first is rooted at the top, inferred, drops `nowhere`, stated by `pyproject.toml`, and passes nothing over;
/// - the second is rooted at the top, inferred, drops nothing, and passes the top's project over by `pyproject.toml`, for its invalid file, `no TOML`;
/// - the third is rooted at the top, stated by `pyproject.toml`, passes nothing over, and drops `nowhere` and then `gone`, in the order stated, each stated by `pyproject.toml`.
#[test]
fn the_engine_passes_over_an_invalid_project_and_drops_each_stated_root_that_holds_no_file() {
    let reading = |read: Reading| {
        let outside = Outside {
            projects: MemoryProjects::new().with(b"[project]\n", read),
            ..shop()
        };
        Building::new(outside).profile(&Asked::at("shop"))
    };
    let dropped = |folders: &[&str]| -> Vec<Dropped> {
        folders
            .iter()
            .map(|folder| Dropped {
                folder: (*folder).to_owned(),
                file: "pyproject.toml".to_owned(),
                judged: None,
            })
            .collect()
    };

    let nowhere = reading(Reading::Roots(vec![StatedRoot::itself("nowhere")])).unwrap();
    let broken = reading(Reading::Invalid("no TOML".to_owned())).unwrap();
    let three = ["nowhere", ".", "gone"].map(StatedRoot::itself).to_vec();
    let dropping = reading(Reading::Roots(three)).unwrap();

    let root = |source: Source| {
        [Root {
            folder: ".".to_owned(),
            source,
        }]
    };
    for profile in [&nowhere, &broken, &dropping] {
        let cycles: Vec<&[String]> = profile.cycles().iter().map(Cycle::files).collect();
        assert_eq!(cycles, [["billing/invoice.py", "billing/ledger.py"]]);
    }
    assert_eq!(nowhere.roots().used(), root(Source::Inferred));
    assert_eq!(nowhere.roots().dropped(), dropped(&["nowhere"]));
    assert_eq!(nowhere.roots().passed(), []);
    assert_eq!(broken.roots().used(), root(Source::Inferred));
    assert_eq!(broken.roots().dropped(), []);
    assert_eq!(
        broken.roots().passed(),
        [Passed {
            file: "pyproject.toml".to_owned(),
            why: Why::Invalid("no TOML".to_owned()),
        }]
    );
    let stated = Source::Stated("pyproject.toml".to_owned());
    assert_eq!(dropping.roots().used(), root(stated));
    assert_eq!(dropping.roots().dropped(), dropped(&["nowhere", "gone"]));
    assert_eq!(dropping.roots().passed(), []);
}

/// A codebase as read that names a project twice, or a file twice with other facts, is a graph that the engine could not build.
///
/// Scenario: two codebases as read, as no tree gives one, are answered for the folder `shop` with no root given: one whose file `app.py` stands beside the project `lib` named twice; one that holds `app.py` twice, the second time importing `os`.
///
/// Expected behavior:
/// - the first is unanswered as a graph that could not be built, with the graph's own text of the project `lib` given twice;
/// - the second is unanswered so, with the graph's own text of the file `app.py` given twice.
#[test]
fn a_codebase_as_read_that_names_a_project_or_a_file_twice_is_a_graph_that_could_not_be_built() {
    let app = || "app.py".to_owned();
    let lib = || "lib".to_owned();
    let projects = AsRead {
        files: vec![(app(), importing(&[]))],
        bytes_of: Vec::new(),
        left_out: LeftOut::default(),
        cut: false,
        unfounded: Vec::new(),
        contents: BTreeMap::new(),
        projects: vec![
            Stated {
                folder: lib(),
                file: "lib/pyproject.toml".to_owned(),
                reading: Reading::Nothing,
            };
            2
        ],
    };
    let files = AsRead {
        files: vec![(app(), importing(&[])), (app(), importing(&["os"]))],
        bytes_of: Vec::new(),
        left_out: LeftOut::default(),
        cut: false,
        unfounded: Vec::new(),
        contents: BTreeMap::new(),
        projects: Vec::new(),
    };
    let unbuilt = |why: String| {
        Err(Unanswered::Unbuilt {
            folder: "shop".to_owned(),
            why,
        })
    };

    assert_eq!(
        answered("shop", &projects, &[], Revision::Working),
        unbuilt(graph::Unfound::Twice { project: lib() }.to_string())
    );
    assert_eq!(
        answered("shop", &files, &[], Revision::Working),
        unbuilt(Twice { path: app() }.to_string())
    );
}
