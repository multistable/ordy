// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine's draft of a folder held to what it answers: the units and the configuration to write, the draft of no unit, and each refusal, over an outside in memory whose projects' reader writes a document as the names of its keys.

use std::num::NonZeroU32;

use ports::{
    MemoryCaches, MemoryFolders, MemoryParser, MemoryProjects, MemoryTree, Projects, Revision,
    TreePath,
};

use crate::build::Threads;
use crate::check::Unjudged;
use crate::drafted::Draft;
use crate::engine::migrating::tests::{Writing, empty, keys};
use crate::engine::{Asked, Building, Engine, Outside, Unanswered};
use crate::migrated::{How, Text, Unmigrated};
use crate::resolve::{Side, Unresolved};

/// The files of a shop of two modules, each with no text.
const SHOP: [(&str, &str); 3] = [
    ("shop/__init__.py", ""),
    ("shop/a.py", ""),
    ("shop/b.py", ""),
];

/// Returns a tree that holds `files`, each path with its bytes.
fn tree(files: &[(&str, &str)]) -> MemoryTree {
    let mut tree = MemoryTree::new(Revision::Working);
    for (path, bytes) in files {
        tree = tree
            .with_file(TreePath::new(path.as_bytes()).unwrap(), *bytes)
            .unwrap();
    }
    tree
}

/// Returns what the engine answers of the draft of `tree`, read by `projects`.
fn drafted<J: Projects + Send + Sync>(tree: MemoryTree, projects: J) -> Result<Draft, Unmigrated> {
    answered(tree, projects, &Asked::at("shop"))
}

/// Returns what the engine answers of the draft that `asked` asks of `tree`, read by `projects`.
fn answered<J: Projects + Send + Sync>(
    tree: MemoryTree,
    projects: J,
    asked: &Asked,
) -> Result<Draft, Unmigrated> {
    let engine = Building::new(Outside {
        trees: MemoryFolders::new().with("shop", tree),
        parser: MemoryParser::new(empty()),
        projects,
        threads: Threads::ONE,
        caches: MemoryCaches::new(),
    });
    engine.draft(asked)
}

/// Returns a reader of projects' files that reads each of `files`' bytes, at the keys given with it, as a table of the keys given.
fn reading(files: &[(&str, &[&str], &[&str])]) -> Writing {
    let read = files
        .iter()
        .fold(MemoryProjects::new(), |read, (text, at, held)| {
            read.with_keys(text.as_bytes(), at, Ok(Some(keys(held))))
        });
    Writing(read)
}

/// A draft declares the units of the tree in one configuration at the top.
///
/// Scenario: a shop of two modules, with no configuration.
///
/// Expected behavior:
/// - its units are `a` and `b`, in that order, and its file is `ordy.toml`;
/// - the one file to write is that one, made, and holds the units alone, written with an entry a line in its lists.
#[test]
fn a_draft_declares_its_units_in_one_configuration_at_the_top() {
    let draft = drafted(tree(&SHOP), reading(&[])).unwrap();

    let names: Vec<&str> = draft.units.iter().map(|unit| unit.name.as_str()).collect();
    assert_eq!(names, ["a", "b"]);
    assert_eq!(draft.file.as_deref(), Some("ordy.toml"));
    assert_eq!(
        draft.texts,
        [Text {
            file: "ordy.toml".to_owned(),
            how: How::Created,
            text: "units, an entry a line\n".to_owned(),
        }]
    );
}

/// A configuration that declares nothing is followed, and stays as it was, in its own file or the project's.
///
/// Scenario: the shop's `ordy.toml` holds `[impact]` alone; and then its `pyproject.toml` holds a `[tool.ordy]` of `impact` alone.
///
/// Expected behavior:
/// - the units follow what `ordy.toml` held, which is handed on, after a blank line;
/// - they follow what `pyproject.toml` held, under `tool.ordy`, and the draft's file is that one.
#[test]
fn a_draft_follows_a_configuration_that_declares_nothing() {
    let own = "[impact]\n";
    let project = "[tool.ordy.impact]\n";
    let at_own = drafted(
        tree(&[&SHOP[..], &[("ordy.toml", own)]].concat()),
        reading(&[(own, &[], &["impact"])]),
    );
    let at_project = drafted(
        tree(&[&SHOP[..], &[("pyproject.toml", project)]].concat()),
        reading(&[(project, &["tool", "ordy"], &["impact"])]),
    );

    let written = |draft: Result<Draft, Unmigrated>| {
        let draft = draft.unwrap();
        let texts = draft.texts.into_iter();
        let texts: Vec<_> = texts.map(|text| (text.how, text.text)).collect();
        (draft.file.unwrap_or_default(), texts)
    };
    let followed = |file: &str, held: &str, text: &str| {
        let held = held.to_owned();
        (
            file.to_owned(),
            vec![(How::Appended { held }, text.to_owned())],
        )
    };
    assert_eq!(
        written(at_own),
        followed("ordy.toml", own, "[impact]\n\nunits, an entry a line\n")
    );
    assert_eq!(
        written(at_project),
        followed(
            "pyproject.toml",
            project,
            "[tool.ordy.impact]\n\ntool.ordyunits, an entry a line\n"
        )
    );
}

/// A tree with no level of two units is a draft of none, for which nothing is written.
///
/// Scenario: a tree of one module alone.
///
/// Expected behavior:
/// - the draft holds no unit, names no file and has none to write.
#[test]
fn a_tree_of_one_module_drafts_no_unit_and_no_file() {
    let draft = drafted(tree(&[("shop.py", "")]), reading(&[]));

    assert_eq!(
        draft,
        Ok(Draft {
            file: None,
            units: Vec::new(),
            texts: Vec::new(),
        })
    );
}

/// A tree that declares something, at the top or beneath it, is refused, as are two configurations, whether or not a unit would be drafted.
///
/// Scenario: a tree whose files make no graph of two units holds `forbid` in its `ordy.toml`; then the shop holds it in `shop/ordy.toml`; then both an `ordy.toml` and a `[tool.ordy]` stand at the top.
///
/// Expected behavior:
/// - the first two are `already_declared`, each with its file, the key and its line;
/// - the third is two configurations.
#[test]
fn a_tree_that_declares_something_is_not_drafted() {
    let forbid = "forbid = []\n";
    let declared = |file: &str| {
        Err(Unmigrated::AlreadyDeclared {
            file: file.to_owned(),
            line: 1,
            key: "forbid".to_owned(),
        })
    };
    let read = || reading(&[(forbid, &[], &["forbid"])]);

    let top = drafted(tree(&[("shop.py", ""), ("ordy.toml", forbid)]), read());
    let local = [&SHOP[..], &[("shop/ordy.toml", forbid)]].concat();
    let local = drafted(tree(&local), read());
    let table = ("pyproject.toml", "[tool.ordy]\n");
    let both = [&SHOP[..], &[("ordy.toml", "[impact]\n"), table]].concat();
    let both = drafted(
        tree(&both),
        reading(&[
            ("[impact]\n", &[], &["impact"]),
            ("[tool.ordy]\n", &["tool", "ordy"], &[]),
        ]),
    );

    assert_eq!(top, declared("ordy.toml"));
    assert_eq!(local, declared("shop/ordy.toml"));
    assert_eq!(
        both,
        Err(Unmigrated::Unread(Unjudged::TwoConfigurations {
            folder: "shop".to_owned()
        }))
    );
}

/// A configuration that no commit would carry is not made, and nothing is written over one that is read through a link.
///
/// Scenario: the shop's `.gitignore` ignores `ordy.toml` on its third line; and then its `ordy.toml` is a link to `settings.toml`, which holds `[impact]` alone.
///
/// Expected behavior:
/// - the first is refused as unwritten, with the rule's line and its file;
/// - the second is refused, since a file stands where the draft is written.
#[test]
fn a_configuration_that_no_commit_would_carry_is_not_made() {
    let path = |text: &str| TreePath::new(text.as_bytes()).unwrap();
    let ignored =
        tree(&SHOP).ignoring(path("ordy.toml"), ".gitignore", NonZeroU32::new(3).unwrap());
    let linked = tree(&[&SHOP[..], &[("settings.toml", "[impact]\n")]].concat())
        .with_link(path("ordy.toml"), "settings.toml")
        .unwrap();

    let ignored = drafted(ignored, reading(&[]));
    let linked = drafted(linked, reading(&[("[impact]\n", &[], &["impact"])]));

    let file = "ordy.toml".to_owned();
    assert_eq!(
        ignored,
        Err(Unmigrated::Unwritten {
            file: file.clone(),
            why: "git ignores it, by line 3 of `.gitignore`, so that no commit carries the rules"
                .to_owned(),
        })
    );
    assert_eq!(linked, Err(Unmigrated::OutputExists { file }));
}

/// A draft that a check would not keep is refused as a graph that is not built is, with what does not hold, and nothing is written.
///
/// Scenario: the shop stands under the root `old*`, so that the match of each of its units is a glob, whose `*` names both.
///
/// Expected behavior:
/// - the draft is refused as unbuilt, of the folder asked, and says that two units have the name.
#[test]
fn a_draft_that_a_check_would_not_keep_is_refused() {
    let files = SHOP.map(|(path, bytes)| (format!("old*/{path}"), bytes));
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, bytes)| (path.as_str(), *bytes))
        .collect();

    let asked = Asked::at("shop").with_roots(["old*".to_owned()]);
    let refused = answered(tree(&files), reading(&[]), &asked);

    let Err(Unmigrated::Unread(Unjudged::Unresolved(Unresolved::Unanswered {
        side: Side::Head,
        unanswered: Unanswered::Unbuilt { folder, why },
    }))) = refused
    else {
        panic!("{refused:?}");
    };
    assert_eq!(folder, "shop");
    assert!(why.starts_with("two units are named `unit:"), "{why}");
}
