// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine's migration of a folder held to what it writes: each file's whole text and how, and each refusal, over an outside in memory whose projects' reader writes a document as the names of its keys.

use std::fmt::Write as _;

use declarations::Table;
use facts::{ContentId, Extractor, Facts, Header, ParseStatus};
use ports::{
    MemoryCaches, MemoryFolders, MemoryParser, MemoryProjects, MemoryTree, NoDocument, Projects,
    Reading, Revision, TreePath,
};

use crate::build::Threads;
use crate::compatible::Unchecked;
use crate::engine::{Asked, Building, Engine, Outside};
use crate::migrated::{How, Text, Unmigrated};

/// Reads projects' files as the form in memory does, and writes a document as the name of each of its keys on a line of its own, each after the keys that lead to its table.
struct Writing(MemoryProjects);

impl Projects for Writing {
    fn reading(
        &self,
        folder: &str,
        file: &[u8],
        paths: &[String],
        beside: &[ports::Beside],
    ) -> Reading {
        self.0.reading(folder, file, paths, beside)
    }

    fn document(&self, file: &[u8], at: &[&str]) -> Result<Option<Table>, NoDocument> {
        self.0.document(file, at)
    }

    fn written(&self, document: &Table, at: &[&str]) -> Result<Option<String>, String> {
        let mut text = String::new();
        for entry in &document.entries {
            let _ = writeln!(text, "{}{}", at.join("."), entry.key);
        }
        Ok(Some(text))
    }

    fn reader(&self) -> u32 {
        self.0.reader()
    }
}

/// The contract file: the shop's `a` never reaches its `b`.
const CONTRACTS: &str = "[importlinter]\nroot_package = shop\n\n[importlinter:contract:apart]\nname = Apart\ntype = forbidden\nsource_modules =\n    shop.a\nforbidden_modules =\n    shop.b\n";

/// Returns the facts of a file that the grammar admits whole and that imports nothing.
fn empty() -> Facts {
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
    }
}

/// Returns what the engine answers of the migration of a shop, whose top also holds `files`, each path with its bytes, read by `projects`.
fn migrated<J: Projects + Send + Sync>(
    files: &[(&str, &str)],
    projects: J,
) -> Result<crate::migrated::Migrated, Unmigrated> {
    let mut tree = MemoryTree::new(Revision::Working);
    for path in ["shop/__init__.py", "shop/a.py", "shop/b.py"] {
        tree = tree
            .with_file(TreePath::new(path.as_bytes()).unwrap(), "")
            .unwrap();
    }
    for (path, bytes) in [(".importlinter", CONTRACTS)].iter().chain(files) {
        tree = tree
            .with_file(TreePath::new(path.as_bytes()).unwrap(), *bytes)
            .unwrap();
    }
    let engine = Building::new(Outside {
        trees: MemoryFolders::new().with("shop", tree),
        parser: MemoryParser::new(empty()),
        projects,
        threads: Threads::ONE,
        caches: MemoryCaches::new(),
    });
    engine.migrate(&Asked::at("shop"), None)
}

/// Returns `names` as the keys that a form in memory gives a table.
fn keys(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Returns each text's file and how it is written.
fn hows(texts: &[Text]) -> Vec<(&str, How)> {
    texts
        .iter()
        .map(|text| (text.file.as_str(), text.how))
        .collect()
}

/// A migration into a tree with no configuration makes the configuration at the top and the local file beneath it.
///
/// Scenario: the shop's contract migrated, with no configuration in the tree.
///
/// Expected behavior:
/// - the contract file read is `.importlinter`;
/// - `ordy.toml` and `shop/ordy.toml` are each made.
#[test]
fn a_migration_makes_the_top_and_the_local_file() {
    let migrated = migrated(&[], Writing(MemoryProjects::new()));

    let migrated = migrated.map(|migrated| {
        (
            migrated.file.clone(),
            hows(&migrated.texts)
                .iter()
                .map(|(file, how)| ((*file).to_owned(), *how))
                .collect::<Vec<_>>(),
        )
    });
    assert_eq!(
        migrated,
        Ok((
            ".importlinter".to_owned(),
            vec![
                ("ordy.toml".to_owned(), How::Created),
                ("shop/ordy.toml".to_owned(), How::Created)
            ]
        ))
    );
}

/// A configuration at the top that declares nothing is kept, and what the migration declares follows it.
///
/// Scenario: the tree's `ordy.toml` holds `[impact]` alone; and then its `pyproject.toml` holds a `[tool.ordy]` of `impact` alone.
///
/// Expected behavior:
/// - `ordy.toml` is written after what it held, a blank line between;
/// - the project's file is written after what it held, each key under `tool.ordy`, and no `ordy.toml` is made.
#[test]
fn a_configuration_that_declares_nothing_is_followed() {
    let own = "[impact]\n";
    let project = "[project]\nname = \"shop\"\n\n[tool.ordy.impact]\n";
    let own_read =
        MemoryProjects::new().with_keys(own.as_bytes(), &[], Ok(Some(keys(&["impact"]))));
    let project_read = MemoryProjects::new().with_keys(
        project.as_bytes(),
        &["tool", "ordy"],
        Ok(Some(keys(&["impact"]))),
    );

    let at_own = migrated(&[("ordy.toml", own)], Writing(own_read));
    let at_project = migrated(&[("pyproject.toml", project)], Writing(project_read));

    let first = |migrated: Result<crate::migrated::Migrated, Unmigrated>| {
        migrated
            .ok()
            .and_then(|migrated| migrated.texts.into_iter().next())
    };
    assert_eq!(
        first(at_own),
        Some(Text {
            file: "ordy.toml".to_owned(),
            how: How::Appended,
            text: "[impact]\n\nunits\n".to_owned(),
        })
    );
    assert_eq!(
        first(at_project),
        Some(Text {
            file: "pyproject.toml".to_owned(),
            how: How::Appended,
            text: format!("{project}\ntool.ordyunits\n"),
        })
    );
}

/// A configuration that declares something is refused, as is a file where the migration makes one, and two configurations at the top.
///
/// Scenario: the tree's `ordy.toml` holds `forbid`; then its `shop/ordy.toml` holds `forbid`, where the migration makes a local file; then `lib/ordy.toml`, where it makes none, holds `forbid`; then both `ordy.toml` and a `[tool.ordy]` stand.
///
/// Expected behavior:
/// - the first is `already_declared`, at the key and its line;
/// - the second is that a file stands where one is made;
/// - the third is `already_declared` of the local file;
/// - the last is two configurations.
#[test]
fn a_tree_that_declares_already_is_refused() {
    let forbid = "forbid = []\n";
    let declared = |file: &str| {
        Err(Unmigrated::AlreadyDeclared {
            file: file.to_owned(),
            line: 1,
            key: "forbid".to_owned(),
        })
    };
    let read =
        || MemoryProjects::new().with_keys(forbid.as_bytes(), &[], Ok(Some(keys(&["forbid"]))));

    let top = migrated(&[("ordy.toml", forbid)], Writing(read()));
    let made = migrated(&[("shop/ordy.toml", forbid)], Writing(read()));
    let other = migrated(&[("lib/ordy.toml", forbid)], Writing(read()));
    let both = migrated(
        &[
            ("ordy.toml", "[impact]\n"),
            ("pyproject.toml", "[tool.ordy]\n"),
        ],
        Writing(
            MemoryProjects::new()
                .with_keys(b"[impact]\n", &[], Ok(Some(keys(&["impact"]))))
                .with_keys(b"[tool.ordy]\n", &["tool", "ordy"], Ok(Some(keys(&[])))),
        ),
    );

    assert_eq!(top, declared("ordy.toml"));
    assert_eq!(
        made,
        Err(Unmigrated::OutputExists {
            file: "shop/ordy.toml".to_owned()
        })
    );
    assert_eq!(other, declared("lib/ordy.toml"));
    assert_eq!(
        both,
        Err(Unmigrated::TwoConfigurations {
            folder: "shop".to_owned()
        })
    );
}

/// A folder with no contract file, and a reader of projects' files that writes no TOML, are each refused, and nothing is written.
///
/// Scenario: the shop migrated with the contract file removed by asking for another file; and migrated through the form in memory, which writes no TOML.
///
/// Expected behavior:
/// - the first is refused as a check in the compatible reading is;
/// - the second is that the file at the top is not written.
#[test]
fn a_migration_that_cannot_be_read_or_written_is_refused() {
    let engine = Building::new(Outside {
        trees: MemoryFolders::new().with("shop", MemoryTree::new(Revision::Working)),
        parser: MemoryParser::new(empty()),
        projects: Writing(MemoryProjects::new()),
        threads: Threads::ONE,
        caches: MemoryCaches::new(),
    });

    let none = engine.migrate(&Asked::at("shop"), Some("other.ini"));
    let unwritten = migrated(&[], MemoryProjects::new());

    assert_eq!(
        none,
        Err(Unmigrated::Unchecked(Unchecked::NoFile {
            folder: "shop".to_owned(),
            file: "other.ini".to_owned()
        }))
    );
    assert!(matches!(
        unwritten,
        Err(Unmigrated::Unwritten { file, .. }) if file == "ordy.toml"
    ));
}
