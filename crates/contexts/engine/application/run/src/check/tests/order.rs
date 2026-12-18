// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which refusal a check gives where several hold: the listing's, then the configuration's, then the history's, then the files not read whole (1.5 of `docs/spec/check.md`).

use std::path::Path;

use declarations::{Table, Value};
use parse_ruff::Ruff;
use ports::{
    Entry, MemoryCaches, MemoryProjects, MemoryRevisions, Revision, Token, Tree, TreeError,
    TreePath, WorkingTrees,
};

use super::{FOLDER, NAMED, commit, engine, history, judged};
use crate::build::Threads;
use crate::check::{Named, Unjudged};
use crate::engine::{Asked, Building, Engine, Outside, Unanswered};
use crate::resolve::{Side, Unresolved};

/// Gives at every folder a working tree whose entries cannot be listed, and the history that it holds.
struct Unlisted(MemoryRevisions);

/// A working tree whose folder `.` cannot be read, and so lists no entry.
struct Closed;

impl Tree for Closed {
    fn revision(&self) -> Revision {
        Revision::Working
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        Err(TreeError::Unreadable {
            what: "The folder `.`".to_owned(),
            why: "permission denied".to_owned(),
        })
    }

    fn tokens(&self, _: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        Ok(Vec::new())
    }

    fn bytes(&self, _: &TreePath) -> Result<Vec<u8>, TreeError> {
        Ok(Vec::new())
    }
}

impl WorkingTrees for Unlisted {
    type Tree = Closed;
    type History = MemoryRevisions;

    fn working_tree(&self, _: &Path) -> Result<Closed, TreeError> {
        Ok(Closed)
    }

    fn history(&self, _: &Path) -> Result<MemoryRevisions, TreeError> {
        Ok(self.0.clone())
    }
}

/// Where the head's files cannot be listed, the check is refused for that before the history's refusal.
///
/// Scenario: the check of `shop` is asked where its working tree's folder `.` cannot be read, in a history whose remote has no default branch.
///
/// Expected behavior:
/// - it is refused as a folder that could not be read, of the head, for `The folder `.`: permission denied`, and not `no_default_base`.
#[test]
fn the_listing_refuses_before_the_history() {
    let undefaulted = MemoryRevisions::new()
        .with("c1", commit("c1", &[]))
        .named("HEAD", "c1");
    let engine = Building::new(Outside {
        trees: Unlisted(undefaulted),
        parser: Ruff,
        projects: MemoryProjects::new(),
        caches: MemoryCaches::new(),
        threads: Threads::ONE,
    });

    let refused = engine.judge(&Asked::at(FOLDER), None, Named::AtMost(NAMED));

    assert_eq!(
        refused,
        Err(Unjudged::from(Unresolved::of(
            Unanswered::Unreadable {
                folder: FOLDER.to_owned(),
                why: "The folder `.`: permission denied".to_owned(),
            },
            Side::Head,
        )))
    );
}

/// A change whose head holds a file that it adds and does not read whole.
const HEAD: [(&str, &str); 3] = [
    ("shop/__init__.py", ""),
    ("shop/a.py", "x = 1\n"),
    ("shop/broken.py", "def (\n"),
];

/// Where the configuration, the history and a file not read whole each refuse the check, the configuration's refusal comes first, then the history's, then the file's.
///
/// Scenario: a change adds `shop/broken.py`, which does not parse, beside an `ordy.toml` that holds the key `rules`, in a history whose remote has no default branch; then the `ordy.toml` is empty; then the history has its default branch.
///
/// Expected behavior:
/// - the first is refused `unknown_key`, the second `no_default_base`, and the third `unread_change`.
#[test]
fn the_configuration_refuses_before_the_history_and_the_history_before_a_file() {
    let keyed = [HEAD.as_slice(), &[("ordy.toml", "rules = 1\n")]].concat();
    let empty = [HEAD.as_slice(), &[("ordy.toml", "")]].concat();
    let base = &HEAD[..2];
    let rules = Table {
        line: 1,
        entries: vec![declarations::Entry {
            key: "rules".to_owned(),
            line: 1,
            value: Value::Whole(1),
        }],
    };
    let projects = MemoryProjects::new()
        .with_document(b"rules = 1\n", &[], Ok(Some(rules)))
        .with_document(b"", &[], Ok(Some(Table::default())));
    let undefaulted = |head: &[(&str, &str)]| {
        MemoryRevisions::new()
            .with("c1", commit("c1", base))
            .with_parents("c2", commit("c2", head), &["c1"])
            .named("HEAD", "c2")
            .named("origin/main", "c1")
    };

    let configured = judged(&engine(&keyed, undefaulted(&keyed), projects.clone()));
    let historied = judged(&engine(&empty, undefaulted(&empty), projects.clone()));
    let unread = judged(&engine(&empty, history(base, &empty), projects));

    assert!(
        matches!(configured, Err(Unjudged::UnknownKey { .. })),
        "{configured:?}"
    );
    assert!(
        matches!(
            historied,
            Err(Unjudged::Unresolved(Unresolved::NoDefaultBase { .. }))
        ),
        "{historied:?}"
    );
    assert!(
        matches!(unread, Err(Unjudged::UnreadChange { .. })),
        "{unread:?}"
    );
}
