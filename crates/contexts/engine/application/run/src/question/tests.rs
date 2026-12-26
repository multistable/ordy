// SPDX-License-Identifier: MIT OR Apache-2.0
//! The questions asked of small graphs written out: the witness and its hops, a set a name of which names nothing, the narrowing, the members with how surely, and the words that read nothing (sections 1 to 4 of `docs/spec/questions.md`); a name within a set, and a set empty by its operators, in `named`; the set that one selector names, in `selected`; and one meaning of certain whichever question lists a set, in `certain`.

use std::num::NonZeroU32;

use graph::{Builder, Certainty, Direction, Graph, Head, Kind, Loads, Snapshot};

mod certain;
mod named;
mod narrowing;
mod selected;
mod unresolved;

use super::{
    Chain, Counted, Found, Given, Hop, HopWord, Members, Part, Posed, Question, Read, Sure,
    Unasked, Witness, reached, why,
};

/// Returns the graph of a shop: `shop/cart.py` imports `shop/price.py`
/// surely at import on line 3 and `shop/tax.py` perhaps later on line 5;
/// `shop/price.py` imports the package `httpx` on line 1; and
/// `tests/test_cart.py` imports `shop/cart.py` surely on line 2.
fn shop() -> Snapshot {
    let line = NonZeroU32::new;
    let mut builder = Builder::default();
    for (file, kind) in [
        ("shop/cart.py", Kind::Source),
        ("shop/price.py", Kind::Source),
        ("shop/tax.py", Kind::Source),
        ("tests/test_cart.py", Kind::Test),
    ] {
        builder.file(file, kind);
    }
    let import = "import statement";
    builder.edge(
        "shop/cart.py",
        "shop/price.py",
        Certainty::Certain,
        Loads::AtImport,
        import,
        line(3),
    );
    builder.edge(
        "shop/cart.py",
        "shop/tax.py",
        Certainty::Possible,
        Loads::Later,
        import,
        line(5),
    );
    builder.edge(
        "tests/test_cart.py",
        "shop/cart.py",
        Certainty::Certain,
        Loads::AtImport,
        import,
        line(2),
    );
    builder.external("shop/price.py", "httpx", Loads::AtImport, line(1));
    builder.freeze().unwrap()
}

/// Returns the question asked of `asked`, with `to` where it is given.
fn asking(asked: &str, to: Option<&str>) -> Question {
    Question {
        asked: asked.to_owned(),
        to: to.map(str::to_owned),
        ..Question::default()
    }
}

/// Returns the graph of nothing, against which a question's selectors are read.
fn nothing() -> Snapshot {
    Builder::default().freeze().unwrap()
}

/// Returns what `why` answers of `question` on the shop, read from `home`.
fn asked_why(question: &Question, home: &str) -> Result<Chain, Unasked> {
    let snapshot = shop();
    why(
        &Graph::<Head>::of(&snapshot),
        &Read::of(question, home, &Graph::of(&nothing()))?,
        None,
    )
}

/// Returns what `reach` or `dependents` answers of `question` on the shop, read from the top.
fn asked_reached(question: &Question, direction: Direction) -> Result<Members, Unasked> {
    let snapshot = shop();
    reached(
        &Graph::<Head>::of(&snapshot),
        &Read::of(question, "", &Graph::of(&nothing()))?,
        (direction, Counted::FIRST),
        None,
    )
}

/// The witness of a question is its chain, hop by hop with each hop's line, hop word and mechanism, and the files that its sets name are found.
///
/// Scenario: on the shop, `why tests/test_cart.py --to ext:httpx`, and `why cart.py --to tax.py` from the home `shop`.
///
/// Expected behavior:
/// - the first is certain, its weakest hop word at import, from `tests/test_cart.py` to `ext:httpx` by `shop/cart.py` and `shop/price.py`, each hop on the line that states it;
/// - its sets are `//tests/test_cart.py` and `ext:httpx`, and both are found as one node;
/// - the second, read from `shop`, is the possible hop to `shop/tax.py`, later, on line 5, and its weakest hop word is later.
#[test]
fn the_witness_of_a_question_is_its_chain_hop_by_hop() {
    let hop = |file: &str, line, imports: &str, sure, when| Hop {
        file: file.to_owned(),
        line: Some(line),
        imports: imports.to_owned(),
        sure,
        when,
        mechanism: "import statement".to_owned(),
    };

    let package = asked_why(&asking("tests/test_cart.py", Some("ext:httpx")), "");
    let taxed = asked_why(&asking("cart.py", Some("tax.py")), "shop");

    assert_eq!(
        package,
        Ok(Chain {
            from: "//tests/test_cart.py".to_owned(),
            to: "ext:httpx".to_owned(),
            when: "mentioned".to_owned(),
            avoiding: None,
            witness: Some(Witness {
                sure: Sure::Certain,
                weakest: Some(HopWord::AtImport),
                start: "tests/test_cart.py".to_owned(),
                end: "ext:httpx".to_owned(),
                hops: vec![
                    hop(
                        "tests/test_cart.py",
                        2,
                        "shop/cart.py",
                        Sure::Certain,
                        HopWord::AtImport
                    ),
                    hop(
                        "shop/cart.py",
                        3,
                        "shop/price.py",
                        Sure::Certain,
                        HopWord::AtImport
                    ),
                    hop(
                        "shop/price.py",
                        1,
                        "ext:httpx",
                        Sure::Certain,
                        HopWord::AtImport
                    ),
                ],
            }),
            unresolved: None,
            found: Found {
                asked: Some("//tests/test_cart.py".to_owned()),
                to: Some("ext:httpx".to_owned()),
                given: Given::default(),
            },
        })
    );
    let taxed = taxed.unwrap().witness.unwrap();
    assert_eq!(
        (taxed.sure, taxed.weakest, taxed.hops),
        (
            Sure::Possible,
            Some(HopWord::Later),
            vec![hop(
                "shop/cart.py",
                5,
                "shop/tax.py",
                Sure::Possible,
                HopWord::Later
            )]
        )
    );
}

/// A question with no route answers no witness; one avoided or narrowed away answers none either, and its forms say so.
///
/// Scenario: on the shop, `why shop/tax.py --to shop/cart.py`; `why tests/test_cart.py --to shop/price.py --avoiding shop/cart.py`; `why tests/test_cart.py --to shop/price.py --when at-import --only kind:test`; and `why tests/test_cart.py --to "shop/*.py" --exclude shop/price.py`.
///
/// Expected behavior:
/// - the first has no witness;
/// - the second has none, and its `avoiding` is `//shop/cart.py`;
/// - the third has none, its `to` is `//shop/price.py intersect kind:test` and its `when` `at-import`;
/// - the fourth is the chain to `shop/cart.py`, of one hop, and its `to` is `//shop/*.py except //shop/price.py`.
#[test]
fn a_question_with_no_route_answers_no_witness() {
    let route = |chain: &Chain| chain.witness.as_ref().map(|witness| witness.end.clone());
    let avoided = Question {
        avoiding: Some("shop/cart.py".to_owned()),
        ..asking("tests/test_cart.py", Some("shop/price.py"))
    };
    let only = Question {
        when: Some("at-import".to_owned()),
        only: Some("kind:test".to_owned()),
        ..asking("tests/test_cart.py", Some("shop/price.py"))
    };
    let excluded = Question {
        exclude: Some("shop/price.py".to_owned()),
        ..asking("tests/test_cart.py", Some("\"shop/*.py\""))
    };

    let none = asked_why(&asking("shop/tax.py", Some("shop/cart.py")), "").unwrap();
    let avoided = asked_why(&avoided, "").unwrap();
    let only = asked_why(&only, "").unwrap();
    let excluded = asked_why(&excluded, "").unwrap();

    assert_eq!(route(&none), None);
    assert_eq!(
        (route(&avoided), avoided.avoiding.as_deref()),
        (None, Some("//shop/cart.py"))
    );
    assert_eq!(
        (route(&only), only.to.as_str(), only.when.as_str()),
        (None, "//shop/price.py intersect kind:test", "at-import")
    );
    assert_eq!(route(&excluded), Some("shop/cart.py".to_owned()));
    assert_eq!(excluded.witness.map(|witness| witness.hops.len()), Some(1));
    assert_eq!(excluded.to, "//shop/*.py except //shop/price.py");
}

/// A set that is one name that names nothing is refused, by its part, offering the set of each nearest file where it is one path.
///
/// Scenario: on the shop, `why shop/cart.py --to shop/prise.py`; `reach shop/kart.py`; and `why "nothing/*.py" --to shop/cart.py`.
///
/// Expected behavior:
/// - the first is refused for its second set, `//shop/prise.py`, offering `//shop/price.py`, `//shop/cart.py` and `//shop/tax.py`;
/// - the second for its set, offering `//shop/cart.py` first;
/// - the third for its first set, a glob, offering none.
#[test]
fn a_set_that_names_nothing_is_refused_with_the_nearest_files() {
    let to = asked_why(&asking("shop/cart.py", Some("shop/prise.py")), "");
    let asked = asked_reached(&asking("shop/kart.py", None), Direction::Reach);
    let glob = asked_why(&asking("\"nothing/*.py\"", Some("shop/cart.py")), "");

    assert_eq!(
        to,
        Err(Unasked::NamesNothing {
            part: Part::To,
            selector: "//shop/prise.py".to_owned(),
            name: "//shop/prise.py".to_owned(),
            nearest: vec![
                "//shop/price.py".to_owned(),
                "//shop/cart.py".to_owned(),
                "//shop/tax.py".to_owned()
            ],
            posed: Box::new(Posed {
                asked: "//shop/cart.py".to_owned(),
                to: Some("//shop/prise.py".to_owned()),
                given: Given::default(),
            }),
        })
    );
    let first = asked.err().and_then(|unasked| {
        if let Unasked::NamesNothing { part, nearest, .. } = unasked {
            Some((part, nearest.first().cloned()))
        } else {
            None
        }
    });
    assert_eq!(
        first,
        Some((Part::Asked, Some("//shop/cart.py".to_owned())))
    );
    assert_eq!(
        glob,
        Err(Unasked::NamesNothing {
            part: Part::Asked,
            selector: "//nothing/*.py".to_owned(),
            name: "//nothing/*.py".to_owned(),
            nearest: Vec::new(),
            posed: Box::new(Posed {
                asked: "//nothing/*.py".to_owned(),
                to: Some("//shop/cart.py".to_owned()),
                given: Given::default(),
            }),
        })
    );
}

/// A reach and dependents list every member of the possible graph's answer, each with how surely, narrowed, under the selector that names them.
///
/// Scenario: on the shop, `reach shop/cart.py`; `reach shop/cart.py --when at-import --exclude shop/price.py`; and `dependents shop/price.py --only kind:test`.
///
/// Expected behavior:
/// - the first lists `shop/cart.py` and `shop/price.py` certain and `shop/tax.py` possible, and `httpx` certain, under `reach(//shop/cart.py)`, and finds its set as `//shop/cart.py`;
/// - the second lists `shop/cart.py` alone, certain, and `httpx`, under `reach(//shop/cart.py, when=at-import) except //shop/price.py`;
/// - the third lists `tests/test_cart.py` alone, certain, under `dependents(//shop/price.py) intersect kind:test`.
#[test]
fn a_reach_lists_every_member_with_how_surely() {
    let owned = |members: &[(&str, Sure)]| {
        Counted::of(
            members
                .iter()
                .map(|(name, sure)| ((*name).to_owned(), *sure))
                .collect(),
        )
    };
    let narrowed = Question {
        when: Some("at-import".to_owned()),
        exclude: Some("shop/price.py".to_owned()),
        ..asking("shop/cart.py", None)
    };
    let tests = Question {
        only: Some("kind:test".to_owned()),
        ..asking("shop/price.py", None)
    };

    let all = asked_reached(&asking("shop/cart.py", None), Direction::Reach).unwrap();
    let narrowed = asked_reached(&narrowed, Direction::Reach).unwrap();
    let tests = asked_reached(&tests, Direction::Dependents).unwrap();

    assert_eq!(
        all,
        Members {
            selector: "reach(//shop/cart.py)".to_owned(),
            when: "mentioned".to_owned(),
            files: owned(&[
                ("shop/cart.py", Sure::Certain),
                ("shop/price.py", Sure::Certain),
                ("shop/tax.py", Sure::Possible)
            ]),
            packages: owned(&[("httpx", Sure::Certain)]),
            unresolved: None,
            found: Found {
                asked: Some("//shop/cart.py".to_owned()),
                to: None,
                given: Given::default(),
            },
        }
    );
    assert_eq!(
        (
            narrowed.selector.as_str(),
            narrowed.files,
            narrowed.packages
        ),
        (
            "reach(//shop/cart.py, when=at-import) except //shop/price.py",
            owned(&[("shop/cart.py", Sure::Certain)]),
            owned(&[("httpx", Sure::Certain)])
        )
    );
    assert_eq!(
        (tests.selector.as_str(), tests.files),
        (
            "dependents(//shop/price.py) intersect kind:test",
            owned(&[("tests/test_cart.py", Sure::Certain)])
        )
    );
}

/// Words that ask nothing are refused before any graph: a point that is none, a part that writes no selector, and one that names the member in hand.
///
/// Scenario: the questions `reach shop/cart.py --when soon`; `reach "shop/cart.py` with a quote not closed; `why shop/cart.py --to ../x.py`, read from the top; and `reach shop/cart.py --avoiding self` are read.
///
/// Expected behavior:
/// - the first is refused as no point, `soon`;
/// - the second as no selector at its set, at the byte 0;
/// - the third as no selector at its second set, at the byte 0, since it climbs above the top;
/// - the fourth as no selector at its set to avoid, at the byte 0.
#[test]
fn words_that_ask_nothing_are_refused_before_any_graph() {
    let empty = nothing();
    let read = |question: Question| Read::of(&question, "", &Graph::of(&empty)).map(|_| ());
    let part = |refused: Result<(), Unasked>| {
        refused.err().and_then(|unasked| {
            if let Unasked::NoSelector { part, at, .. } = unasked {
                Some((part, at))
            } else {
                None
            }
        })
    };

    let point = read(Question {
        when: Some("soon".to_owned()),
        ..asking("shop/cart.py", None)
    });
    let quoted = read(asking("\"shop/cart.py", None));
    let climbs = read(asking("shop/cart.py", Some("../x.py")));
    let member = read(Question {
        avoiding: Some("self".to_owned()),
        ..asking("shop/cart.py", None)
    });

    assert_eq!(
        point,
        Err(Unasked::NoPoint {
            value: "soon".to_owned()
        })
    );
    assert_eq!(part(quoted), Some((Part::Asked, 0)));
    assert_eq!(part(climbs), Some((Part::To, 0)));
    assert_eq!(part(member), Some((Part::Avoiding, 0)));
}
