// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sets and words that the next actions carry: a set kept of several operands narrowed to each kind, an action that moves on carrying the point and the set to avoid alone, and a node written as its selector and a shell word (section 5 of `docs/spec/questions.md`).

use std::sync::Arc;

use ::run::{Counted, Found, Given, InMemory, Members, Question, Sure};

use super::{AT, HERE, asked, chain, found, next, of, to};
use crate::{answer, tree};

/// Returns the members of a reach cut at 100, 101 files, found as the one file `//a.py` and asked with `given`.
fn cut(given: Given) -> Members {
    Members {
        selector: "dependents(//a.py)".to_owned(),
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
            ..found(Some("//a.py"), None)
        },
    }
}

/// A cut list asked to keep a set of several operands is narrowed to each kind, the set in parentheses, whichever order its operands stand in.
///
/// Scenario: an engine answers `dependents a.py --only 'src union kind:test'` and `dependents a.py --only 'kind:test union src'` each with 101 files, found as `//a.py`, the set kept written `//src union kind:test` and `kind:test union //src`.
///
/// Expected behavior:
/// - the first offers `--only '(//src union kind:test) intersect kind:source'` and the same with `kind:test`, then the description;
/// - the second, whose set opens with `kind:` but is no one kind, offers `--only '(kind:test union //src) intersect kind:source'` and the same with `kind:test`, then the description.
#[test]
fn a_cut_list_kept_to_a_set_of_several_operands_is_narrowed_to_each_kind_in_either_order() {
    let kept = |only: &str| Given {
        only: Some(only.to_owned()),
        ..Given::default()
    };
    let question = |only: &str| Question {
        only: Some(only.to_owned()),
        ..of("a.py")
    };
    let engine = InMemory::new()
        .with_dependents(
            HERE,
            question("src union kind:test"),
            Ok(cut(kept("//src union kind:test"))),
        )
        .with_dependents(
            HERE,
            question("kind:test union src"),
            Ok(cut(kept("kind:test union //src"))),
        );
    let program = tree(Arc::new(engine));
    let ask = |only: &str| {
        let words = ["dependents", "a.py", "--only", only].map(str::to_owned);
        next(&answer(&program, &words, None, AT))
    };
    let narrowing = |set: &str| {
        ["source", "test"]
            .map(|kind| format!("ordy dependents //a.py --only '({set}) intersect kind:{kind}'"))
            .into_iter()
            .chain(["ordy describe dependents".to_owned()])
            .collect::<Vec<_>>()
    };

    let first = ask("src union kind:test");
    let second = ask("kind:test union src");

    assert_eq!(first, narrowing("//src union kind:test"));
    assert_eq!(second, narrowing("kind:test union //src"));
}

/// An action that moves on carries the point and the set to avoid alone, so a set kept that no line carries withholds only the actions that ask the same question.
///
/// Scenario: an engine answers `why a.py --to d.py --only k` with a witness through `b.py` and `c.py`, and `why a.py --to e.py --only k` with none, each set found as one file, the set kept written as a path that holds a tab, a control character.
///
/// Expected behavior:
/// - after the witness: no other route, which would keep the set, then `dependents //d.py`, then the description;
/// - with no witness: `reach //a.py` and `dependents //e.py`, then the description.
#[test]
fn an_action_that_moves_on_is_offered_though_the_set_kept_cannot_be_carried() {
    let given = Given {
        only: Some("\"//k\tl.py\"".to_owned()),
        ..Given::default()
    };
    let one = |end: &str| Found {
        given: given.clone(),
        ..found(Some("//a.py"), Some(&format!("//{end}")))
    };
    let kept = |end: &str| Question {
        only: Some("k".to_owned()),
        ..to("a.py", end)
    };
    let engine = || {
        InMemory::new()
            .with_why(
                HERE,
                kept("d.py"),
                Ok(chain("d.py", Some(&["b.py", "c.py", "d.py"]), one("d.py"))),
            )
            .with_why(HERE, kept("e.py"), Ok(chain("e.py", None, one("e.py"))))
    };

    let witness = asked(engine(), "why a.py --to d.py --only k");
    let none = asked(engine(), "why a.py --to e.py --only k");

    assert_eq!(
        next(&witness),
        ["ordy dependents //d.py", "ordy describe why"]
    );
    assert_eq!(
        next(&none),
        [
            "ordy reach //a.py",
            "ordy dependents //e.py",
            "ordy describe why"
        ]
    );
}

/// A node is written as the selector that names it, and each word as one that a shell reads as it is written.
///
/// Scenario: paths and a package as an answer writes them, and texts, are written: a path with a space, with a single quote, with a double quote, with a tab, with a part that opens with `-`, with a tilde and with a letter outside ASCII, and `ext:httpx`.
///
/// Expected behavior:
/// - a path is `//` and the path, in double quotes where it holds a space, and a package `ext:` and its name;
/// - a path that holds a double quote, which no selector writes, or a tab, a control character, is written as nothing;
/// - a word of ASCII letters and digits, `/`, `.`, `_`, `-` and `:` that does not open with `-` is written as it is; any other in single quotes, each single quote of it written `'\''`;
/// - a word that holds a control character is written as nothing.
#[test]
fn a_node_is_written_as_its_selector_and_each_word_as_a_shell_reads_it() {
    use super::super::word::{selector, shell};

    let nodes = [
        "a b.py",
        "it's.py",
        "pkg/-d.py",
        "ext:httpx",
        "say\"hi\".py",
        "t\tb.py",
    ]
    .map(selector);
    let words = [
        "//it's.py",
        "//pkg/-d.py",
        "//~h.py",
        "//café.py",
        "-x",
        "\"//a b.py\"",
        "a\u{7}",
    ]
    .map(shell);

    assert_eq!(
        nodes,
        [
            Some("\"//a b.py\"".to_owned()),
            Some("//it's.py".to_owned()),
            Some("//pkg/-d.py".to_owned()),
            Some("ext:httpx".to_owned()),
            None,
            None,
        ]
    );
    assert_eq!(
        words,
        [
            Some(r"'//it'\''s.py'".to_owned()),
            Some("//pkg/-d.py".to_owned()),
            Some("'//~h.py'".to_owned()),
            Some("'//café.py'".to_owned()),
            Some("'-x'".to_owned()),
            Some("'\"//a b.py\"'".to_owned()),
            None,
        ]
    );
}
