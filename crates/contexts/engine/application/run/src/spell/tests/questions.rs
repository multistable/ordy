// SPDX-License-Identifier: MIT OR Apache-2.0
//! The spelling of the questions `why`, `reach`, `dependents` and `query`: the published chain and set with what a next action may name, and each refusal by the part as its leaf's template writes it.

use formats::{Code, Reason};

use super::AT;
use crate::Because;
use crate::calls::UnresolvedCalls;
use crate::engine::{Asked, InMemory, Unanswered};
use crate::question::{
    Chain, Counted, Found, Hop, HopWord, Members, Part, Question, Sure, Unasked, Witness,
};
use crate::spell::refused::quoting;
use crate::spell::{dependents, query, reach, why};

/// Returns the question asked of `asked`.
fn asking(asked: &str) -> Question {
    Question {
        asked: asked.to_owned(),
        ..Question::default()
    }
}

/// A chain is spelled as the published result of `why`, each hop with its hop word and mechanism, and with what its sets name.
///
/// Scenario: an engine in memory answers `why a.py` with a possible witness of one hop from `a.py` to `b.py`, later, by `parent package`, with no line, and its first set found as `//a.py`.
///
/// Expected behavior:
/// - the result is the chain, its hop holding no `line`, its `when` `later` and its `mechanism` `parent package`;
/// - its `unresolved` holds the 1 call in 1 file that the answer counts;
/// - what is found is handed beside it, `//a.py`.
#[test]
fn a_chain_is_spelled_with_its_hops_and_what_its_sets_name() {
    let found = Found {
        asked: Some("//a.py".to_owned()),
        ..Found::default()
    };
    let answer = Chain {
        from: "//a.py".to_owned(),
        to: "//b.py".to_owned(),
        when: "mentioned".to_owned(),
        avoiding: None,
        witness: Some(Witness {
            sure: Sure::Possible,
            weakest: Some(HopWord::Later),
            start: "a.py".to_owned(),
            end: "b.py".to_owned(),
            hops: vec![Hop {
                file: "a.py".to_owned(),
                line: None,
                imports: "b.py".to_owned(),
                sure: Sure::Possible,
                when: HopWord::Later,
                mechanism: "parent package".to_owned(),
            }],
        }),
        unresolved: Some(UnresolvedCalls { calls: 1, files: 1 }),
        found: found.clone(),
    };
    let engine = InMemory::new().with_why(".", asking("a.py"), Ok(answer));

    let answered = why(&engine, &Asked::here(), &asking("a.py"), AT).unwrap();

    assert_eq!(
        answered.answer.value()["witness"].to_string(),
        r#"{"certainty":"possible","weakest":"later","start":"a.py","end":"b.py","hops":[{"file":"a.py","imports":"b.py","edge":"possible","when":"later","mechanism":"parent package"}]}"#
    );
    assert_eq!(
        answered.answer.value()["unresolved"].to_string(),
        r#"{"calls":1,"files":1}"#
    );
    assert_eq!(answered.found, found);
}

/// Members are spelled as the published set, files and packages each with how surely and counted.
///
/// Scenario: an engine in memory answers `reach a.py` with `a.py` certain and `b.py` possible, and the package `httpx` possible.
///
/// Expected behavior:
/// - the result's `files` counts 2 of 2, 1 certain and none cut, and lists `a.py` certain and `b.py` possible;
/// - its `packages` counts 1 of 1, none certain and none cut, and lists `httpx` possible;
/// - its `unresolved` holds the 3 calls in 2 files that the answer counts.
#[test]
fn members_are_spelled_as_the_published_set() {
    let answer = Members {
        selector: "reach(//a.py)".to_owned(),
        when: "mentioned".to_owned(),
        files: Counted::of(vec![
            ("a.py".to_owned(), Sure::Certain),
            ("b.py".to_owned(), Sure::Possible),
        ]),
        packages: Counted::of(vec![("httpx".to_owned(), Sure::Possible)]),
        unresolved: Some(UnresolvedCalls { calls: 3, files: 2 }),
        found: Found::default(),
    };
    let engine = InMemory::new().with_reach(".", asking("a.py"), Ok(answer));

    let value = reach(&engine, &Asked::here(), &asking("a.py"), AT)
        .unwrap()
        .answer
        .value();

    assert_eq!(
        value["files"].to_string(),
        r#"{"count":2,"total":2,"certain":1,"truncated":false,"members":[{"path":"a.py","certainty":"certain"},{"path":"b.py","certainty":"possible"}]}"#
    );
    assert_eq!(
        value["packages"].to_string(),
        r#"{"count":1,"total":1,"certain":0,"truncated":false,"members":[{"name":"httpx","certainty":"possible"}]}"#
    );
    assert_eq!(value["unresolved"].to_string(), r#"{"calls":3,"files":2}"#);
}

/// Each refusal of a question is spelled by its reason, naming the part as its leaf's template writes it, with the set and its name that names nothing, and the sets offered in its place handed beside it.
///
/// Scenario: an engine in memory refuses `why a.py`'s point `soon`; `why a.py`'s second set at byte 4; `reach a.py`'s set to avoid, as a name of it naming nothing; `reach b.py`'s set likewise; `dependents a.py`'s set `//a.py union //c.py`, as its name `//c.py` naming nothing, offering the set `//a.py union //a.py`; and `dependents b.py` as a graph that could not be built.
///
/// Expected behavior:
/// - the point is `invalid_point`, under `invalid_input`, its `option` `--when` and its `value` `soon`;
/// - the second set is `invalid_selector`, its `option` `--to` and its `at` `4`;
/// - the set to avoid is `names_nothing`, under `invalid_input`, its `option` `--avoiding`, with no nearest file;
/// - the set of `reach` is `names_nothing`, its `option` `<from>`, and the set of `dependents` its `option` `<to>`, its `selector` `//a.py union //c.py` and its `name` `//c.py`, handing `//a.py union //a.py` beside it;
/// - the graph is `unbuilt_graph`, with the folder `.` asked.
#[test]
fn each_refusal_of_a_question_names_the_part_as_its_template_writes_it() {
    let nothing = |part, nearest: &[&str]| Unasked::NamesNothing {
        part,
        selector: "//a.py union //c.py".to_owned(),
        name: "//c.py".to_owned(),
        nearest: nearest.iter().map(|set| (*set).to_owned()).collect(),
        posed: Box::default(),
    };
    let engine = InMemory::new()
        .with_why(
            ".",
            asking("a.py"),
            Err(Unasked::NoPoint {
                value: "soon".to_owned(),
            }),
        )
        .with_why(
            ".",
            asking("b.py"),
            Err(Unasked::NoSelector {
                part: Part::To,
                at: 4,
                why: Because::words("A `)` is missing."),
            }),
        )
        .with_reach(".", asking("a.py"), Err(nothing(Part::Avoiding, &[])))
        .with_reach(".", asking("b.py"), Err(nothing(Part::Asked, &[])))
        .with_dependents(
            ".",
            asking("a.py"),
            Err(nothing(Part::Asked, &["//a.py union //a.py"])),
        )
        .with_dependents(
            ".",
            asking("b.py"),
            Err(Unasked::Unanswered(Unanswered::Unbuilt {
                folder: ".".to_owned(),
                why: "No graph.".to_owned(),
            })),
        );
    let here = Asked::here();

    let point = why(&engine, &here, &asking("a.py"), AT).unwrap_err();
    let selector = why(&engine, &here, &asking("b.py"), AT).unwrap_err();
    let avoided = reach(&engine, &here, &asking("a.py"), AT).unwrap_err();
    let from = reach(&engine, &here, &asking("b.py"), AT).unwrap_err();
    let asked = dependents(&engine, &here, &asking("a.py"), AT).unwrap_err();
    let unbuilt = dependents(&engine, &here, &asking("b.py"), AT).unwrap_err();

    assert_eq!(
        (point.refusal.known(), point.refusal.code()),
        (Some(Reason::InvalidPoint), Code::InvalidInput)
    );
    assert_eq!(point.refusal.details()["option"], "--when");
    assert_eq!(point.refusal.details()["value"], "soon");
    assert_eq!(selector.refusal.known(), Some(Reason::InvalidSelector));
    assert_eq!(selector.refusal.details()["option"], "--to");
    assert_eq!(selector.refusal.details()["at"], "4");
    assert_eq!(
        (avoided.refusal.known(), avoided.refusal.code()),
        (Some(Reason::NamesNothing), Code::InvalidInput)
    );
    assert_eq!(avoided.refusal.details()["option"], "--avoiding");
    assert_eq!(avoided.nearest, Vec::<String>::new());
    assert_eq!(from.refusal.details()["option"], "<from>");
    assert_eq!(asked.refusal.details()["option"], "<to>");
    assert_eq!(asked.refusal.details()["selector"], "//a.py union //c.py");
    assert_eq!(asked.refusal.details()["name"], "//c.py");
    assert_eq!(asked.nearest, ["//a.py union //a.py"]);
    assert_eq!(unbuilt.refusal.known(), Some(Reason::UnbuiltGraph));
    assert_eq!(unbuilt.refusal.details()["folder"], ".");
}

/// A query's answer is spelled as the published set, and its refusals by its one part, `<selector>`, with the selector's canonical form.
///
/// Scenario: an engine in memory answers `query a.py` with `a.py` certain; refuses `query 'units(a.py)'` as a set of units, `query missing:` as one that holds missing names, and `query b.py` as its name naming nothing.
///
/// Expected behavior:
/// - the answer is the set of `//a.py`, at `mentioned`, its one file certain;
/// - the first refusal is `holds_units` and the second `holds_missing`, each under `invalid_input`, its `option` `<selector>` and its `selector` the canonical form, offering nothing beside it;
/// - the third is `names_nothing`, its `option` `<selector>`.
#[test]
fn a_query_is_spelled_as_the_set_and_its_refusals_by_its_selector() {
    let set = Members {
        selector: "//a.py".to_owned(),
        when: "mentioned".to_owned(),
        files: Counted::of(vec![("a.py".to_owned(), Sure::Certain)]),
        packages: Counted::of(Vec::new()),
        unresolved: None,
        found: Found::default(),
    };
    let engine = InMemory::new()
        .with_query(".", asking("a.py"), Ok(set))
        .with_query(
            ".",
            asking("units(a.py)"),
            Err(Unasked::HoldsUnits {
                selector: "units(//a.py)".to_owned(),
            }),
        )
        .with_query(
            ".",
            asking("missing:"),
            Err(Unasked::HoldsMissing {
                selector: "missing:".to_owned(),
            }),
        )
        .with_query(
            ".",
            asking("b.py"),
            Err(Unasked::NamesNothing {
                part: Part::Asked,
                selector: "//b.py".to_owned(),
                name: "//b.py".to_owned(),
                nearest: Vec::new(),
                posed: Box::default(),
            }),
        );
    let here = Asked::here();

    let answered = query(&engine, &here, &asking("a.py"), AT).unwrap();
    let units = query(&engine, &here, &asking("units(a.py)"), AT).unwrap_err();
    let missing = query(&engine, &here, &asking("missing:"), AT).unwrap_err();
    let nothing = query(&engine, &here, &asking("b.py"), AT).unwrap_err();

    let value = answered.answer.value();
    assert_eq!(
        (value["selector"].as_str(), value["when"].as_str()),
        (Some("//a.py"), Some("mentioned"))
    );
    assert_eq!(
        value["files"].to_string(),
        r#"{"count":1,"total":1,"certain":1,"truncated":false,"members":[{"path":"a.py","certainty":"certain"}]}"#
    );
    for (refused, reason, selector) in [
        (&units, Reason::HoldsUnits, "units(//a.py)"),
        (&missing, Reason::HoldsMissing, "missing:"),
    ] {
        assert_eq!(
            (refused.refusal.known(), refused.refusal.code()),
            (Some(reason), Code::InvalidInput)
        );
        assert_eq!(refused.refusal.details()["option"], "<selector>");
        assert_eq!(refused.refusal.details()["selector"], selector);
        assert_eq!(refused.nearest, Vec::<String>::new());
    }
    assert_eq!(nothing.refusal.known(), Some(Reason::NamesNothing));
    assert_eq!(nothing.refusal.details()["option"], "<selector>");
}

/// A why's quotes are written at the lengths that the published language halves from its own, the first of which is the domain's: `formats`' `QUOTE` and `declarations`' `QUOTED` are one length.
///
/// Scenario: the two lengths are read, and why a selector is refused, two operators side by side whose readings are each 60 letters, is written as a refusal's detail carries it.
///
/// Expected behavior:
/// - `QUOTE` and `QUOTED` are each 48;
/// - the detail as written first is the why as the domain writes it, each reading quoted by its first 48 letters.
#[test]
fn a_why_s_quotes_are_as_long_in_the_published_language_as_in_the_domain_s_words() {
    let mixed = graph::Reason::Mixed {
        left: "a".repeat(60),
        right: "b".repeat(60),
    };
    let because = Because::of(declarations::Why::selector(mixed));

    assert_eq!((formats::QUOTE, declarations::QUOTED), (48, 48));
    assert_eq!(quoting(&because).as_written(), because.to_string());
}
