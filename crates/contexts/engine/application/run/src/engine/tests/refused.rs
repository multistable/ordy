// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each refusal of a working tree, in the engine's own words: a folder that gives none, a working tree that cannot be read, and one whose entries are no tree's; and a query's set, judged before any of them that building meets.

use ports::{
    Entry, MemoryCaches, MemoryParser, MemoryProjects, MemoryTree, Revision, Stands, Token, Tree,
    TreeError, TreePath, WorkingTrees,
};

use super::{importing, shop};
use crate::build::Threads;
use crate::engine::{Asked, Building, Engine, Outside, Unanswered};
use crate::profile::Profile;
use crate::question::{Question, Unasked};

/// Returns a profile's refusal where the folder asked has no answer, as `unanswered` says why.
fn refused(unanswered: Unanswered) -> Result<Profile, Unasked> {
    Err(unanswered.into())
}

/// Gives no working tree at any folder, refusing each as it holds.
struct Refusing(TreeError);

impl WorkingTrees for Refusing {
    type Tree = MemoryTree;
    type History = ports::MemoryRevisions;

    fn working_tree(&self, _: &std::path::Path) -> Result<MemoryTree, TreeError> {
        Err(self.0.clone())
    }
}

/// The engine says why a folder has no working tree in its own words, with the folder as it was asked.
///
/// Scenario: the engine over the outside of a shop is asked of `nope`, where nothing stands, of `notes.txt`, a file, and of `locked`, which cannot be read. Engines whose working trees refuse every folder are asked of `here`: one as in no repository, one as inside the repository whose top is `/w`, which the system resolved, one as inside the one whose top is `/link`, which it could not resolve, one as a repository with no working tree, and one as no file at `a.py`.
///
/// Expected behavior:
/// - `nope` and `notes.txt` are each no such folder;
/// - `locked` could not be read, with what refused and why;
/// - `here` is in no repository, inside the repository whose top is `/w`, resolved, inside the one whose top is `/link`, not resolved, and a repository with no working tree, each with the folder `here`;
/// - a refusal of a tree that names no folder is read as a folder that could not be read, with the tree's own text.
#[test]
fn the_engine_says_why_a_folder_has_no_working_tree_in_its_own_words() {
    let engine = Building::new(shop());
    let refusing = |refused: TreeError| {
        Building::new(Outside {
            trees: Refusing(refused),
            parser: MemoryParser::new(importing(&[])),
            projects: MemoryProjects::new(),
            threads: Threads::ONE,
            caches: MemoryCaches::new(),
        })
        .profile(&Asked::at("here"))
    };
    let here = || "here".to_owned();
    let elsewhere = || "/w/here".to_owned();
    let missing = TreeError::NoSuchFile {
        path: TreePath::new("a.py").unwrap(),
    };
    let missing_text = missing.to_string();

    assert_eq!(
        engine.profile(&Asked::at("nope")),
        refused(Unanswered::NoSuchFolder {
            folder: "nope".to_owned()
        })
    );
    assert_eq!(
        engine.profile(&Asked::at("notes.txt")),
        refused(Unanswered::NoSuchFolder {
            folder: "notes.txt".to_owned()
        })
    );
    assert_eq!(
        engine.profile(&Asked::at("locked")),
        refused(Unanswered::Unreadable {
            folder: "locked".to_owned(),
            why: "The folder `locked`: the disk in memory holds it as unreadable".to_owned()
        })
    );
    assert_eq!(
        refusing(TreeError::NoRepository {
            folder: elsewhere()
        }),
        refused(Unanswered::NoRepository { folder: here() })
    );
    assert_eq!(
        refusing(TreeError::InsideRepository {
            folder: elsewhere(),
            top: "/w".to_owned(),
            resolved: true,
        }),
        refused(Unanswered::InsideRepository {
            folder: here(),
            top: "/w".to_owned(),
            resolved: true,
        })
    );
    assert_eq!(
        refusing(TreeError::InsideRepository {
            folder: elsewhere(),
            top: "/link".to_owned(),
            resolved: false,
        }),
        refused(Unanswered::InsideRepository {
            folder: here(),
            top: "/link".to_owned(),
            resolved: false,
        })
    );
    assert_eq!(
        refusing(TreeError::NoWorkingTree {
            folder: elsewhere()
        }),
        refused(Unanswered::BareRepository { folder: here() })
    );
    assert_eq!(
        refusing(missing),
        refused(Unanswered::Unreadable {
            folder: here(),
            why: missing_text
        })
    );
}

/// Gives at every folder a tree of the one file `app.py` that refuses, as the folder `.` that could not be read, to list its entries where `entries` is set, and else, as the file, to give that file's bytes.
struct Failing {
    entries: bool,
}

/// Returns the refusal of a tree that could not read `what`.
fn denied(what: &str) -> TreeError {
    TreeError::Unreadable {
        what: what.to_owned(),
        why: "permission denied".to_owned(),
    }
}

impl Tree for Failing {
    fn revision(&self) -> Revision {
        Revision::Working
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        if self.entries {
            return Err(denied("The folder `.`"));
        }
        Ok(vec![Entry {
            path: TreePath::new("app.py").unwrap(),
            stands: Stands::File,
        }])
    }

    fn tokens(&self, _: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        Ok(Vec::new())
    }

    fn bytes(&self, _: &TreePath) -> Result<Vec<u8>, TreeError> {
        Err(denied("The file `app.py`"))
    }
}

impl WorkingTrees for Failing {
    type Tree = Self;
    type History = ports::MemoryRevisions;

    fn working_tree(&self, _: &std::path::Path) -> Result<Self, TreeError> {
        Ok(Self {
            entries: self.entries,
        })
    }
}

/// A working tree whose entries, or whose file's bytes, cannot be read is a folder that could not be read, with what refused and why.
///
/// Scenario: two engines are asked of `here`: one whose working tree refuses to list its entries, the folder `.` denied; and one whose working tree lists `app.py` and refuses to give its bytes, the file denied.
///
/// Expected behavior:
/// - the first is unanswered as `here` that could not be read, for `The folder `.`: permission denied`;
/// - the second is unanswered so, for `The file `app.py`: permission denied`.
#[test]
fn a_working_tree_whose_entries_or_bytes_cannot_be_read_is_a_folder_that_could_not_be_read() {
    let asked = |entries: bool| {
        Building::new(Outside {
            trees: Failing { entries },
            parser: MemoryParser::new(importing(&[])),
            projects: MemoryProjects::new(),
            threads: Threads::ONE,
            caches: MemoryCaches::new(),
        })
        .profile(&Asked::at("here"))
    };
    let unreadable = |why: &str| {
        refused(Unanswered::Unreadable {
            folder: "here".to_owned(),
            why: why.to_owned(),
        })
    };

    assert_eq!(asked(true), unreadable("The folder `.`: permission denied"));
    assert_eq!(
        asked(false),
        unreadable("The file `app.py`: permission denied")
    );
}

/// Gives at every folder a working tree that lists the entries that it holds, whether or not they are a tree's.
struct Listing(Vec<Entry>);

/// A working tree that lists what it was given, and holds no bytes.
struct Listed(Vec<Entry>);

impl Tree for Listed {
    fn revision(&self) -> Revision {
        Revision::Working
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        Ok(self.0.clone())
    }

    fn tokens(&self, _: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        Ok(Vec::new())
    }

    fn bytes(&self, _: &TreePath) -> Result<Vec<u8>, TreeError> {
        Ok(Vec::new())
    }
}

impl WorkingTrees for Listing {
    type Tree = Listed;
    type History = ports::MemoryRevisions;

    fn working_tree(&self, _: &std::path::Path) -> Result<Listed, TreeError> {
        Ok(Listed(self.0.clone()))
    }
}

/// A working tree whose entries are no tree's is unanswered as that, with the folder asked of and the path that shows it, written as the tree writes a path, and never as a folder that could not be read.
///
/// Scenario: an engine over working trees that list what they are given is asked the profile of `shop` twice: over a listing that gives `app.py` twice; and over one that gives the link `odd\xff`, named by a byte that is no UTF-8, and the file `odd\xff/core.py` beneath it.
///
/// Expected behavior:
/// - the first is unanswered as entries that are no tree's, with the folder `shop`, the path `app.py`, and as listed twice;
/// - the second is unanswered so, with the path written `odd\\xff/core.py`, and as listed beneath an entry;
/// - in the engine's own words, the first says that the tree at `shop` lists `app.py` twice, and the second that it lists `odd\\xff/core.py` beneath a file, a link or a nested tree: exactly the two sentences below.
#[test]
fn a_working_tree_whose_entries_are_no_tree_s_is_unanswered_with_the_path_that_shows_it() {
    let at = |path: &[u8], stands: Stands| Entry {
        path: TreePath::new(path).unwrap(),
        stands,
    };
    let asked = |entries: Vec<Entry>| {
        let outside = Outside {
            trees: Listing(entries),
            parser: MemoryParser::new(importing(&[])),
            projects: MemoryProjects::new(),
            threads: Threads::ONE,
            caches: MemoryCaches::new(),
        };
        Building::new(outside).profile(&Asked::at("shop"))
    };

    let twice = asked(vec![
        at(b"app.py", Stands::File),
        at(b"app.py", Stands::File),
    ]);
    let beneath = asked(vec![
        at(b"odd\xff", Stands::Link(b"app.py".to_vec())),
        at(b"odd\xff/core.py", Stands::File),
    ]);

    let torn = |path: &str, twice: bool| {
        Unasked::Unanswered(Unanswered::NotATree {
            folder: "shop".to_owned(),
            path: path.to_owned(),
            twice,
        })
    };
    assert_eq!(twice, Err(torn("app.py", true)));
    assert_eq!(beneath, Err(torn("odd\\xff/core.py", false)));
    let said = [twice, beneath].map(|answer| answer.err().map(|refused| refused.to_string()));
    assert_eq!(
        said,
        [
            Some(
                "The tree at `shop` lists `app.py` twice. Mend what lists it, and ask again."
                    .to_owned()
            ),
            Some(
                "The tree at `shop` lists `odd\\xff/core.py` beneath a file, a link or a nested tree. Mend what lists it, and ask again."
                    .to_owned()
            ),
        ]
    );
}

/// A query's set is judged before the graph is built: a set of units, or one that holds missing names, is refused as that over a tree whose entries are no tree's, and any other set as the tree.
///
/// Scenario: an engine over a working tree that lists `app.py` twice is asked, from `shop`, `query 'units(app.py)'`, `query missing:` and `query app.py`.
///
/// Expected behavior:
/// - the first is refused as a set of units, and the second as one that holds missing names, though no graph of the tree can be built;
/// - the third is refused as the tree is, entries that are no tree's.
#[test]
fn a_query_s_set_is_judged_before_the_graph_is_built() {
    let at = || Entry {
        path: TreePath::new(b"app.py").unwrap(),
        stands: Stands::File,
    };
    let engine = Building::new(Outside {
        trees: Listing(vec![at(), at()]),
        parser: MemoryParser::new(importing(&[])),
        projects: MemoryProjects::new(),
        threads: Threads::ONE,
        caches: MemoryCaches::new(),
    });
    let asked = |selector: &str| {
        let question = Question {
            asked: selector.to_owned(),
            ..Question::default()
        };
        engine.query(&Asked::at("shop"), &question)
    };

    assert_eq!(
        asked("units(app.py)"),
        Err(Unasked::HoldsUnits {
            selector: "units(//app.py)".to_owned()
        })
    );
    assert_eq!(
        asked("missing:"),
        Err(Unasked::HoldsMissing {
            selector: "missing:".to_owned()
        })
    );
    assert_eq!(
        asked("app.py"),
        Err(Unasked::Unanswered(Unanswered::NotATree {
            folder: "shop".to_owned(),
            path: "app.py".to_owned(),
            twice: true,
        }))
    );
}
