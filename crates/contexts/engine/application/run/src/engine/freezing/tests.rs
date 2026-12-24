// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine's freezing of a folder held to what it answers: the flat file to make, with its text, and each refusal, over an outside in memory.

use declarations::{Entry, Table, Value};
use facts::{ContentId, Extractor, Facts, Header, ParseStatus};
use ports::{
    MemoryCaches, MemoryFolders, MemoryParser, MemoryProjects, MemoryTree, Revision, TreePath,
};

use crate::build::Threads;
use crate::check::Unjudged;
use crate::engine::{Asked, Building, Engine, Outside};
use crate::flat::{Frozen, Unfrozen};
use crate::migrated::How;

/// The bytes of the shop's `ordy.toml`, whose document each test gives.
const OWN: &str = "# the rules\n";

/// Returns the entry of `key` at `line` with the text `text`.
fn text(key: &str, line: u32, text: &str) -> Entry {
    Entry {
        key: key.to_owned(),
        line,
        value: Value::Text(text.to_owned()),
    }
}

/// Returns the document of a shop whose `a` never reaches its `b`: one forbid, `apart`, at line 1.
fn apart() -> Table {
    let forbid = Table {
        line: 1,
        entries: vec![
            text("id", 2, "apart"),
            text("from", 3, "shop/a.py"),
            text("to", 4, "shop/b.py"),
        ],
    };
    Table {
        line: 1,
        entries: vec![Entry {
            key: "forbid".to_owned(),
            line: 1,
            value: Value::List(vec![(1, Value::Table(forbid))]),
        }],
    }
}

/// Returns the facts of a file that the grammar admits whole and that imports nothing.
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
    }
}

/// Returns what the engine answers of the freezing of a shop, whose top also holds `files`, each path with its bytes, and whose `ordy.toml`, where it holds one, reads as `document`, into the file at `out`.
fn frozen(files: &[(&str, &str)], document: Table, out: &str) -> Result<Frozen, Unfrozen> {
    let projects = MemoryProjects::new().with_document(OWN.as_bytes(), &[], Ok(Some(document)));
    read_by(projects, files, out)
}

/// Returns what the engine answers of the freezing of the shop of [`frozen`], whose projects' files `projects` reads.
fn read_by(
    projects: MemoryProjects,
    files: &[(&str, &str)],
    out: &str,
) -> Result<Frozen, Unfrozen> {
    let mut tree = MemoryTree::new(Revision::Working);
    let shop = ["shop/__init__.py", "shop/a.py", "shop/b.py"].map(|path| (path, ""));
    for (path, bytes) in shop.iter().chain(files) {
        tree = tree
            .with_file(TreePath::new(path.as_bytes()).unwrap(), *bytes)
            .unwrap();
    }
    let engine = Building::new(Outside {
        trees: MemoryFolders::new().with("shop", tree),
        parser: MemoryParser::new(blank()),
        projects,
        threads: Threads::ONE,
        caches: MemoryCaches::new(),
    });
    engine.freeze(&Asked::at("shop"), out)
}

/// A folder's rules freeze into one flat file, which the answer hands the caller to make, with its text.
///
/// Scenario: a shop whose `ordy.toml` forbids `shop/a.py` to reach `shop/b.py`, frozen into `./flat.ini`.
///
/// Expected behavior:
/// - the file is `flat.ini`, from the top, and it holds one contract;
/// - the one file to make is `flat.ini`, created, whose text holds the forbidden contract `apart` under the root package `shop`;
/// - the rule is listed widened, since the flat file judges the test files that the native universe leaves out.
#[test]
fn a_folder_s_rules_freeze_into_one_flat_file_that_the_caller_makes() {
    let frozen = frozen(&[("ordy.toml", OWN)], apart(), "./flat.ini").unwrap();

    assert_eq!((frozen.file.as_str(), frozen.contracts), ("flat.ini", 1));
    let made: Vec<(&str, How)> = frozen
        .texts
        .iter()
        .map(|text| (text.file.as_str(), text.how.clone()))
        .collect();
    assert_eq!(made, [("flat.ini", How::Created)]);
    let text = &frozen.texts[0].text;
    for line in [
        "root_packages =\n    shop\n",
        "[importlinter:contract:apart]\n",
        "type = forbidden\n",
    ] {
        assert!(text.contains(line), "{line:?} in {text}");
    }
    let widened: Vec<&str> = frozen
        .listed
        .iter()
        .map(|listed| listed.id.as_str())
        .collect();
    assert!(widened.contains(&"apart"), "{widened:?}");
}

/// A folder that declares no rule and no unit is refused, and so is one where a file of the tree stands at the path asked.
///
/// Scenario: a shop with no configuration; one whose `ordy.toml` declares nothing; and one whose rules are frozen into `setup.cfg`, which stands, and into `./setup.cfg`.
///
/// Expected behavior:
/// - the first two are refused `NoConfiguration`, naming the folder;
/// - the third and the fourth are refused `OutputExists`, each naming `setup.cfg`, its path from the top.
#[test]
fn a_folder_that_declares_nothing_or_whose_file_stands_is_refused() {
    let empty = || Table {
        line: 1,
        entries: Vec::new(),
    };
    let nothing = Err(Unfrozen::NoConfiguration {
        folder: "shop".to_owned(),
    });
    let stands = Err(Unfrozen::OutputExists {
        file: "setup.cfg".to_owned(),
    });
    let rules = [("ordy.toml", OWN), ("setup.cfg", "[metadata]\n")];

    let answered = [
        frozen(&[], empty(), "flat.ini"),
        frozen(&[("ordy.toml", OWN)], empty(), "flat.ini"),
        frozen(&rules, apart(), "setup.cfg"),
        frozen(&rules, apart(), "./setup.cfg"),
    ];

    assert_eq!(answered, [nothing.clone(), nothing, stands.clone(), stands]);
}

/// A configuration whose policy names no test is refused as a check refuses it, though no rule of it is frozen.
///
/// Scenario: a shop that holds no test, whose `ordy.toml` holds the rule `apart` and an `[impact]` whose `suite` is `//checks`.
///
/// Expected behavior:
/// - the freezing is refused `InvalidConfiguration`, naming `ordy.toml`.
#[test]
fn a_policy_that_names_no_test_is_refused_as_a_check_refuses_it() {
    let suite = ports::Value::Text("//checks".to_owned());
    let policy = std::iter::once(("suite".to_owned(), suite)).collect();
    let mut document = apart();
    document.entries.push(Entry {
        key: "impact".to_owned(),
        line: 5,
        value: Value::Table(Table {
            line: 5,
            entries: Vec::new(),
        }),
    });
    let projects = MemoryProjects::new()
        .with_document(OWN.as_bytes(), &[], Ok(Some(document)))
        .with_keys(
            OWN.as_bytes(),
            &["impact"],
            Ok(Some(vec!["suite".to_owned()])),
        )
        .with_table(OWN.as_bytes(), &["impact"], policy);

    let answered = read_by(projects, &[("ordy.toml", OWN)], "flat.ini");

    let Err(Unfrozen::Unread(Unjudged::InvalidConfiguration { file, .. })) = answered else {
        panic!("{answered:?}");
    };
    assert_eq!(file, "ordy.toml");
}

/// A folder whose declarations hold no rule that a contract says is refused, and no file is made: one that declares an open unit alone, and one whose one rule is left out.
///
/// Scenario: a shop whose `ordy.toml` declares only an open `[[units]]` of `shop`; and one whose one forbid, `apart`, only reports its breaches.
///
/// Expected behavior:
/// - each is refused `NothingToFreeze`, naming the folder, the first with nothing listed, since it declares no rule, and the second with `apart` left out.
#[test]
fn a_folder_whose_rules_freeze_to_no_contract_is_refused() {
    let units = Table {
        line: 1,
        entries: vec![
            text("match", 1, "shop"),
            Entry {
                key: "open".to_owned(),
                line: 1,
                value: Value::Boolean(true),
            },
        ],
    };
    let open = Table {
        line: 1,
        entries: vec![Entry {
            key: "units".to_owned(),
            line: 1,
            value: Value::List(vec![(1, Value::Table(units))]),
        }],
    };
    let mut reported = apart();
    if let Some(Entry {
        value: Value::List(forbids),
        ..
    }) = reported.entries.first_mut()
        && let Some((_, Value::Table(forbid))) = forbids.first_mut()
    {
        forbid.entries.push(text("mode", 5, "report"));
    }
    let own = [("ordy.toml", OWN)];

    let answered = [
        frozen(&own, open, "flat.ini"),
        frozen(&own, reported, "flat.ini"),
    ];

    let told = answered.map(|answered| match answered {
        Err(Unfrozen::NothingToFreeze { folder, listed }) => {
            let listed = listed.into_iter().map(|one| (one.id, one.listing));
            (folder, listed.collect::<Vec<_>>())
        }
        other => panic!("{other:?}"),
    });
    let apart = ("apart".to_owned(), compat::Listing::LeftOut);
    let shop = "shop".to_owned();
    assert_eq!(told, [(shop.clone(), Vec::new()), (shop, vec![apart])]);
}
