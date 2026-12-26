// SPDX-License-Identifier: MIT OR Apache-2.0
//! One meaning of `certain` in every set that a question lists: a member, a file or a package, is certain where the lenient reading of the answer's selector names it too, whichever question lists it and wherever its call stands (3.2 of `docs/spec/questions.md`).

use std::num::NonZeroU32;

use graph::{Builder, Certainty, Direction, Graph, Head, Kind, Loads, Snapshot};

use super::super::selected;
use super::{Counted, Members, Question, Read, Sure, Unasked, asking, nothing, reached};

/// Returns the graph of a library: `app.py` imports `core.py` surely and
/// `util.py` surely; `plugin.py` imports `core.py` perhaps; `boot.py`
/// imports `hook.py` perhaps, and `hook.py` imports `util.py` surely, each
/// at import.
fn library() -> Snapshot {
    let mut builder = Builder::default();
    for file in [
        "app.py",
        "boot.py",
        "core.py",
        "hook.py",
        "plugin.py",
        "util.py",
    ] {
        builder.file(file, Kind::Source);
    }
    for (from, to, sure) in [
        ("app.py", "core.py", Certainty::Certain),
        ("app.py", "util.py", Certainty::Certain),
        ("plugin.py", "core.py", Certainty::Possible),
        ("boot.py", "hook.py", Certainty::Possible),
        ("hook.py", "util.py", Certainty::Certain),
    ] {
        builder.edge(
            from,
            to,
            sure,
            Loads::AtImport,
            "import statement",
            NonZeroU32::new(1),
        );
    }
    builder.freeze().unwrap()
}

/// Returns the graph of a service: `api.py` imports `db.py` surely, which
/// imports `orm.py` surely, which imports the package `sqlalchemy`;
/// `plug.py` imports `db.py` perhaps; each at import.
fn service() -> Snapshot {
    let mut builder = Builder::default();
    for file in ["api.py", "db.py", "orm.py", "plug.py"] {
        builder.file(file, Kind::Source);
    }
    for (from, to, sure) in [
        ("api.py", "db.py", Certainty::Certain),
        ("db.py", "orm.py", Certainty::Certain),
        ("plug.py", "db.py", Certainty::Possible),
    ] {
        builder.edge(
            from,
            to,
            sure,
            Loads::AtImport,
            "import statement",
            NonZeroU32::new(1),
        );
    }
    builder.external("orm.py", "sqlalchemy", Loads::AtImport, NonZeroU32::new(1));
    builder.freeze().unwrap()
}

/// Returns what `reach`, or `dependents`, answers of `question` on `snapshot`, read from the top.
fn asked_reached(
    snapshot: &Snapshot,
    question: &Question,
    direction: Direction,
) -> Result<Members, Unasked> {
    reached(
        &Graph::<Head>::of(snapshot),
        &Read::of(question, "", &Graph::of(&nothing()))?,
        (direction, Counted::FIRST),
        None,
    )
}

/// Returns what a query of `selector` answers on `snapshot`.
fn asked_query(snapshot: &Snapshot, selector: &str) -> Result<Members, Unasked> {
    selected(
        &Graph::<Head>::of(snapshot),
        &Read::of(&asking(selector, None), "", &Graph::of(&nothing()))?,
        Counted::FIRST,
    )
}

/// Returns each file that `members` lists, with how surely.
fn files(members: &Members) -> Vec<(&str, Sure)> {
    members
        .files
        .listed
        .iter()
        .map(|(path, sure)| (path.as_str(), *sure))
        .collect()
}

/// Returns each package that `members` lists, with how surely.
fn packages(members: &Members) -> Vec<(&str, Sure)> {
    members
        .packages
        .listed
        .iter()
        .map(|(name, sure)| (name.as_str(), *sure))
        .collect()
}

/// A member that a set taken away may hold is possible, whichever question lists it: a reach narrowed by a dropped set with a call in it says what a query of its own selector says.
///
/// Scenario: on the library, where `app.py` imports `core.py` and `util.py` surely and `plugin.py` imports `core.py` perhaps, `reach app.py --exclude 'reach(plugin.py)'` is asked, and its answer's selector is asked again as a query.
///
/// Expected behavior:
/// - the reach lists `app.py`, `core.py` and `util.py`, since `reach(plugin.py)` holds `core.py` on the possible graph alone and a set taken away is read on the certain one;
/// - `core.py` is possible, since the reach of `plugin.py` may hold it, and the other two certain;
/// - the query of the reach's selector, `reach(//app.py) except reach(//plugin.py)`, lists the same files, each as surely.
#[test]
fn a_member_that_a_set_taken_away_may_hold_is_possible_whichever_question_lists_it() {
    let question = Question {
        exclude: Some("reach(plugin.py)".to_owned()),
        ..asking("app.py", None)
    };

    let reach = asked_reached(&library(), &question, Direction::Reach).unwrap();
    let query = asked_query(&library(), &reach.selector).unwrap();

    assert_eq!(reach.selector, "reach(//app.py) except reach(//plugin.py)");
    assert_eq!(
        files(&reach),
        [
            ("app.py", Sure::Certain),
            ("core.py", Sure::Possible),
            ("util.py", Sure::Certain),
        ]
    );
    assert_eq!(files(&query), files(&reach));
    assert_eq!(
        (query.files.total, query.files.certain),
        (reach.files.total, reach.files.certain)
    );
}

/// A member reached from a set that a call may name alone is possible, whichever question lists it: a reach of a set with a call in it says what a query of its own selector says.
///
/// Scenario: on the library, where `boot.py` imports `hook.py` perhaps and `hook.py` imports `util.py` surely, `reach 'reach(boot.py, when=at-import) except boot.py'` is asked, a set that holds `hook.py` on the possible graph alone; and its answer's selector is asked again as a query.
///
/// Expected behavior:
/// - the reach lists `hook.py` and `util.py`, each possible, though a certain edge joins them, since the set that the reach starts from may not hold `hook.py`;
/// - the query of its selector lists the same files, each as surely.
#[test]
fn a_member_reached_from_a_set_that_a_call_may_name_alone_is_possible_whichever_question_lists_it()
{
    let reach = asked_reached(
        &library(),
        &asking("reach(boot.py, when=at-import) except boot.py", None),
        Direction::Reach,
    )
    .unwrap();
    let query = asked_query(&library(), &reach.selector).unwrap();

    assert_eq!(
        reach.selector,
        "reach(reach(//boot.py, when=at-import) except //boot.py)"
    );
    assert_eq!(
        files(&reach),
        [("hook.py", Sure::Possible), ("util.py", Sure::Possible)]
    );
    assert_eq!(files(&query), files(&reach));
}

/// A set with no call inside it is certain where certain edges reach it, as before: its sets to avoid, keep and drop read the same on either graph.
///
/// Scenario: on the library, `reach app.py --avoiding util.py`, `reach boot.py --only 'hook.py union util.py' --exclude core.py` and `dependents util.py --exclude plugin.py` are asked, each set a path or a list of paths; and each answer's selector is asked again as a query.
///
/// Expected behavior:
/// - the first lists `app.py`, `core.py` and `util.py`, each certain;
/// - the second lists `hook.py` and `util.py`, each possible, since only a possible edge reaches them from `boot.py`;
/// - the third lists `app.py`, `hook.py` and `util.py` certain, and `boot.py`, joined to it through a possible edge, possible;
/// - each query of a selector lists the same files, each as surely.
#[test]
fn a_set_with_no_call_inside_it_is_certain_where_certain_edges_reach_it() {
    let avoiding = Question {
        avoiding: Some("util.py".to_owned()),
        ..asking("app.py", None)
    };
    let narrowed = Question {
        only: Some("hook.py union util.py".to_owned()),
        exclude: Some("core.py".to_owned()),
        ..asking("boot.py", None)
    };
    let dropped = Question {
        exclude: Some("plugin.py".to_owned()),
        ..asking("util.py", None)
    };

    let answers = [
        asked_reached(&library(), &avoiding, Direction::Reach).unwrap(),
        asked_reached(&library(), &narrowed, Direction::Reach).unwrap(),
        asked_reached(&library(), &dropped, Direction::Dependents).unwrap(),
    ];

    assert_eq!(
        answers.each_ref().map(files),
        [
            vec![
                ("app.py", Sure::Certain),
                ("core.py", Sure::Certain),
                ("util.py", Sure::Certain),
            ],
            vec![("hook.py", Sure::Possible), ("util.py", Sure::Possible)],
            vec![
                ("app.py", Sure::Certain),
                ("boot.py", Sure::Possible),
                ("hook.py", Sure::Certain),
                ("util.py", Sure::Certain),
            ],
        ]
    );
    for answer in &answers {
        let query = asked_query(&library(), &answer.selector).unwrap();
        assert_eq!(files(&query), files(answer), "{}", answer.selector);
    }
}

/// A call in a set to avoid, in a set to keep, and in a question of dependents gives each member the certainty that a query of the answer's selector gives.
///
/// Scenario: on the service, where `api.py` imports `db.py` surely and `db.py` `orm.py` surely, `orm.py` imports `sqlalchemy`, and `plug.py` imports `db.py` perhaps, three questions are asked: `reach api.py --avoiding 'reach(plug.py) except plug.py'`, a set to avoid that holds `db.py` and `orm.py` on the possible graph alone; `reach api.py --only 'reach(plug.py)'`, a set to keep that holds them on that graph alone; and `dependents orm.py --exclude 'reach(plug.py)'`. Each answer's selector is asked again as a query.
///
/// Expected behavior:
/// - the first lists `api.py` and `db.py` certain, and `orm.py` and `sqlalchemy`, reached only through `db.py`, which the set to avoid may hold, possible;
/// - the second lists `db.py`, `orm.py` and `sqlalchemy`, each possible, since the set kept may not hold them;
/// - the third lists `api.py` certain, and `db.py` and `orm.py`, which the set dropped may hold, possible;
/// - each query of a selector lists the same files and packages, each as surely.
#[test]
fn a_call_in_a_set_avoided_or_kept_or_in_a_dependents_gives_each_member_its_query_s_certainty() {
    let avoided = Question {
        avoiding: Some("reach(plug.py) except plug.py".to_owned()),
        ..asking("api.py", None)
    };
    let kept = Question {
        only: Some("reach(plug.py)".to_owned()),
        ..asking("api.py", None)
    };
    let dropped = Question {
        exclude: Some("reach(plug.py)".to_owned()),
        ..asking("orm.py", None)
    };

    let answers = [
        asked_reached(&service(), &avoided, Direction::Reach).unwrap(),
        asked_reached(&service(), &kept, Direction::Reach).unwrap(),
        asked_reached(&service(), &dropped, Direction::Dependents).unwrap(),
    ];

    assert_eq!(
        answers
            .each_ref()
            .map(|answer| (files(answer), packages(answer))),
        [
            (
                vec![
                    ("api.py", Sure::Certain),
                    ("db.py", Sure::Certain),
                    ("orm.py", Sure::Possible),
                ],
                vec![("sqlalchemy", Sure::Possible)],
            ),
            (
                vec![("db.py", Sure::Possible), ("orm.py", Sure::Possible)],
                vec![("sqlalchemy", Sure::Possible)],
            ),
            (
                vec![
                    ("api.py", Sure::Certain),
                    ("db.py", Sure::Possible),
                    ("orm.py", Sure::Possible),
                ],
                vec![],
            ),
        ]
    );
    for answer in &answers {
        let query = asked_query(&service(), &answer.selector).unwrap();
        assert_eq!(
            (files(&query), packages(&query)),
            (files(answer), packages(answer)),
            "{}",
            answer.selector
        );
    }
}

/// A question with no call gives each package, as each file, the certainty of the certain edges that reach it.
///
/// Scenario: on the service, `reach api.py` and `reach plug.py` are asked, neither with a call, and each answer's selector is asked again as a query.
///
/// Expected behavior:
/// - the reach of `api.py` lists `sqlalchemy` certain, since certain edges reach it;
/// - that of `plug.py` lists it possible, since only a possible edge leaves `plug.py`, and `db.py` and `orm.py` possible too;
/// - each query of a selector lists the same files and packages, each as surely.
#[test]
fn a_package_of_a_question_with_no_call_is_certain_where_certain_edges_reach_it() {
    let answers = [
        asked_reached(&service(), &asking("api.py", None), Direction::Reach).unwrap(),
        asked_reached(&service(), &asking("plug.py", None), Direction::Reach).unwrap(),
    ];

    assert_eq!(
        answers
            .each_ref()
            .map(|answer| (files(answer), packages(answer))),
        [
            (
                vec![
                    ("api.py", Sure::Certain),
                    ("db.py", Sure::Certain),
                    ("orm.py", Sure::Certain),
                ],
                vec![("sqlalchemy", Sure::Certain)],
            ),
            (
                vec![
                    ("db.py", Sure::Possible),
                    ("orm.py", Sure::Possible),
                    ("plug.py", Sure::Certain),
                ],
                vec![("sqlalchemy", Sure::Possible)],
            ),
        ]
    );
    for answer in &answers {
        let query = asked_query(&service(), &answer.selector).unwrap();
        assert_eq!(
            (files(&query), packages(&query)),
            (files(answer), packages(answer)),
            "{}",
            answer.selector
        );
    }
}
