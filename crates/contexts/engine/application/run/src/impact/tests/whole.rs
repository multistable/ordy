// SPDX-License-Identifier: MIT OR Apache-2.0
//! The head of a range linked whole where its base's layer of names does not answer the change: the roots found moved, the base's layer broken, a file of the head not read, the overlay refused; and the head's refusal before a base's (1.4 of `docs/spec/impact.md`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use parse_ruff::Ruff;
use ports::{
    Caches, Changes, DefaultBase, Entry, Ignoring, MemoryCaches, MemoryFolders, MemoryProjects,
    MemoryRevisions, MemoryTree, Parser, Place, Projects, Revision, Revisions, Stamp, Token, Tree,
    TreeError, TreePath, WorkingTrees,
};

use super::{Files, SHOP, owed, with};
use crate::build::{Context, Threads};
use crate::check::tests::{FOLDER, commit, engine, history};
use crate::engine::{Asked, Building, Engine, Outside};
use crate::impact::{Asking, Unimpacted};
use crate::resolve::{Side, Unresolved};

/// Returns the tests that `engine` owes, each with why, asked of the head's
/// commit, `c2`, against its merge base, under the roots `roots`.
fn owes(engine: &dyn Engine, roots: &[&str]) -> Result<Vec<(String, String)>, Unimpacted> {
    let asked = Asked::at(FOLDER)
        .at_revision("c2")
        .with_roots(roots.iter().map(|root| (*root).to_owned()));
    let impacted = engine.impact(&asked, &Asking::of(None, None))?;
    Ok(owed(&impacted)
        .into_iter()
        .map(|(path, why)| (path.to_owned(), why))
        .collect())
}

/// A range whose change moves the roots found is answered with the head linked whole, and owes what the head linked whole owes.
///
/// Scenario: over `shop`, the change adds `src/extra.py`, the first file under `src`, which moves the roots found. It is asked of the head's commit by an engine that writes heads and by one that links every head whole.
///
/// Expected behavior:
/// - both owe the same tests;
/// - the first counts its head linked whole for the roots.
#[test]
fn a_range_that_moves_the_roots_found_is_answered_with_the_head_linked_whole() {
    let head = with(&SHOP, "src/extra.py", "X = 1\n");
    let writing = engine(&head, history(&SHOP, &head), MemoryProjects::new());
    let linking = engine(&head, history(&SHOP, &head), MemoryProjects::new()).linking_heads_whole();

    let (written, whole) = (owes(&writing, &[]), owes(&linking, &[]));

    assert_eq!(written, whole);
    assert_eq!(writing.heads_had().get("roots"), Some(&1));
}

/// The place that the trees of these tests stand at.
fn here() -> Place {
    Place {
        repository: PathBuf::from("/shop/.git"),
        tree: PathBuf::from("/shop"),
    }
}

/// Returns the history whose commit `c1` holds `base` and its child `c2`
/// holds `head`, each standing at [`here`] and holding its files as the
/// commit's own name, so that a graph of each is kept by it.
fn kept_history(base: &Files<'_>, head: &Files<'_>) -> MemoryRevisions {
    let at = |tree: MemoryTree, id: &str| tree.standing_at(here()).holding_files_as(id);
    MemoryRevisions::new()
        .with("c1", at(commit("c1", base), "c1"))
        .with_parents("c2", at(commit("c2", head), "c2"), &["c1"])
        .named("HEAD", "c2")
        .named("origin/main", "c1")
        .with_default("origin/main")
}

/// A range whose base keeps a layer of names that breaks its seal is answered with the head linked whole, and owes what it owed when the layer was whole.
///
/// Scenario: over `shop`, `rates.py` edited, asked of the head's commit against its merge base, whose graph is kept by its files' id; then the byte of the kept record just after the layer's seal and length is turned, and the same range asked again of an engine over the same caches.
///
/// Expected behavior:
/// - the first asking writes the head from its base, the second links it whole for the layer;
/// - both owe the same tests.
#[test]
fn a_range_whose_base_keeps_a_broken_layer_is_answered_with_the_head_linked_whole() {
    let head = with(&SHOP, "shop/rates.py", "RATE = 2\n");
    let caches = MemoryCaches::new();
    let building = || {
        Building::new(Outside {
            trees: MemoryFolders::new().with_history(FOLDER, kept_history(&SHOP, &head)),
            parser: Ruff,
            projects: MemoryProjects::new(),
            caches: caches.clone(),
            threads: Threads::ONE,
        })
    };
    let first = building();
    let before = owes(&first, &[]);
    let key = Context::now(Ruff.extractor(), MemoryProjects::new().reader(), &[]).key();
    let mut record = caches
        .revision_graph(&here().repository, "c1", &key)
        .unwrap();
    let head_length = u64::from_le_bytes(record[12..20].try_into().unwrap());
    let layer = 20 + usize::try_from(head_length).unwrap() + 16;
    record[layer] ^= 0xff;
    let _ = caches.keep_revision_graph(&here().repository, "c1", &key, &record);
    let second = building();

    let after = owes(&second, &[]);

    assert_eq!(first.heads_had().get("written"), Some(&1));
    assert_eq!(second.heads_had().get("no layer"), Some(&1));
    assert_eq!(before, after);
}

/// The trees of a history whose head's commit, `c2`, gives no bytes of one
/// path, and every other tree as the history gives it.
#[derive(Clone)]
struct Unreadable {
    /// The history.
    history: MemoryRevisions,
    /// The path whose bytes the head's commit does not give.
    path: TreePath,
}

/// A tree that gives no bytes of `path`, where `denying` says, and is
/// otherwise `tree`.
struct Failing {
    /// The tree.
    tree: MemoryTree,
    /// The path whose bytes it does not give.
    path: TreePath,
    /// Whether it gives none.
    denying: bool,
}

impl Tree for Failing {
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
        if self.denying && *path == self.path {
            return Err(TreeError::Unreadable {
                what: format!("The file `{path}`"),
                why: "permission denied".to_owned(),
            });
        }
        self.tree.bytes(path)
    }

    fn place(&self) -> Option<Place> {
        self.tree.place()
    }

    fn files_id(&self) -> Option<String> {
        self.tree.files_id()
    }

    fn ignored(&self, path: &TreePath) -> Result<Option<Ignoring>, TreeError> {
        self.tree.ignored(path)
    }

    fn stamp(&self, path: &TreePath) -> Option<Stamp> {
        self.tree.stamp(path)
    }

    fn changed_since<B: Tree>(&self, base: &B) -> Result<Changes, TreeError> {
        self.tree.changed_since(base)
    }
}

impl Revisions for Unreadable {
    type Tree = Failing;

    fn tree(&self, name: &str) -> Result<Failing, TreeError> {
        Ok(Failing {
            tree: self.history.tree(name)?,
            path: self.path.clone(),
            denying: name == "c2",
        })
    }

    fn commit(&self, name: &str) -> Result<String, TreeError> {
        self.history.commit(name)
    }

    fn made(&self, name: &str) -> Result<i64, TreeError> {
        self.history.made(name)
    }

    fn merge_bases(&self, one: &str, other: &str) -> Result<Vec<String>, TreeError> {
        self.history.merge_bases(one, other)
    }

    fn is_cut(&self) -> bool {
        self.history.is_cut()
    }

    fn default_base(&self) -> Result<DefaultBase, TreeError> {
        self.history.default_base()
    }
}

impl WorkingTrees for Unreadable {
    type Tree = MemoryTree;
    type History = Self;

    fn working_tree(&self, _: &Path) -> Result<MemoryTree, TreeError> {
        self.history.tree("c2")
    }

    fn history(&self, _: &Path) -> Result<Self, TreeError> {
        Ok(self.clone())
    }
}

/// A range whose head holds a file whose bytes cannot be read is answered with the head linked whole, which refuses it as the whole link does.
///
/// Scenario: over `shop`, `rates.py` edited, asked of the head's commit against its merge base, in a history whose head's commit gives no bytes of `shop/rates.py`.
///
/// Expected behavior:
/// - the head is counted linked whole, the file unread;
/// - the change is refused as the head's, a folder that could not be read.
#[test]
fn a_range_whose_head_holds_a_file_that_cannot_be_read_is_linked_whole_and_refused() {
    let head = with(&SHOP, "shop/rates.py", "RATE = 2\n");
    let engine = Building::new(Outside {
        trees: Unreadable {
            history: history(&SHOP, &head),
            path: TreePath::new("shop/rates.py").unwrap(),
        },
        parser: Ruff,
        projects: MemoryProjects::new(),
        caches: MemoryCaches::new(),
        threads: Threads::ONE,
    });

    let refused = owes(&engine, &[]).unwrap_err();

    assert_eq!(engine.heads_had(), BTreeMap::from([("unread", 1)]));
    assert!(
        matches!(
            &refused,
            Unimpacted::Unresolved(Unresolved::Unanswered {
                side: Side::Head,
                ..
            })
        ),
        "{refused:?}"
    );
}

/// A change whose head and base both refuse their graphs is refused as the head refuses, before the base (1.4 of `docs/spec/impact.md`).
///
/// Scenario: over `shop`, `rates.py` edited, asked of the head's commit against its merge base under the one root `nowhere`, which holds no file on either side.
///
/// Expected behavior:
/// - the change is refused as its head's graph is, the side the head.
#[test]
fn a_change_whose_head_and_base_both_refuse_is_refused_as_the_head_first() {
    let head = with(&SHOP, "shop/rates.py", "RATE = 2\n");
    let engine = engine(&head, history(&SHOP, &head), MemoryProjects::new());

    let refused = owes(&engine, &["nowhere"]).unwrap_err();

    assert!(
        matches!(
            &refused,
            Unimpacted::Unresolved(Unresolved::Unanswered {
                side: Side::Head,
                ..
            })
        ),
        "{refused:?}"
    );
}

/// A range whose head the overlay refuses to write is answered with the head linked whole, and owes what the head linked whole owes.
///
/// Scenario: over `shop`, `rates.py` edited, asked of the head's commit by an engine that writes heads, on a thread whose overlays are refused, and by one that links every head whole.
///
/// Expected behavior:
/// - both owe the same tests;
/// - the first counts its head linked whole for the refusal.
#[test]
fn a_range_whose_head_the_overlay_refuses_is_answered_with_the_head_linked_whole() {
    let head = with(&SHOP, "shop/rates.py", "RATE = 2\n");
    let writing = engine(&head, history(&SHOP, &head), MemoryProjects::new());
    let linking = engine(&head, history(&SHOP, &head), MemoryProjects::new()).linking_heads_whole();

    let written = crate::build::refusing_overlays(|| owes(&writing, &[]));
    let whole = owes(&linking, &[]);

    assert_eq!(written, whole);
    assert_eq!(writing.heads_had().get("refused"), Some(&1));
}
