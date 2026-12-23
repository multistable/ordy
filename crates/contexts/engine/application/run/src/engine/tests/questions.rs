// SPDX-License-Identifier: MIT OR Apache-2.0
//! The questions over the engine that builds the graph asked, from a folder inside the repository and at a revision of its history, with the order of their refusals; and over the engine in memory.

use std::path::Path;

use ports::{
    MemoryCaches, MemoryFolders, MemoryParser, MemoryProjects, MemoryRevisions, MemoryTree,
    Reading, Revision, TreePath, WorkingTrees as _,
};

use super::importing;
use crate::build::Threads;
use crate::engine::{Asked, Building, Engine, InMemory, Outside, Unanswered};
use crate::question::{Part, Question, Unasked};

/// Returns the outside of a repository at `shop` whose package `billing`
/// holds `invoice.py`, which imports `billing.ledger`, and `ledger.py`.
fn billing() -> Outside<MemoryFolders, MemoryParser, MemoryProjects, MemoryCaches> {
    let mut tree = MemoryTree::new(Revision::Working)
        .with_file(TreePath::new("pyproject.toml").unwrap(), "[project]\n")
        .unwrap();
    let mut parser = MemoryParser::new(importing(&[]));
    for (path, bytes, imports) in [
        ("billing/__init__.py", "\n", &[][..]),
        (
            "billing/invoice.py",
            "import billing.ledger\n",
            &["billing.ledger"][..],
        ),
        ("billing/ledger.py", "x = 1\n", &[][..]),
    ] {
        tree = tree.with_file(TreePath::new(path).unwrap(), bytes).unwrap();
        parser = parser.with(bytes.as_bytes(), importing(imports));
    }
    Outside {
        trees: MemoryFolders::new().with("shop", tree),
        parser,
        projects: MemoryProjects::new().with(b"[project]\n", Reading::Nothing),
        caches: MemoryCaches::new(),
        threads: Threads::ONE,
    }
}

/// Returns the question asked of `asked`, its point `when` where one is given.
fn asking(asked: &str, when: Option<&str>) -> Question {
    Question {
        asked: asked.to_owned(),
        when: when.map(str::to_owned),
        ..Question::default()
    }
}

/// A question asked from a folder inside the repository reads its paths from there, and asks the repository's whole graph.
///
/// Scenario: the engine is asked, from `shop/billing`, `reach invoice.py`, and the `why` from `invoice.py` to `//billing/ledger.py`.
///
/// Expected behavior:
/// - the reach is of `//billing/invoice.py`, and holds `billing/__init__.py`, its import's parent package, `billing/invoice.py` and `billing/ledger.py`;
/// - the witness ends at `billing/ledger.py`.
#[test]
fn a_question_asked_from_inside_the_repository_reads_its_paths_from_there() {
    let engine = Building::new(billing());
    let inside = Asked::at("shop/billing");

    let reach = engine.reach(&inside, &asking("invoice.py", None)).unwrap();
    let why = engine
        .why(
            &inside,
            &Question {
                to: Some("//billing/ledger.py".to_owned()),
                ..asking("invoice.py", None)
            },
        )
        .unwrap();

    let files: Vec<&str> = reach
        .files
        .listed
        .iter()
        .map(|(path, _)| path.as_str())
        .collect();
    assert_eq!(
        (reach.selector.as_str(), files),
        (
            "reach(//billing/invoice.py)",
            vec![
                "billing/__init__.py",
                "billing/invoice.py",
                "billing/ledger.py"
            ]
        )
    );
    assert_eq!(
        why.witness.map(|witness| witness.end),
        Some("billing/ledger.py".to_owned())
    );
}

/// The engine counts every member of an answer, and lists the first 100 alone, which a line writes.
///
/// Scenario: the repository holds 150 files, `m000.py` to `m149.py`; the engine is asked their reach.
///
/// Expected behavior:
/// - the files total 150, and 100 are listed, the last `m099.py`.
#[test]
fn the_engine_lists_the_first_members_of_a_long_answer_alone() {
    let mut tree = MemoryTree::new(Revision::Working);
    for at in 0..150 {
        let path = TreePath::new(format!("m{at:03}.py")).unwrap();
        tree = tree.with_file(path, "x = 1\n").unwrap();
    }
    let engine = Building::new(Outside {
        trees: MemoryFolders::new().with("shop", tree),
        ..billing()
    });

    let reach = engine
        .reach(&Asked::at("shop"), &asking("*.py", None))
        .unwrap();

    let last = reach.files.listed.last().map(|(path, _)| path.as_str());
    assert_eq!(
        (reach.files.total, reach.files.listed.len(), last),
        (150, 100, Some("m099.py"))
    );
}

/// A question's refusals come in their order: the point, the folder that holds the repository, the selectors, and a set a name of which names nothing last.
///
/// Scenario: the engine is asked `reach` of `"a.py` with no closing quote and the point `soon`, from `nowhere`, where nothing stands; the same with the point `loaded`; the same from `shop`; and `dependents nothing.py` from `shop`.
///
/// Expected behavior:
/// - the first is refused for its point, `soon`;
/// - the second for its folder, which names nothing, before its selector is read;
/// - the third for its selector, at its set;
/// - the fourth as its set's one name, `nothing.py`, naming nothing.
#[test]
fn a_question_s_refusals_come_in_their_order() {
    let engine = Building::new(billing());
    let unclosed = |when| asking("\"a.py", Some(when));

    let point = engine.reach(&Asked::at("nowhere"), &unclosed("soon"));
    let folder = engine.reach(&Asked::at("nowhere"), &unclosed("loaded"));
    let selector = engine.reach(&Asked::at("shop"), &unclosed("loaded"));
    let nothing = engine.dependents(&Asked::at("shop"), &asking("nothing.py", None));

    assert_eq!(
        point,
        Err(Unasked::NoPoint {
            value: "soon".to_owned()
        })
    );
    assert_eq!(
        folder,
        Err(Unasked::Unanswered(Unanswered::NoSuchFolder {
            folder: "nowhere".to_owned()
        }))
    );
    assert!(
        matches!(
            selector,
            Err(Unasked::NoSelector {
                part: Part::Asked,
                ..
            })
        ),
        "{selector:?}"
    );
    assert!(
        matches!(
            nothing,
            Err(Unasked::NamesNothing {
                part: Part::Asked,
                ..
            })
        ),
        "{nothing:?}"
    );
}

/// A query's refusals come in their order: the folder, the selector, a set of units, a set that holds missing names, and a name that names nothing last.
///
/// Scenario: the engine is asked `query 'units(billing/invoice.py)'` from `nowhere`; then, from `shop`, `query 'units(billing/invoice.py'`, with no closing parenthesis, `query 'units(missing:)'`, `query 'billing union missing:'`, `query nothing.py`, and `query 'billing except billing/ledger.py'`.
///
/// Expected behavior:
/// - the first is refused for its folder;
/// - the second for its selector;
/// - the third as a set of units, though it holds missing names too;
/// - the fourth as a set that holds missing names, with its canonical form;
/// - the fifth as its one name naming nothing;
/// - the last is answered, `billing/__init__.py` and `billing/invoice.py`, each certain.
#[test]
fn a_query_s_refusals_come_in_their_order() {
    let engine = Building::new(billing());
    let shop = Asked::at("shop");

    let folder = engine.query(
        &Asked::at("nowhere"),
        &asking("units(billing/invoice.py)", None),
    );
    let selector = engine.query(&shop, &asking("units(billing/invoice.py", None));
    let units = engine.query(&shop, &asking("units(missing:)", None));
    let missing = engine.query(&shop, &asking("billing union missing:", None));
    let nothing = engine.query(&shop, &asking("nothing.py", None));
    let answered = engine.query(&shop, &asking("billing except billing/ledger.py", None));

    assert_eq!(
        folder,
        Err(Unasked::Unanswered(Unanswered::NoSuchFolder {
            folder: "nowhere".to_owned()
        }))
    );
    assert!(
        matches!(
            selector,
            Err(Unasked::NoSelector {
                part: Part::Asked,
                ..
            })
        ),
        "{selector:?}"
    );
    assert_eq!(
        units,
        Err(Unasked::HoldsUnits {
            selector: "units(missing:)".to_owned()
        })
    );
    assert_eq!(
        missing,
        Err(Unasked::HoldsMissing {
            selector: "//billing union missing:".to_owned()
        })
    );
    assert!(
        matches!(
            nothing,
            Err(Unasked::NamesNothing {
                part: Part::Asked,
                ..
            })
        ),
        "{nothing:?}"
    );
    let answered = answered.unwrap();
    assert_eq!(
        (answered.selector.as_str(), answered.when.as_str()),
        ("//billing except //billing/ledger.py", "mentioned")
    );
    assert_eq!(
        paths(&answered),
        ["billing/__init__.py", "billing/invoice.py"]
    );
    assert_eq!(answered.files.certain, 2);
}

/// The engine in memory answers each question as it was given, by the folder, the question and its leaf, and a question it was given nothing for as no folder.
///
/// Scenario: an engine in memory is given, from `.`, a refusal of the point for `why a.py`, one for `reach a.py` and one for `query a.py`, and the folder `/tmp` as in no repository; it is asked `why a.py`, `reach a.py`, `dependents a.py` and `query a.py` from `.` and from `/tmp`, and `why a.py` from `src`.
///
/// Expected behavior:
/// - `why`, `reach` and `query` are refused as they were given, each its own;
/// - `dependents` and the `why` from `src` are refused as no such folder, with the folder asked;
/// - each question from `/tmp` is refused as its folder is, in no repository.
#[test]
fn the_engine_in_memory_answers_each_question_as_it_was_given() {
    /// Returns the refusal of the point `value`, as the answer of any question.
    fn refused<T>(value: &str) -> Result<T, Unasked> {
        Err(Unasked::NoPoint {
            value: value.to_owned(),
        })
    }
    let nowhere = || Unanswered::NoRepository {
        folder: "/tmp".to_owned(),
    };
    let engine = InMemory::new()
        .with_why(".", asking("a.py", None), refused("why"))
        .with_reach(".", asking("a.py", None), refused("reach"))
        .with_query(".", asking("a.py", None), refused("query"))
        .with_unanswered("/tmp", nowhere());
    let absent = |folder: &str| {
        Unasked::Unanswered(Unanswered::NoSuchFolder {
            folder: folder.to_owned(),
        })
    };

    assert_eq!(
        engine.why(&Asked::here(), &asking("a.py", None)),
        refused("why")
    );
    assert_eq!(
        engine.reach(&Asked::here(), &asking("a.py", None)),
        refused("reach")
    );
    assert_eq!(
        engine.dependents(&Asked::here(), &asking("a.py", None)),
        Err(absent("."))
    );
    assert_eq!(
        engine.query(&Asked::here(), &asking("a.py", None)),
        refused("query")
    );
    assert_eq!(
        engine
            .why(&Asked::at("src"), &asking("a.py", None))
            .map(|_| ()),
        Err(absent("src"))
    );
    let tmp = Asked::at("/tmp");
    let question = asking("a.py", None);
    assert_eq!(
        engine.why(&tmp, &question).map(|_| ()),
        Err(nowhere().into())
    );
    assert_eq!(engine.reach(&tmp, &question), Err(nowhere().into()));
    assert_eq!(engine.dependents(&tmp, &question), Err(nowhere().into()));
    assert_eq!(engine.query(&tmp, &question), Err(nowhere().into()));
}

/// Returns the outside of [`billing`], whose working tree at `shop` holds `billing/invoice.py` importing nothing, and whose history holds the files of [`billing`], where it imports `billing.ledger`, as the revision `r1` under the name `HEAD~1`; and that history alone at `bare`, a repository with no working tree.
fn revised() -> Outside<MemoryFolders, MemoryParser, MemoryProjects, MemoryCaches> {
    let outside = billing();
    let recorded = outside
        .trees
        .working_tree(Path::new("shop"))
        .unwrap()
        .at(Revision::Fixed("r1".to_owned()));
    let history = MemoryRevisions::new().with("HEAD~1", recorded.clone());
    let standing = recorded
        .at(Revision::Working)
        .with_file(TreePath::new("billing/invoice.py").unwrap(), "x = 1\n")
        .unwrap();
    Outside {
        trees: MemoryFolders::new()
            .with("shop", standing)
            .with_history("shop", history.clone())
            .with_history("bare", history),
        ..outside
    }
}

/// Returns the paths of the files that `members` lists.
fn paths(members: &crate::question::Members) -> Vec<&str> {
    let listed = members.files.listed.iter();
    listed.map(|(path, _)| path.as_str()).collect()
}

/// A question asked at a revision reads the files of that revision of the history of the repository that holds the folder, its relative paths from the folder, and says which commit it read; with no revision, the files as they stand.
///
/// Scenario: the working tree at `shop` holds `billing/invoice.py`, which imports nothing; the revision `r1`, named `HEAD~1`, of its history holds the file importing `billing.ledger`; `bare` holds the same history and no working tree. The engine is asked `reach invoice.py` from `shop/billing`, at `HEAD~1` and as the files stand; `reach //billing/invoice.py` from `bare` at `HEAD~1`; and `why invoice.py --to ledger.py` from `shop/billing` at `HEAD~1`.
///
/// Expected behavior:
/// - at `HEAD~1`, the reach holds `billing/__init__.py`, `billing/invoice.py` and `billing/ledger.py`, and says the commit `r1`, by its id and not by the name asked;
/// - as the files stand, it holds `billing/invoice.py` alone, and says no commit;
/// - from `bare`, which has no working tree, it is answered as at the top, with the same files and the commit `r1`;
/// - the witness at `HEAD~1` ends at `billing/ledger.py`, and says the commit `r1`.
#[test]
fn a_question_at_a_revision_reads_its_files_and_says_its_commit() {
    let engine = Building::new(revised());
    let inside = Asked::at("shop/billing");
    let at = |folder: &str| Asked::at(folder).at_revision("HEAD~1");

    let then = engine.reach(&at("shop/billing"), &asking("invoice.py", None));
    let now = engine.reach(&inside, &asking("invoice.py", None));
    let bare = engine.reach(&at("bare"), &asking("//billing/invoice.py", None));
    let why = engine.why(
        &at("shop/billing"),
        &Question {
            to: Some("ledger.py".to_owned()),
            ..asking("invoice.py", None)
        },
    );

    let (then, now, bare, why) = (then.unwrap(), now.unwrap(), bare.unwrap(), why.unwrap());
    let recorded = [
        "billing/__init__.py",
        "billing/invoice.py",
        "billing/ledger.py",
    ];
    let r1 = Some("r1".to_owned());
    assert_eq!(
        (paths(&then), &then.found.given.at),
        (recorded.to_vec(), &r1)
    );
    assert_eq!(
        (paths(&now), &now.found.given.at),
        (vec!["billing/invoice.py"], &None)
    );
    assert_eq!(
        (paths(&bare), &bare.found.given.at),
        (recorded.to_vec(), &r1)
    );
    assert_eq!(
        (why.witness.map(|witness| witness.end), why.found.given.at),
        (Some("billing/ledger.py".to_owned()), r1)
    );
}

/// A question at a revision is refused in its order: the point, the folder that holds the repository, then the revision, before the selectors, before a query's set that holds units and before a set a name of which names nothing, which says the commit.
///
/// Scenario: the engine of [`revised`] is asked `reach` of `"a.py` with no closing quote at the revision `nope`: with the point `soon`, from `nowhere`, where nothing stands; with the point `loaded`, from `nowhere`; and from `shop`; then the same at `HEAD~1` from `shop`; `query 'units(a.py)'` at `nope` from `shop`; and `dependents nothing.py` at `HEAD~1` from `shop`.
///
/// Expected behavior:
/// - the first is refused for its point, `soon`;
/// - the second for its folder, which names nothing;
/// - the third for its revision, `nope`, which the history does not hold, before its selector is read, and so is the query, before its units are judged;
/// - the fourth for its selector, at its set;
/// - the fifth as its set's one name, `nothing.py`, naming nothing, the question that it poses again carrying the commit `r1`.
#[test]
fn a_question_at_a_revision_is_refused_in_its_order() {
    let engine = Building::new(revised());
    let unclosed = |when| asking("\"a.py", Some(when));
    let at = |folder: &str, name: &str| Asked::at(folder).at_revision(name);

    let point = engine.reach(&at("nowhere", "nope"), &unclosed("soon"));
    let folder = engine.reach(&at("nowhere", "nope"), &unclosed("loaded"));
    let revision = engine.reach(&at("shop", "nope"), &unclosed("loaded"));
    let selector = engine.reach(&at("shop", "HEAD~1"), &unclosed("loaded"));
    let units = engine.query(&at("shop", "nope"), &asking("units(a.py)", None));
    let nothing = engine.dependents(&at("shop", "HEAD~1"), &asking("nothing.py", None));

    assert_eq!(
        point,
        Err(Unasked::NoPoint {
            value: "soon".to_owned()
        })
    );
    assert_eq!(
        folder,
        Err(Unasked::Unanswered(Unanswered::NoSuchFolder {
            folder: "nowhere".to_owned()
        }))
    );
    assert_eq!(
        revision,
        Err(Unasked::Unanswered(Unanswered::NoSuchRevision {
            folder: "shop".to_owned(),
            revision: "nope".to_owned()
        }))
    );
    assert_eq!(units, revision);
    assert!(
        matches!(
            selector,
            Err(Unasked::NoSelector {
                part: Part::Asked,
                ..
            })
        ),
        "{selector:?}"
    );
    let Err(Unasked::NamesNothing { part, posed, .. }) = nothing else {
        panic!("the set's name names nothing: {nothing:?}");
    };
    assert_eq!((part, posed.given.at), (Part::Asked, Some("r1".to_owned())));
}

/// The engine in memory refuses a question at a revision as the revision was given as refused, before any answer that it was given for the question, and else answers it as it was given.
///
/// Scenario: an engine in memory is given, from `.`, an answer of `reach a.py`, a refusal of the point for it, and the revision `nope` as one that the history does not hold; it is asked `reach a.py` from `.` at `nope`, at `HEAD` and with no revision.
///
/// Expected behavior:
/// - at `nope`, the question is refused as the revision was, with the folder and the name;
/// - at `HEAD` and with no revision, it is refused as it was given, for its point.
#[test]
fn the_engine_in_memory_refuses_a_question_at_a_revision_as_the_revision_was_given() {
    let unheld = Unanswered::NoSuchRevision {
        folder: ".".to_owned(),
        revision: "nope".to_owned(),
    };
    let point = Err(Unasked::NoPoint {
        value: "soon".to_owned(),
    });
    let engine = InMemory::new()
        .with_reach(".", asking("a.py", None), point.clone())
        .with_unanswered_at(".", "nope", unheld.clone());
    let question = asking("a.py", None);

    let refused = engine.reach(&Asked::here().at_revision("nope"), &question);
    let held = engine.reach(&Asked::here().at_revision("HEAD"), &question);
    let here = engine.reach(&Asked::here(), &question);

    assert_eq!(refused, Err(unheld.into()));
    assert_eq!((held, here), (point.clone(), point));
}
