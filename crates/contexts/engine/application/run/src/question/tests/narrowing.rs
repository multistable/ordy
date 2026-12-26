// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sets that narrow a question, and the calls within a set: a set to avoid, a set kept or dropped that names nothing is refused as a set asked of is, one taken away is read on the certain graph, a call with no point of its own follows every edge whatever the question's point, and a long answer names its listed members alone.

use std::num::NonZeroU32;

use graph::{
    Builder, Certainty, Direction, Followed, Graph, Head, Kind, Loads, Point, Selector, Snapshot,
};

use super::{asked_reached, asked_why, asking, nothing, shop};
use crate::question::read::strict;
use crate::question::{Counted, Part, Question, Read, Sure, Unasked, reached};

/// Returns the part, the canonical form of the name that names nothing and
/// the sets offered of a refusal as a set one of whose names names nothing;
/// nothing for any other outcome.
pub(super) fn nothing_named<T>(asked: Result<T, Unasked>) -> Option<(Part, String, Vec<String>)> {
    match asked {
        Err(Unasked::NamesNothing {
            part,
            name,
            nearest,
            ..
        }) => Some((part, name, nearest)),
        Ok(_) | Err(_) => None,
    }
}

/// Returns the paths of the files that `text`, a selector written out,
/// names on the shop, read as a question reads a set it keeps.
fn written_out(text: &str) -> Vec<String> {
    let snapshot = shop();
    let graph = Graph::<Head>::of(&snapshot);
    let every = Followed::up_to(Point::Mentioned);
    let set = Selector::read(text, "")
        .unwrap()
        .set(&graph, strict(&every), None)
        .unwrap();
    set.files(&graph)
        .filter_map(|file| graph.path(file))
        .map(str::to_owned)
        .collect()
}

/// Returns the paths that `listed` names.
pub(super) fn paths(listed: &Counted) -> Vec<String> {
    listed.listed.iter().map(|(path, _)| path.clone()).collect()
}

/// A set to avoid, a set kept and a set dropped that name nothing are refused by their parts, with the nearest files or packages, as a set asked of is.
///
/// Scenario: on the shop, `reach shop/cart.py --avoiding shop/prise.py`; `reach shop/cart.py --only ext:httpz`; `why shop/cart.py --to shop/tax.py --exclude shop/cart.pyc`; `why shop/cart.py --to ext:httpz`; and `reach shop/cart.py --exclude kind:test`.
///
/// Expected behavior:
/// - the first is refused for its set to avoid, `//shop/prise.py`, offering `//shop/price.py` first;
/// - the second for its set kept, `ext:httpz`, offering `ext:httpx`, the one package of the graph;
/// - the third for its set dropped, `//shop/cart.pyc`, offering `//shop/cart.py` first;
/// - the fourth for its second set, offering `ext:httpx`;
/// - the fifth, whose set dropped names `tests/test_cart.py`, is answered.
#[test]
fn a_set_that_narrows_and_names_nothing_is_refused_with_the_nearest_names() {
    let reach_with = |part: fn(&mut Question, String), text: &str| {
        let mut question = asking("shop/cart.py", None);
        part(&mut question, text.to_owned());
        asked_reached(&question, Direction::Reach)
    };
    let avoiding = reach_with(
        |question, text| question.avoiding = Some(text),
        "shop/prise.py",
    );
    let only = reach_with(|question, text| question.only = Some(text), "ext:httpz");
    let exclude = asked_why(
        &Question {
            exclude: Some("shop/cart.pyc".to_owned()),
            ..asking("shop/cart.py", Some("shop/tax.py"))
        },
        "",
    );
    let to = asked_why(&asking("shop/cart.py", Some("ext:httpz")), "");
    let tests = reach_with(|question, text| question.exclude = Some(text), "kind:test");

    let first = |named: Option<(Part, String, Vec<String>)>| {
        named.map(|(part, selector, nearest)| (part, selector, nearest.first().cloned()))
    };
    assert_eq!(
        first(nothing_named(avoiding)),
        Some((
            Part::Avoiding,
            "//shop/prise.py".to_owned(),
            Some("//shop/price.py".to_owned())
        ))
    );
    assert_eq!(
        nothing_named(only),
        Some((
            Part::Only,
            "ext:httpz".to_owned(),
            vec!["ext:httpx".to_owned()]
        ))
    );
    assert_eq!(
        first(nothing_named(exclude)),
        Some((
            Part::Exclude,
            "//shop/cart.pyc".to_owned(),
            Some("//shop/cart.py".to_owned())
        ))
    );
    assert_eq!(
        nothing_named(to),
        Some((
            Part::To,
            "ext:httpz".to_owned(),
            vec!["ext:httpx".to_owned()]
        ))
    );
    assert!(tests.is_ok(), "{tests:?}");
}

/// A set to avoid or to drop is read on the certain graph, as a set taken away is, and one that holds nothing there avoids or drops nothing.
///
/// Scenario: on the shop, where `shop/cart.py` imports `shop/price.py` surely and `shop/tax.py` perhaps: `reach tests/test_cart.py` asked with `--avoiding`, and again with `--exclude`, each `imports(//shop/cart.py) except //shop/price.py`, which names `shop/tax.py` on the possible graph and nothing on the certain one; and `reach tests/test_cart.py --avoiding 'imports(//shop/tax.py)'`, which names nothing on either, each of its names naming a file.
///
/// Expected behavior:
/// - the first is answered, avoiding nothing, its files the four of the shop;
/// - the second is answered, dropping nothing, its files the four of the shop;
/// - the third is answered, avoiding nothing, its files the four of the shop.
#[test]
fn a_set_taken_away_that_holds_nothing_on_the_certain_graph_takes_nothing_away() {
    let set = "imports(//shop/cart.py) except //shop/price.py";
    let avoiding = asked_reached(
        &Question {
            avoiding: Some(set.to_owned()),
            ..asking("tests/test_cart.py", None)
        },
        Direction::Reach,
    );
    let exclude = asked_reached(
        &Question {
            exclude: Some(set.to_owned()),
            ..asking("tests/test_cart.py", None)
        },
        Direction::Reach,
    );
    let nowhere = asked_reached(
        &Question {
            avoiding: Some("imports(//shop/tax.py)".to_owned()),
            ..asking("tests/test_cart.py", None)
        },
        Direction::Reach,
    );

    let every = [
        "shop/cart.py",
        "shop/price.py",
        "shop/tax.py",
        "tests/test_cart.py",
    ]
    .map(str::to_owned)
    .to_vec();
    assert_eq!(
        avoiding.map(|members| paths(&members.files)),
        Ok(every.clone())
    );
    assert_eq!(
        exclude.map(|members| paths(&members.files)),
        Ok(every.clone())
    );
    assert_eq!(nowhere.map(|members| paths(&members.files)), Ok(every));
}

/// An `ext:` name below the one that the graph keeps of an imported package names nothing, and is refused with the graph's nearest package.
///
/// Scenario: on the shop, whose graph keeps `httpx`, the import root, of `shop/price.py`'s import: `why shop/cart.py --to ext:httpx.client` and `why shop/cart.py --to ext:httpx`.
///
/// Expected behavior:
/// - the first is refused for its second set, `ext:httpx.client`, offering `ext:httpx`;
/// - the second is answered.
#[test]
fn an_external_name_below_the_one_that_the_graph_keeps_names_nothing() {
    let below = asked_why(&asking("shop/cart.py", Some("ext:httpx.client")), "");
    let root = asked_why(&asking("shop/cart.py", Some("ext:httpx")), "");

    assert_eq!(
        nothing_named(below),
        Some((
            Part::To,
            "ext:httpx.client".to_owned(),
            vec!["ext:httpx".to_owned()]
        ))
    );
    assert!(root.is_ok(), "{root:?}");
}

/// A call within a set that gives no point of its own follows every edge, whatever point the question asks up to, so that a set given to a question names what it names written out.
///
/// Scenario: on the shop, where `shop/cart.py` imports `shop/tax.py` perhaps and later alone: `reach 'reach(//shop/cart.py)' --when at-import`; `reach shop/cart.py --when at-import --only 'dependents(//shop/tax.py)'`; and `why tests/test_cart.py --to 'dependents(//shop/tax.py)' --when at-import`.
///
/// Expected behavior:
/// - the first lists the files that `reach(reach(//shop/cart.py), when=at-import)` names written out: `shop/cart.py`, `shop/price.py` and `shop/tax.py`;
/// - the second lists those that `reach(//shop/cart.py, when=at-import) intersect dependents(//shop/tax.py)` names: `shop/cart.py`;
/// - the third finds a witness of no hop at `tests/test_cart.py`, which `dependents(//shop/tax.py)` names written out.
#[test]
fn a_call_within_a_set_follows_every_edge_whatever_the_question_s_point() {
    let at_import = |question: Question| Question {
        when: Some("at-import".to_owned()),
        ..question
    };
    let inner = asked_reached(
        &at_import(asking("reach(//shop/cart.py)", None)),
        Direction::Reach,
    )
    .unwrap();
    let kept = asked_reached(
        &at_import(Question {
            only: Some("dependents(//shop/tax.py)".to_owned()),
            ..asking("shop/cart.py", None)
        }),
        Direction::Reach,
    )
    .unwrap();
    let chain = asked_why(
        &at_import(asking(
            "tests/test_cart.py",
            Some("dependents(//shop/tax.py)"),
        )),
        "",
    )
    .unwrap();

    assert_eq!(
        paths(&inner.files),
        written_out("reach(reach(//shop/cart.py), when=at-import)")
    );
    assert_eq!(
        paths(&inner.files),
        ["shop/cart.py", "shop/price.py", "shop/tax.py"]
    );
    assert_eq!(
        paths(&kept.files),
        written_out("reach(//shop/cart.py, when=at-import) intersect dependents(//shop/tax.py)")
    );
    assert_eq!(paths(&kept.files), ["shop/cart.py"]);
    let end = chain
        .witness
        .map(|witness| (witness.end, witness.hops.len()));
    assert_eq!(end, Some(("tests/test_cart.py".to_owned(), 0)));
    assert!(written_out("dependents(//shop/tax.py)").contains(&"tests/test_cart.py".to_owned()));
}

/// A long answer counts every member and names the first 100 alone.
///
/// Scenario: `app.py` imports 150 files, `m000.py` to `m149.py`, each surely at import; `reach app.py` is asked.
///
/// Expected behavior:
/// - the files total 151, all certain;
/// - 100 are named, the first `app.py` and the last `m098.py`.
#[test]
fn a_long_answer_counts_every_member_and_names_the_first_alone() {
    let mut builder = Builder::default();
    builder.file("app.py", Kind::Source);
    for at in 0..150 {
        let file = format!("m{at:03}.py");
        builder.file(&file, Kind::Source);
        builder.edge(
            "app.py",
            &file,
            Certainty::Certain,
            Loads::AtImport,
            "import statement",
            NonZeroU32::new(1),
        );
    }
    let snapshot: Snapshot = builder.freeze().unwrap();
    let empty = nothing();

    let members = reached(
        &Graph::<Head>::of(&snapshot),
        &Read::of(&asking("app.py", None), "", &Graph::of(&empty)).unwrap(),
        (Direction::Reach, Counted::FIRST),
        None,
    )
    .unwrap();

    assert_eq!((members.files.total, members.files.certain), (151, 151));
    assert_eq!(members.files.listed.len(), 100);
    assert_eq!(
        (members.files.listed.first(), members.files.listed.last()),
        (
            Some(&("app.py".to_owned(), Sure::Certain)),
            Some(&("m098.py".to_owned(), Sure::Certain))
        )
    );
}
