// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `query`: its one selector and `--at`, the options of the other questions refused, and its next actions after a cut list and after its own refusals (sections 1, 4 and 5 of `docs/spec/questions.md`).

use std::sync::Arc;

use ::run::{Counted, Found, Given, InMemory, Members, Sure, Unasked};

use super::{AT, COMMIT, HERE, args, asked, next, of, told};
use crate::{answer, tree};

/// Returns the set named `selector`, which holds 101 files, cut at 100, and asked with `given`.
fn cut(selector: &str, given: Given) -> Members {
    Members {
        selector: selector.to_owned(),
        when: "mentioned".to_owned(),
        files: Counted::of(
            (0..101)
                .map(|at| (format!("f{at:03}.py"), Sure::Certain))
                .collect(),
        ),
        packages: Counted::of(Vec::new()),
        unresolved: None,
        found: Found {
            given,
            ..Found::default()
        },
    }
}

/// A query takes one selector, its words joined by one space, and `--at` alone: the point and the sets of the other questions are refused as options that it does not take.
///
/// Scenario: on an engine that answers `query 'a.py union b.py'` with a set of 101 files, the lines `query a.py union b.py`, `query a.py union b.py --at HEAD`, `query`, `query a.py --when at-import`, `query a.py --only kind:test`, `query a.py --avoiding b.py` and `query a.py --at` are answered.
///
/// Expected behavior:
/// - the first is answered, exiting `0`, its `args` the one `selector` `a.py union b.py`;
/// - the second carries `selector` and `at`;
/// - `query` alone is refused `missing_option`, `<selector>`, exiting `2`;
/// - `--when`, `--only` and `--avoiding` are each refused `unknown_option`, exiting `2`;
/// - `--at` with no value is refused `invalid_option_use`, `no_value`.
#[test]
fn a_query_takes_one_selector_and_at_alone() {
    let engine = || {
        InMemory::new().with_query(
            HERE,
            of("a.py union b.py"),
            Ok(cut("//a.py union //b.py", Given::default())),
        )
    };

    let joined = asked(engine(), "query a.py union b.py");
    let at = asked(engine(), "query a.py union b.py --at HEAD");
    let refused = |line: &str| told(&asked(InMemory::new(), line));

    assert_eq!((told(&joined).0.as_str(), joined.exit()), ("ok", 0));
    assert_eq!(args(&joined), r#"{"selector":"a.py union b.py"}"#);
    assert_eq!(args(&at), r#"{"selector":"a.py union b.py","at":"HEAD"}"#);
    assert_eq!(
        refused("query"),
        (
            "missing_option".to_owned(),
            r#"{"option":"<selector>"}"#.to_owned(),
            2
        )
    );
    for option in ["--when at-import", "--only kind:test", "--avoiding b.py"] {
        let (reason, _, exit) = refused(&format!("query a.py {option}"));
        assert_eq!((reason.as_str(), exit), ("unknown_option", 2), "{option}");
    }
    assert_eq!(
        refused("query a.py --at"),
        (
            "invalid_option_use".to_owned(),
            r#"{"option":"--at","why":"no_value"}"#.to_owned(),
            2
        )
    );
}

/// After a cut list, a query is asked again of its selector intersected with each kind, in parentheses where it has several operands, with the commit that it read; none where it is one kind.
///
/// Scenario: an engine answers, with 101 files each, `query shop`, its selector `//shop`; `query 'a.py union b.py'`, its selector `//a.py union //b.py`, read at the commit [`COMMIT`]; and `query kind:test`.
///
/// Expected behavior:
/// - the first offers `ordy query '//shop intersect kind:source'` and the same with `kind:test`, then the description of `query`;
/// - the second offers `ordy query '(//a.py union //b.py) intersect kind:source' --at <commit>` and the same with `kind:test`, then the description;
/// - the third offers the description alone, since its selector keeps one kind already.
#[test]
fn after_a_cut_list_a_query_is_asked_again_of_its_selector_and_each_kind() {
    let at = Given {
        at: Some(COMMIT.to_owned()),
        ..Given::default()
    };
    let engine = InMemory::new()
        .with_query(HERE, of("shop"), Ok(cut("//shop", Given::default())))
        .with_query(
            HERE,
            of("a.py union b.py"),
            Ok(cut("//a.py union //b.py", at)),
        )
        .with_query(
            HERE,
            of("kind:test"),
            Ok(cut("kind:test", Given::default())),
        );
    let program = tree(Arc::new(engine));
    let ask = |line: &str| {
        let words: Vec<String> = line.split(' ').map(str::to_owned).collect();
        answer(&program, &words, None, AT)
    };
    let described = "ordy describe query".to_owned();

    assert_eq!(
        next(&ask("query shop")),
        [
            "ordy query '//shop intersect kind:source'".to_owned(),
            "ordy query '//shop intersect kind:test'".to_owned(),
            described.clone(),
        ]
    );
    assert_eq!(
        next(&ask("query a.py union b.py")),
        [
            format!("ordy query '(//a.py union //b.py) intersect kind:source' --at {COMMIT}"),
            format!("ordy query '(//a.py union //b.py) intersect kind:test' --at {COMMIT}"),
            described.clone(),
        ]
    );
    assert_eq!(next(&ask("query kind:test")), [described]);
}

/// A query's own refusals are spelled with the selector's canonical form, and offer the description of the leaf and the list of every leaf.
///
/// Scenario: an engine refuses `query 'units(app.py)'` as a set of units, written `units(//app.py)`, and `query missing:` as one that holds missing names.
///
/// Expected behavior:
/// - the first is refused `holds_units` and the second `holds_missing`, each exiting `6`, with `details.option` `<selector>` and `details.selector` the canonical form;
/// - each offers `ordy describe query`, then `ordy describe`.
#[test]
fn a_query_s_own_refusals_say_the_selector_and_offer_the_descriptions() {
    let engine = || {
        InMemory::new()
            .with_query(
                HERE,
                of("units(app.py)"),
                Err(Unasked::HoldsUnits {
                    selector: "units(//app.py)".to_owned(),
                }),
            )
            .with_query(
                HERE,
                of("missing:"),
                Err(Unasked::HoldsMissing {
                    selector: "missing:".to_owned(),
                }),
            )
    };

    let units = asked(engine(), "query units(app.py)");
    let missing = asked(engine(), "query missing:");

    assert_eq!(
        told(&units),
        (
            "holds_units".to_owned(),
            r#"{"option":"<selector>","selector":"units(//app.py)"}"#.to_owned(),
            6
        )
    );
    assert_eq!(
        told(&missing),
        (
            "holds_missing".to_owned(),
            r#"{"option":"<selector>","selector":"missing:"}"#.to_owned(),
            6
        )
    );
    for refused in [&units, &missing] {
        assert_eq!(
            next(refused),
            ["ordy describe query".to_owned(), "ordy describe".to_owned()]
        );
    }
}
