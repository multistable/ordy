// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine's migration of a folder held to what it writes: each file's whole text and how, and each refusal, over an outside in memory whose projects' reader writes a document as the names of its keys.

use std::fmt::Write as _;
use std::num::NonZeroU32;

use declarations::{Entry, Table, Value};
use facts::{ContentId, Extractor, Facts, Header, ParseStatus};
use ports::{
    Lists, MemoryCaches, MemoryFolders, MemoryParser, MemoryProjects, MemoryTree, NoDocument,
    Projects, Reading, Revision, TreePath,
};

use crate::build::Threads;
use crate::check::Unjudged;
use crate::compatible::Unchecked;
use crate::engine::{Asked, Building, Engine, Outside};
use crate::migrated::{How, Text, Unmigrated};
use crate::question::Unanswered;

/// Reads projects' files as the form in memory does, and writes a document as the name of each of its keys on a line of its own, each after the keys that lead to its table, and before what is asked of its lists, where that is an entry a line.
pub(super) struct Writing(pub(super) MemoryProjects);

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

    fn written(
        &self,
        document: &Table,
        at: &[&str],
        lists: Lists,
    ) -> Result<Option<String>, String> {
        let asked = match lists {
            Lists::Inline => "",
            Lists::EntryALine => ", an entry a line",
        };
        let mut text = String::new();
        for entry in &document.entries {
            let _ = writeln!(text, "{}{}{asked}", at.join("."), entry.key);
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
pub(super) fn empty() -> Facts {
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

/// Returns the tree of a shop, whose top also holds its contract file and `files`, each path with its bytes.
fn shop(files: &[(&str, &str)]) -> MemoryTree {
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
    tree
}

/// Returns what the engine answers of the migration of a shop, whose top also holds `files`, each path with its bytes, read by `projects`.
fn migrated<J: Projects + Send + Sync>(
    files: &[(&str, &str)],
    projects: J,
) -> Result<crate::migrated::Migrated, Unmigrated> {
    of(shop(files), projects)
}

/// Returns what the engine answers of the migration of `tree`, read by `projects`.
fn of<J: Projects + Send + Sync>(
    tree: MemoryTree,
    projects: J,
) -> Result<crate::migrated::Migrated, Unmigrated> {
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
pub(super) fn keys(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Returns each text's file and how it is written.
fn hows(texts: &[Text]) -> Vec<(&str, How)> {
    texts
        .iter()
        .map(|text| (text.file.as_str(), text.how.clone()))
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
                .map(|(file, how)| ((*file).to_owned(), how.clone()))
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
/// - `ordy.toml` is written after what it held, which is handed on, a blank line between;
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
            how: How::Appended {
                held: own.to_owned(),
            },
            text: "[impact]\n\nunits\n".to_owned(),
        })
    );
    assert_eq!(
        first(at_project),
        Some(Text {
            file: "pyproject.toml".to_owned(),
            how: How::Appended {
                held: project.to_owned(),
            },
            text: format!("{project}\ntool.ordyunits\n"),
        })
    );
}

/// Each key of a configuration that declares nothing is followed, and what follows it stands on a line of its own, after one blank line, however the file ends.
///
/// Scenario: the tree's `ordy.toml` holds `format_version`, `decline` and `impact`, the last with no line feed after it; then it ends with one; then with a blank line; and then it holds nothing.
///
/// Expected behavior:
/// - each is followed: with no line feed, by one and a blank line; with one, by a blank line; and with a blank line, or nothing, at once.
#[test]
fn what_follows_a_configuration_stands_after_one_blank_line() {
    let held = "format_version = 0\ndecline = []\nimpact = {}";
    let ends = [
        (held.to_owned(), "\n\n"),
        (format!("{held}\n"), "\n"),
        (format!("{held}\n\n"), ""),
        (String::new(), ""),
    ];
    let nothing = || {
        let empty = Value::Table(Table {
            line: 3,
            entries: Vec::new(),
        });
        let values = [
            ("format_version", Value::Whole(0)),
            ("decline", Value::List(Vec::new())),
            ("impact", empty),
        ];
        let entries = (1..).zip(values).map(|(line, (key, value))| Entry {
            key: key.to_owned(),
            line,
            value,
        });
        Ok(Some(Table {
            line: 1,
            entries: entries.collect(),
        }))
    };

    for (own, parted) in ends {
        let read = MemoryProjects::new().with_document(own.as_bytes(), &[], nothing());
        let migrated = migrated(&[("ordy.toml", &own)], Writing(read));

        let text = migrated.map(|migrated| migrated.texts.into_iter().next());
        let expected = Text {
            file: "ordy.toml".to_owned(),
            how: How::Appended { held: own.clone() },
            text: format!("{own}{parted}units\n"),
        };
        assert_eq!(text, Ok(Some(expected)));
    }
}

/// A configuration that declares something is refused, as is a file where the migration makes one, and two configurations at the top.
///
/// Scenario: the tree's `ordy.toml` holds `forbid`; then its `shop/ordy.toml` holds `forbid`, where the migration makes a local file; then `lib/ordy.toml`, where it makes none, holds `forbid`; then both `ordy.toml` and a `[tool.ordy]` stand.
///
/// Expected behavior:
/// - the first is `already_declared`, at the key and its line;
/// - the second is that a file stands where one is made;
/// - the third is `already_declared` of the local file;
/// - the last is two configurations of the folder, found as the graph's roots are read, before the graph is built.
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
        Err(Unmigrated::Unchecked(Unchecked::Unanswered(
            Unanswered::TwoConfigurations {
                folder: "shop".to_owned()
            }
        )))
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

/// What a check would not read is refused before anything is written: what the top holds with what the migration declares after it, and a local file, each as the check refuses it.
///
/// Scenario: the shop migrated where the reader reads the whole text of `ordy.toml`, `[impact]` and what follows it, as a table that holds the key `unit`; and where it reads the text of `shop/ordy.toml` so.
///
/// Expected behavior:
/// - each is refused as a check refuses the key that no version knows, with the file and the key.
#[test]
fn what_a_check_would_not_read_is_refused() {
    let miskeyed = || Ok(Some(keys(&["unit"])));
    let top = MemoryProjects::new()
        .with_keys(b"[impact]\n", &[], Ok(Some(keys(&["impact"]))))
        .with_keys(b"[impact]\n\nunits\n", &[], miskeyed());
    let local = MemoryProjects::new().with_keys(b"forbid\n", &[], miskeyed());

    let top = migrated(&[("ordy.toml", "[impact]\n")], Writing(top));
    let local = migrated(&[], Writing(local));

    let refused = |answer: Result<crate::migrated::Migrated, Unmigrated>| match answer {
        Err(Unmigrated::Unread(Unjudged::UnknownKey { file, key, .. })) => Some((file, key)),
        Ok(_) | Err(_) => None,
    };
    let unit = |file: &str| Some((file.to_owned(), "unit".to_owned()));
    assert_eq!(refused(top), unit("ordy.toml"));
    assert_eq!(refused(local), unit("shop/ordy.toml"));
}

/// No file is made where git ignores it, so that no commit would carry it, or beneath a link, where a check would read it at two paths.
///
/// Scenario: the shop, whose `.gitignore` ignores `shop/ordy.toml` on its third line; and the shop's package in `lib/shop`, to which a link `shop` at the top leads.
///
/// Expected behavior:
/// - the first is refused as unwritten, naming the file, the rule's line and its file;
/// - the second is refused as unwritten, naming the link.
#[test]
fn a_file_that_git_ignores_or_a_link_leads_to_is_not_made() {
    let path = |text: &str| TreePath::new(text.as_bytes()).unwrap();
    let ignored = shop(&[]).ignoring(
        path("shop/ordy.toml"),
        ".gitignore",
        NonZeroU32::new(3).unwrap(),
    );
    let mut linked = MemoryTree::new(Revision::Working)
        .with_file(path(".importlinter"), CONTRACTS)
        .unwrap()
        .with_link(path("shop"), "lib/shop")
        .unwrap();
    for file in ["lib/shop/__init__.py", "lib/shop/a.py", "lib/shop/b.py"] {
        linked = linked.with_file(path(file), "").unwrap();
    }

    let answers = [
        of(ignored, Writing(MemoryProjects::new())),
        of(linked, Writing(MemoryProjects::new())),
    ];

    let told = answers.map(|answer| match answer {
        Err(Unmigrated::Unwritten { file, why }) => (file, why),
        answered => (String::new(), format!("{answered:?}")),
    });
    assert_eq!(
        told,
        [
            (
                "shop/ordy.toml",
                "git ignores it, by line 3 of `.gitignore`, so that no commit carries the rules"
            ),
            (
                "shop/ordy.toml",
                "`shop` is a link, and a check would read the file where the link leads too"
            )
        ]
        .map(|(file, why)| (file.to_owned(), why.to_owned()))
    );
}

/// Nothing is written over the file that a link at the top leads to.
///
/// Scenario: the shop's `ordy.toml` is a link to `settings/ordy-shared.toml`, which holds `[impact]` alone.
///
/// Expected behavior:
/// - the migration is refused, since a file stands where it writes.
#[test]
fn a_configuration_read_through_a_link_is_not_followed() {
    let held = "[impact]\n";
    let tree = shop(&[("settings/ordy-shared.toml", held)])
        .with_link(
            TreePath::new(b"ordy.toml").unwrap(),
            "settings/ordy-shared.toml",
        )
        .unwrap();
    let read = MemoryProjects::new().with_keys(held.as_bytes(), &[], Ok(Some(keys(&["impact"]))));

    let answer = of(tree, Writing(read));

    assert_eq!(
        answer,
        Err(Unmigrated::OutputExists {
            file: "ordy.toml".to_owned()
        })
    );
}
