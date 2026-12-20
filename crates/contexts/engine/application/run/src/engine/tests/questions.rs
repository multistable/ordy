// SPDX-License-Identifier: MIT OR Apache-2.0
//! The questions over the engine that builds the graph asked, from a folder inside the repository, with the order of their refusals; and over the engine in memory.

use ports::{
    MemoryCaches, MemoryFolders, MemoryParser, MemoryProjects, MemoryTree, Reading, Revision,
    TreePath,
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

/// The engine in memory answers each question as it was given, by the folder, the question and its leaf, and a question it was given nothing for as no folder.
///
/// Scenario: an engine in memory is given, from `.`, a refusal of the point for `why a.py`, and one for `reach a.py`, and the folder `/tmp` as in no repository; it is asked `why a.py`, `reach a.py` and `dependents a.py` from `.` and from `/tmp`, and `why a.py` from `src`.
///
/// Expected behavior:
/// - `why` and `reach` are refused as they were given, each its own;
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
}
