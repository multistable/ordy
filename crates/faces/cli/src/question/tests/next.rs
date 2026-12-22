// SPDX-License-Identifier: MIT OR Apache-2.0
//! The next actions of the three leaves: each the same question as it was asked, changed only where it narrows its answer or moves on, made from what the program found (section 5 of `docs/spec/questions.md`).

use std::sync::Arc;

use ::run::{Counted, Found, Given, InMemory, Members, Part, Posed, Question, Sure, Unasked};
use serde_json::Value;

use super::{AT, COMMIT, HERE, asked, chain, found, next, of, to, told};
use crate::{answer, tree};

/// After a witness the next actions seek another route and what loads its end; with no witness, what the first set loads and what loads the second.
///
/// Scenario: an engine answers `why a.py --to d.py` with a witness through `b.py` and `c.py`, `why a.py --to b.py` with one of one hop, `why a.py --to e.py` with none, each set found as one file, `why a.py --to c` with none, its second set found as `c d.py`, a path that a selector writes in double quotes, and `why a.py --to t` with none, its second set found as a path that holds a tab.
///
/// Expected behavior:
/// - each is a result that exits `0`, whether a route is found or not;
/// - after three hops: `why //a.py --to //d.py --avoiding //b.py`, `dependents //d.py`, then the description of `why`;
/// - after one hop: `dependents //b.py`, then the description;
/// - with no witness: `reach //a.py`, `dependents //e.py`, then the description;
/// - with no witness to a path that holds a space: `reach //a.py`, then `dependents '"//c d.py"'`, the selector in double quotes and the word in single quotes, then the description;
/// - with no witness to a path that holds a tab, a control character that no line carries: `reach //a.py`, then the description.
#[test]
fn the_next_actions_of_why_are_made_from_the_chain_and_from_what_was_found() {
    let one = |end: &str| found(Some("//a.py"), Some(&format!("//{end}")));
    let engine = InMemory::new()
        .with_why(
            HERE,
            to("a.py", "d.py"),
            Ok(chain("d.py", Some(&["b.py", "c.py", "d.py"]), one("d.py"))),
        )
        .with_why(
            HERE,
            to("a.py", "b.py"),
            Ok(chain("b.py", Some(&["b.py"]), one("b.py"))),
        )
        .with_why(
            HERE,
            to("a.py", "e.py"),
            Ok(chain("e.py", None, one("e.py"))),
        )
        .with_why(
            HERE,
            to("a.py", "c"),
            Ok(chain("c d.py", None, one("c d.py"))),
        )
        .with_why(
            HERE,
            to("a.py", "t"),
            Ok(chain("t\td.py", None, one("t\td.py"))),
        );
    let program = tree(Arc::new(engine));
    let ask = |words: &[&str]| {
        let words: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
        answer(&program, &words, None, AT)
    };
    let described = "ordy describe why".to_owned();

    let three = ask(&["why", "a.py", "--to", "d.py"]);
    let single = ask(&["why", "a.py", "--to", "b.py"]);
    let none = ask(&["why", "a.py", "--to", "e.py"]);
    let spaced = ask(&["why", "a.py", "--to", "c"]);
    let tabbed = ask(&["why", "a.py", "--to", "t"]);

    for answered in [&three, &single, &none, &spaced, &tabbed] {
        assert_eq!((told(answered).0.as_str(), answered.exit()), ("ok", 0));
    }
    assert_eq!(
        next(&three),
        [
            "ordy why //a.py --to //d.py --avoiding //b.py".to_owned(),
            "ordy dependents //d.py".to_owned(),
            described.clone(),
        ]
    );
    assert_eq!(
        next(&single),
        ["ordy dependents //b.py".to_owned(), described.clone()]
    );
    assert_eq!(
        next(&none),
        [
            "ordy reach //a.py".to_owned(),
            "ordy dependents //e.py".to_owned(),
            described.clone(),
        ]
    );
    assert_eq!(
        next(&spaced),
        [
            "ordy reach //a.py".to_owned(),
            "ordy dependents '\"//c d.py\"'".to_owned(),
            described.clone(),
        ]
    );
    assert_eq!(next(&tabbed), ["ordy reach //a.py".to_owned(), described]);
}

/// After a list cut at 100 that was asked of one file, the next actions ask the same question, keeping its source files and its test files.
///
/// Scenario: an engine answers `reach a.py --when at-import --avoiding x.py` with 101 files, `dependents a.py --only src` with 101 files, `dependents a.py --only kind:source` with 101 files, each found as one file, and `dependents ext:httpx` with 101 files, found as no file; each answer carries the parts that it was asked with, as the program wrote them.
///
/// Expected behavior:
/// - after `reach`: `reach //a.py --when at-import --avoiding //x.py --only kind:source`, the same with `kind:test`, then the description of `reach`;
/// - after `dependents a.py --only src`: the set kept is `//src` intersected with each kind, in single quotes, then the description of `dependents`;
/// - after `dependents a.py --only kind:source`, which keeps one kind already, and after `dependents ext:httpx`: the description alone.
#[test]
fn after_a_list_cut_at_100_the_next_actions_keep_its_source_and_its_test_files() {
    let many = |asked: Option<&str>, given: Given| Members {
        selector: "reach(//a.py)".to_owned(),
        when: given.when.clone().unwrap_or_else(|| "mentioned".to_owned()),
        files: Counted::of(
            (0..101)
                .map(|at| (format!("f{at:03}.py"), Sure::Certain))
                .collect(),
        ),
        packages: Counted::of(Vec::new()),
        found: Found {
            given,
            ..found(asked, None)
        },
    };
    let at_import = Given {
        when: Some("at-import".to_owned()),
        avoiding: Some("//x.py".to_owned()),
        ..Given::default()
    };
    let kept = |only: &str| Given {
        only: Some(only.to_owned()),
        ..Given::default()
    };
    let question = |options: Question| Question {
        asked: "a.py".to_owned(),
        ..options
    };
    let engine = || {
        InMemory::new()
            .with_reach(
                HERE,
                question(Question {
                    when: Some("at-import".to_owned()),
                    avoiding: Some("x.py".to_owned()),
                    ..Question::default()
                }),
                Ok(many(Some("//a.py"), at_import.clone())),
            )
            .with_dependents(
                HERE,
                question(Question {
                    only: Some("src".to_owned()),
                    ..Question::default()
                }),
                Ok(many(Some("//a.py"), kept("//src"))),
            )
            .with_dependents(
                HERE,
                question(Question {
                    only: Some("kind:source".to_owned()),
                    ..Question::default()
                }),
                Ok(many(Some("//a.py"), kept("kind:source"))),
            )
            .with_dependents(HERE, of("ext:httpx"), Ok(many(None, Given::default())))
    };

    let reach = asked(engine(), "reach a.py --when at-import --avoiding x.py");
    let narrowed = asked(engine(), "dependents a.py --only src");
    let one_kind = asked(engine(), "dependents a.py --only kind:source");
    let package = asked(engine(), "dependents ext:httpx");

    assert_eq!(
        next(&reach),
        [
            "ordy reach //a.py --when at-import --avoiding //x.py --only kind:source",
            "ordy reach //a.py --when at-import --avoiding //x.py --only kind:test",
            "ordy describe reach",
        ]
    );
    assert_eq!(
        next(&narrowed),
        [
            "ordy dependents //a.py --only '//src intersect kind:source'",
            "ordy dependents //a.py --only '//src intersect kind:test'",
            "ordy describe dependents",
        ]
    );
    assert_eq!(next(&one_kind), ["ordy describe dependents"]);
    assert_eq!(next(&package), ["ordy describe dependents"]);
}

/// After a witness asked with options, the next actions ask the same question: another route keeps the point and the sets, and avoids the first step too; what loads the end keeps the point and the set to avoid.
///
/// Scenario: an engine answers `why a.py --to d.py --when at-import --avoiding x.py --only d.py` with a witness through `b.py` and `c.py`, its sets found as one file each, and its parts as the program wrote them.
///
/// Expected behavior:
/// - the result exits `0`;
/// - its next actions are `why //a.py --to //d.py --when at-import --avoiding '//x.py union //b.py' --only //d.py`, `dependents //d.py --when at-import --avoiding //x.py`, then the description of `why`.
#[test]
fn the_next_actions_of_why_ask_the_same_question_with_its_options() {
    let given = Given {
        when: Some("at-import".to_owned()),
        avoiding: Some("//x.py".to_owned()),
        only: Some("//d.py".to_owned()),
        exclude: None,
        at: None,
    };
    let found = Found {
        given,
        ..found(Some("//a.py"), Some("//d.py"))
    };
    let question = Question {
        when: Some("at-import".to_owned()),
        avoiding: Some("x.py".to_owned()),
        only: Some("d.py".to_owned()),
        ..to("a.py", "d.py")
    };
    let engine = InMemory::new().with_why(
        HERE,
        question,
        Ok(chain("d.py", Some(&["b.py", "c.py", "d.py"]), found)),
    );

    let answered = asked(
        engine,
        "why a.py --to d.py --when at-import --avoiding x.py --only d.py",
    );

    assert_eq!((told(&answered).0.as_str(), answered.exit()), ("ok", 0));
    assert_eq!(
        next(&answered),
        [
            "ordy why //a.py --to //d.py --when at-import --avoiding '//x.py union //b.py' --only //d.py",
            "ordy dependents //d.py --when at-import --avoiding //x.py",
            "ordy describe why",
        ]
    );
}

/// After a question asked at a revision, each next action that asks a question carries `--at` and the commit that the answer says it read, by its id, and never the name that the line gave.
///
/// Scenario: an engine answers `why a.py --to d.py` with a witness through `b.py` and `c.py`, and `reach a.py` with 101 files, each found as one file; and refuses `reach b.py` as its one name naming nothing, with `//a.py` in its place; each answer says, and the refusal poses again, the commit [`COMMIT`]. Each is asked with `--at HEAD`.
///
/// Expected behavior:
/// - after the witness: `why //a.py --to //d.py --avoiding //b.py --at <commit>`, `dependents //d.py --at <commit>`, then the description of `why`;
/// - after the reach cut at 100: `reach //a.py --only kind:source --at <commit>`, the same with `kind:test`, then the description of `reach`;
/// - after the name that names nothing: `reach //a.py --at <commit>`, then the description of `reach` and the list of every leaf.
#[test]
fn the_next_actions_of_a_question_at_a_revision_carry_its_commit_by_its_id() {
    let at = || Given {
        at: Some(COMMIT.to_owned()),
        ..Given::default()
    };
    let many = Members {
        selector: "reach(//a.py)".to_owned(),
        when: "mentioned".to_owned(),
        files: Counted::of(
            (0..101)
                .map(|file| (format!("f{file:03}.py"), Sure::Certain))
                .collect(),
        ),
        packages: Counted::of(Vec::new()),
        found: Found {
            given: at(),
            ..found(Some("//a.py"), None)
        },
    };
    let routed = Found {
        given: at(),
        ..found(Some("//a.py"), Some("//d.py"))
    };
    let engine = || {
        InMemory::new()
            .with_why(
                HERE,
                to("a.py", "d.py"),
                Ok(chain(
                    "d.py",
                    Some(&["b.py", "c.py", "d.py"]),
                    routed.clone(),
                )),
            )
            .with_reach(HERE, of("a.py"), Ok(many.clone()))
            .with_reach(
                HERE,
                of("b.py"),
                nothing(
                    Part::Asked,
                    ("//b.py", "//b.py"),
                    &["//a.py"],
                    ("//b.py", None, at()),
                ),
            )
    };

    let why = asked(engine(), "why a.py --to d.py --at HEAD");
    let reach = asked(engine(), "reach a.py --at HEAD");
    let refused = asked(engine(), "reach b.py --at HEAD");

    assert_eq!(
        next(&why),
        [
            format!("ordy why //a.py --to //d.py --avoiding //b.py --at {COMMIT}"),
            format!("ordy dependents //d.py --at {COMMIT}"),
            "ordy describe why".to_owned(),
        ]
    );
    assert_eq!(
        next(&reach),
        [
            format!("ordy reach //a.py --only kind:source --at {COMMIT}"),
            format!("ordy reach //a.py --only kind:test --at {COMMIT}"),
            "ordy describe reach".to_owned(),
        ]
    );
    assert_eq!(
        next(&refused),
        [
            format!("ordy reach //a.py --at {COMMIT}"),
            "ordy describe reach".to_owned(),
            "ordy describe".to_owned(),
        ]
    );
}

/// Returns the refusal of the set `selector`, given as `part`, whose name `name` names nothing, in the question of the set asked, the second set and the other parts that the program wrote, with the sets `nearest` offered in its place.
fn nothing<T>(
    part: Part,
    (selector, name): (&str, &str),
    nearest: &[&str],
    (asked, to, given): (&str, Option<&str>, Given),
) -> Result<T, Unasked> {
    Err(Unasked::NamesNothing {
        part,
        selector: selector.to_owned(),
        name: name.to_owned(),
        nearest: nearest.iter().map(|name| (*name).to_owned()).collect(),
        posed: Box::new(Posed {
            asked: asked.to_owned(),
            to: to.map(str::to_owned),
            given,
        }),
    })
}

/// The sets that the engine gives in place of `//b.py`, with each of its nearest files: one that a command line carries, one that holds a space, and one that holds a tab, a control character that no line carries.
const FILES: [&str; 3] = ["//a.py", "\"//a b.py\"", "\"//a\tb.py\""];

/// Returns `engine` refusing, as naming nothing, the second set of `why a.py --to b.py --when at-import` and the first of `why b.py --to a.py`, each with the nearest [`FILES`].
fn refusing_why(engine: InMemory) -> InMemory {
    let at_import = Given {
        when: Some("at-import".to_owned()),
        ..Given::default()
    };
    engine
        .with_why(
            HERE,
            Question {
                when: Some("at-import".to_owned()),
                ..to("a.py", "b.py")
            },
            nothing(
                Part::To,
                ("//b.py", "//b.py"),
                &FILES,
                ("//a.py", Some("//b.py"), at_import),
            ),
        )
        .with_why(
            HERE,
            to("b.py", "a.py"),
            nothing(
                Part::Asked,
                ("//b.py", "//b.py"),
                &FILES,
                ("//b.py", Some("//a.py"), Given::default()),
            ),
        )
}

/// Returns an engine that refuses as [`refusing_why`] does; and, as naming nothing, the set of `reach b.py`, with the nearest [`FILES`], the kept set of `reach a.py --only b.py`, likewise, `reach a.py --only 'importers(b.py) intersect src'`, its name `//b.py` replaced by `//a.py` in the set, and `dependents ext:httpz`, with the nearest package `ext:httpx`; and `dependents b.py --when soon` as no point.
fn refusing() -> InMemory {
    let kept = Given {
        only: Some("//b.py".to_owned()),
        ..Given::default()
    };
    let within = Given {
        only: Some("importers(//b.py) intersect //src".to_owned()),
        ..Given::default()
    };
    refusing_why(InMemory::new())
        .with_reach(
            HERE,
            of("b.py"),
            nothing(
                Part::Asked,
                ("//b.py", "//b.py"),
                &FILES,
                ("//b.py", None, Given::default()),
            ),
        )
        .with_reach(
            HERE,
            Question {
                only: Some("b.py".to_owned()),
                ..of("a.py")
            },
            nothing(
                Part::Only,
                ("//b.py", "//b.py"),
                &FILES,
                ("//a.py", None, kept),
            ),
        )
        .with_reach(
            HERE,
            Question {
                only: Some("importers(b.py) intersect src".to_owned()),
                ..of("a.py")
            },
            nothing(
                Part::Only,
                ("importers(//b.py) intersect //src", "//b.py"),
                &["importers(//a.py) intersect //src"],
                ("//a.py", None, within),
            ),
        )
        .with_dependents(
            HERE,
            of("ext:httpz"),
            nothing(
                Part::Asked,
                ("ext:httpz", "ext:httpz"),
                &["ext:httpx"],
                ("ext:httpz", None, Given::default()),
            ),
        )
        .with_dependents(
            HERE,
            Question {
                when: Some("soon".to_owned()),
                ..of("b.py")
            },
            Err(Unasked::NoPoint {
                value: "soon".to_owned(),
            }),
        )
}

/// A set one of whose names names nothing is refused with the engine's refusal, and its next actions ask the same question with each set that the engine gives in its place, each one word of a shell.
///
/// Scenario: an engine refuses `why a.py --to b.py --when at-import` as its second set's name naming nothing, `why b.py --to a.py` as its first's, each with the sets of the nearest files `a.py`, `a b.py` and one that holds a tab; `reach b.py` likewise; `reach a.py --only b.py` as its kept set's name naming nothing; `dependents ext:httpz` with the nearest package `ext:httpx`; and `dependents b.py` with `soon`, no point.
///
/// Expected behavior:
/// - each is refused `names_nothing`, exiting `6`, with its option and the canonical form of its set and of its name, here the same;
/// - for the second set of `why`: `why //a.py --to //a.py --when at-import`, the same question with the second set each set given, `"//a b.py"` as `'"//a b.py"'`, the word in single quotes, and none for the path that holds a tab, then the description of `why` and the list of every leaf; for the first set: `why //a.py --to //a.py`, the same of `a b.py`, and the same two;
/// - for `reach`: `reach //a.py` and the same of `a b.py`, then the description of `reach` and the list;
/// - for the kept set: `reach //a.py --only //a.py` and the same of `a b.py`; for the package: `dependents ext:httpx`; each then the description and the list;
/// - the point refused is `invalid_point`, exiting `6`, with the description of `dependents` and the list as its next actions.
#[test]
fn a_set_that_names_nothing_is_refused_and_the_nearest_names_are_offered() {
    let engine = refusing;
    let then = |leaf: &str| [format!("ordy describe {leaf}"), "ordy describe".to_owned()];

    let second = asked(engine(), "why a.py --to b.py --when at-import");
    let first = asked(engine(), "why b.py --to a.py");
    let reach = asked(engine(), "reach b.py");
    let only = asked(engine(), "reach a.py --only b.py");
    let package = asked(engine(), "dependents ext:httpz");
    let point = asked(engine(), "dependents b.py --when soon");

    let names = |option: &str, selector: &str| {
        (
            "names_nothing".to_owned(),
            format!(r#"{{"option":"{option}","selector":"{selector}","name":"{selector}"}}"#),
            6,
        )
    };
    assert_eq!(told(&second), names("--to", "//b.py"));
    assert_eq!(told(&first), names("<from>", "//b.py"));
    assert_eq!(told(&reach), names("<from>", "//b.py"));
    assert_eq!(told(&only), names("--only", "//b.py"));
    assert_eq!(told(&package), names("<to>", "ext:httpz"));
    let with = |actions: &[&str], leaf: &str| {
        let actions = actions.iter().map(|action| (*action).to_owned());
        actions.chain(then(leaf)).collect::<Vec<_>>()
    };
    let spaced = "'\"//a b.py\"'";
    assert_eq!(
        next(&second),
        with(
            &[
                "ordy why //a.py --to //a.py --when at-import",
                &format!("ordy why //a.py --to {spaced} --when at-import"),
            ],
            "why"
        )
    );
    assert_eq!(
        next(&first),
        with(
            &[
                "ordy why //a.py --to //a.py",
                &format!("ordy why {spaced} --to //a.py"),
            ],
            "why"
        )
    );
    assert_eq!(
        next(&reach),
        with(
            &["ordy reach //a.py", &format!("ordy reach {spaced}")],
            "reach"
        )
    );
    assert_eq!(
        next(&only),
        with(
            &[
                "ordy reach //a.py --only //a.py",
                &format!("ordy reach //a.py --only {spaced}"),
            ],
            "reach"
        )
    );
    assert_eq!(
        next(&package),
        with(&["ordy dependents ext:httpx"], "dependents")
    );
    let refused = told(&point);
    assert_eq!((refused.0.as_str(), refused.2), ("invalid_point", 6));
    assert_eq!(next(&point), then("dependents"));
    assert_eq!(
        serde_json::from_str::<Value>(&refused.1).ok(),
        Some(serde_json::json!({"option": "--when", "value": "soon"}))
    );
}

/// A name within a set of several operands that names nothing is refused, and the next action asks the same question with the set that the engine gives in its place, as one word of a shell.
///
/// Scenario: an engine refuses `reach a.py --only 'importers(b.py) intersect src'` as its kept set's name `//b.py` naming nothing, with the set `importers(//a.py) intersect //src` in its place.
///
/// Expected behavior:
/// - it is refused `names_nothing`, exiting `6`, with the option `--only`, the set `importers(//b.py) intersect //src` and the name `//b.py`;
/// - its next actions are `reach //a.py --only 'importers(//a.py) intersect //src'`, then the description of `reach` and the list of every leaf.
#[test]
fn a_name_within_a_set_of_several_operands_is_offered_again_in_the_set_that_the_engine_gives() {
    let words = ["reach", "a.py", "--only", "importers(b.py) intersect src"].map(str::to_owned);

    let within = answer(&tree(Arc::new(refusing())), &words, None, AT);

    assert_eq!(
        told(&within),
        (
            "names_nothing".to_owned(),
            r#"{"option":"--only","selector":"importers(//b.py) intersect //src","name":"//b.py"}"#
                .to_owned(),
            6
        )
    );
    assert_eq!(
        next(&within),
        [
            "ordy reach //a.py --only 'importers(//a.py) intersect //src'",
            "ordy describe reach",
            "ordy describe"
        ]
    );
}
