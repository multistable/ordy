// SPDX-License-Identifier: MIT OR Apache-2.0
//! One meaning of `certain` in every set that a question lists: a member is certain where the lenient reading of the answer's selector names it too, whichever question lists it (3.2 of `docs/spec/questions.md`).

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

/// Returns what `reach`, or `dependents`, answers of `question` on the library, read from the top.
fn asked_reached(question: &Question, direction: Direction) -> Result<Members, Unasked> {
    let snapshot = library();
    reached(
        &Graph::<Head>::of(&snapshot),
        &Read::of(question, "", &Graph::of(&nothing()))?,
        direction,
        Counted::FIRST,
    )
}

/// Returns what a query of `selector` answers on the library.
fn asked_query(selector: &str) -> Result<Members, Unasked> {
    let snapshot = library();
    selected(
        &Graph::<Head>::of(&snapshot),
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

    let reach = asked_reached(&question, Direction::Reach).unwrap();
    let query = asked_query(&reach.selector).unwrap();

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
        &asking("reach(boot.py, when=at-import) except boot.py", None),
        Direction::Reach,
    )
    .unwrap();
    let query = asked_query(&reach.selector).unwrap();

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
        asked_reached(&avoiding, Direction::Reach).unwrap(),
        asked_reached(&narrowed, Direction::Reach).unwrap(),
        asked_reached(&dropped, Direction::Dependents).unwrap(),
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
        let query = asked_query(&answer.selector).unwrap();
        assert_eq!(files(&query), files(answer), "{}", answer.selector);
    }
}
