// SPDX-License-Identifier: MIT OR Apache-2.0
//! The names of a question's sets: a set that names nothing by its operators alone is answered as empty wherever it is given, and a name within a set that names nothing is refused, the first in the order written, with the set offered again with each nearest name (1.8, 4.5 and 5.5 of `docs/spec/questions.md`).

use graph::{Builder, Direction, Graph, Head, Kind, Snapshot};

use super::narrowing::{nothing_named, paths};
use super::{asked_reached, asked_why, asking, nothing};
use crate::question::{Counted, Members, Part, Question, Read, Unasked, reached};

/// The set that names nothing on the shop by its operators alone: what imports `tests/test_cart.py`, which nothing does.
const NO_IMPORTER: &str = "importers(//tests/test_cart.py)";

/// Returns the canonical form of the set of a refusal as a set one of whose names names nothing.
fn set(unasked: &Unasked) -> Option<&str> {
    match unasked {
        Unasked::NamesNothing { selector, .. } => Some(selector),
        Unasked::Unanswered(_)
        | Unasked::NoPoint { .. }
        | Unasked::NoSelector { .. }
        | Unasked::HoldsUnits { .. }
        | Unasked::HoldsMissing { .. } => None,
    }
}

/// Returns the files and the packages that `members` lists, each by its path or its name.
fn listed(members: &Members) -> (Vec<String>, Vec<String>) {
    let names = |counted: &Counted| {
        counted
            .listed
            .iter()
            .map(|(name, _)| name.clone())
            .collect()
    };
    (names(&members.files), names(&members.packages))
}

/// A set that names nothing by its operators alone, each of its names naming a file, is answered as empty wherever it is given.
///
/// Scenario: on the shop, where nothing imports `tests/test_cart.py`: `dependents tests/test_cart.py --only 'importers(//tests/test_cart.py)'`; `reach 'importers(//tests/test_cart.py)'`; `why tests/test_cart.py --to 'importers(//tests/test_cart.py)'`; `why 'importers(//tests/test_cart.py)' --to shop/cart.py`; `reach shop/cart.py --exclude 'importers(//tests/test_cart.py)'`; and `reach tests/test_cart.py --avoiding 'importers(//tests/test_cart.py)'`.
///
/// Expected behavior:
/// - the set kept keeps nothing: no file and no package, under `dependents(//tests/test_cart.py) intersect importers(//tests/test_cart.py)`;
/// - the set asked of reaches nothing: no file and no package;
/// - `why` to it, and from it, finds no witness;
/// - the set dropped drops nothing: `shop/cart.py`, `shop/price.py` and `shop/tax.py`, and `httpx`;
/// - the set to avoid avoids nothing: the four files of the shop.
#[test]
fn a_set_empty_by_its_operators_alone_is_answered_as_empty_wherever_it_is_given() {
    let kept = asked_reached(
        &Question {
            only: Some(NO_IMPORTER.to_owned()),
            ..asking("tests/test_cart.py", None)
        },
        Direction::Dependents,
    )
    .unwrap();
    let asked = asked_reached(&asking(NO_IMPORTER, None), Direction::Reach).unwrap();
    let to = asked_why(&asking("tests/test_cart.py", Some(NO_IMPORTER)), "").unwrap();
    let from = asked_why(&asking(NO_IMPORTER, Some("shop/cart.py")), "").unwrap();
    let dropped = asked_reached(
        &Question {
            exclude: Some(NO_IMPORTER.to_owned()),
            ..asking("shop/cart.py", None)
        },
        Direction::Reach,
    )
    .unwrap();
    let avoided = asked_reached(
        &Question {
            avoiding: Some(NO_IMPORTER.to_owned()),
            ..asking("tests/test_cart.py", None)
        },
        Direction::Reach,
    )
    .unwrap();

    let none = (Vec::new(), Vec::new());
    assert_eq!(listed(&kept), none);
    assert_eq!((kept.files.total, kept.packages.total), (0, 0));
    assert_eq!(
        kept.selector,
        "dependents(//tests/test_cart.py) intersect importers(//tests/test_cart.py)"
    );
    assert_eq!(listed(&asked), none);
    assert_eq!((to.witness, from.witness), (None, None));
    assert_eq!(
        listed(&dropped),
        (
            ["shop/cart.py", "shop/price.py", "shop/tax.py"]
                .map(str::to_owned)
                .to_vec(),
            vec!["httpx".to_owned()]
        )
    );
    assert_eq!(
        paths(&avoided.files),
        [
            "shop/cart.py",
            "shop/price.py",
            "shop/tax.py",
            "tests/test_cart.py"
        ]
    );
}

/// A kind and missing names are no names: where they name nothing, the set is answered as empty.
///
/// Scenario: a graph of one source file, `app.py`, which writes no missing name: `reach app.py --only kind:test` and `reach app.py --only missing:`.
///
/// Expected behavior:
/// - each is answered, keeping no file and no package.
#[test]
fn a_kind_and_missing_names_are_no_names_and_are_answered() {
    let mut builder = Builder::default();
    builder.file("app.py", Kind::Source);
    let snapshot: Snapshot = builder.freeze().unwrap();
    let empty = nothing();
    let kept = |only: &str| {
        let question = Question {
            only: Some(only.to_owned()),
            ..asking("app.py", None)
        };
        reached(
            &Graph::<Head>::of(&snapshot),
            &Read::of(&question, "", &Graph::of(&empty))?,
            (Direction::Reach, Counted::FIRST),
            None,
        )
        .map(|members| listed(&members))
    };

    assert_eq!(kept("kind:test"), Ok((Vec::new(), Vec::new())));
    assert_eq!(kept("missing:"), Ok((Vec::new(), Vec::new())));
}

/// A name within a set that names nothing is refused for its part, the first such name in the order written, with the set and the name, and the set is offered again with each name nearest to it in its place.
///
/// Scenario: on the shop: `dependents shop/price.py --only 'importers(//shop/prise.py) intersect //shop'`; `reach 'ext:httpz union importers(//shop/cart.py)'`; `reach 'reach(//shop/cart.py, avoiding=//shop/prise.py)'`; `reach 'unit:nowhere union //shop'`; and `reach shop/cart.py --avoiding shop/prise.py --only ext:httpz`.
///
/// Expected behavior:
/// - the first is refused for its set kept, `importers(//shop/prise.py) intersect //shop`, and its name `//shop/prise.py`, offering `importers(//shop/price.py) intersect //shop`, `importers(//shop/cart.py) intersect //shop` and `importers(//shop/tax.py) intersect //shop`;
/// - the second for its package `ext:httpz`, offering `ext:httpx union importers(//shop/cart.py)`;
/// - the third for `//shop/prise.py` within the set that a call avoids, offering `reach(//shop/cart.py, avoiding=//shop/price.py)` first;
/// - the fourth for `unit:nowhere`, a unit of which no unit holds a file, offering none;
/// - the fifth for its set to avoid, before its set kept.
#[test]
fn a_name_within_a_set_that_names_nothing_is_refused_and_the_set_offered_with_each_nearest_name() {
    let reach = |question: Question| asked_reached(&question, Direction::Reach);
    let within = asked_reached(
        &Question {
            only: Some("importers(//shop/prise.py) intersect //shop".to_owned()),
            ..asking("shop/price.py", None)
        },
        Direction::Dependents,
    );
    let package = reach(asking("ext:httpz union importers(//shop/cart.py)", None));
    let avoided = reach(asking(
        "reach(//shop/cart.py, avoiding=//shop/prise.py)",
        None,
    ));
    let unit = reach(asking("unit:nowhere union //shop", None));
    let parts = reach(Question {
        avoiding: Some("shop/prise.py".to_owned()),
        only: Some("ext:httpz".to_owned()),
        ..asking("shop/cart.py", None)
    });

    let first = |named: Option<(Part, String, Vec<String>)>| {
        named.map(|(part, selector, nearest)| (part, selector, nearest.first().cloned()))
    };
    assert_eq!(
        within.as_ref().err().and_then(set),
        Some("importers(//shop/prise.py) intersect //shop")
    );
    assert_eq!(
        nothing_named(within),
        Some((
            Part::Only,
            "//shop/prise.py".to_owned(),
            [
                "importers(//shop/price.py) intersect //shop",
                "importers(//shop/cart.py) intersect //shop",
                "importers(//shop/tax.py) intersect //shop"
            ]
            .map(str::to_owned)
            .to_vec()
        ))
    );
    assert_eq!(
        nothing_named(package),
        Some((
            Part::Asked,
            "ext:httpz".to_owned(),
            vec!["ext:httpx union importers(//shop/cart.py)".to_owned()]
        ))
    );
    assert_eq!(
        first(nothing_named(avoided)),
        Some((
            Part::Asked,
            "//shop/prise.py".to_owned(),
            Some("reach(//shop/cart.py, avoiding=//shop/price.py)".to_owned())
        ))
    );
    assert_eq!(
        nothing_named(unit),
        Some((Part::Asked, "unit:nowhere".to_owned(), Vec::new()))
    );
    assert_eq!(
        nothing_named(parts).map(|(part, selector, _)| (part, selector)),
        Some((Part::Avoiding, "//shop/prise.py".to_owned()))
    );
}

/// The set offered in place of one a name of which names nothing writes the nearest name at every place that writes that name, and no set is offered where another name, of the set or of another part, would still name nothing.
///
/// Scenario: on the shop: `reach 'shop/kart.py union importers(shop/kart.py)'`, which writes `//shop/kart.py` twice; `reach 'shop/kart.py union ext:httpz'` and `reach 'ext:httpz union shop/kart.py'`, each of whose two names names nothing; and `reach shop/kart.py --only ext:httpz`, whose set kept names nothing too.
///
/// Expected behavior:
/// - the first is refused for `//shop/kart.py`, offering `//shop/cart.py union importers(//shop/cart.py)`, `//shop/tax.py union importers(//shop/tax.py)` and `//shop/price.py union importers(//shop/price.py)`;
/// - the second for `//shop/kart.py` and the third for `ext:httpz`, each offering nothing, since each set in its place would still hold the other name;
/// - the fourth for its set, `//shop/kart.py`, offering nothing, since the set kept would refuse each question offered.
#[test]
fn an_offer_replaces_the_name_wherever_it_is_written_and_holds_no_name_that_names_nothing() {
    let reach = |set: &str| nothing_named(asked_reached(&asking(set, None), Direction::Reach));

    let twice = reach("shop/kart.py union importers(shop/kart.py)");
    let path_first = reach("shop/kart.py union ext:httpz");
    let package_first = reach("ext:httpz union shop/kart.py");
    let other_part = nothing_named(asked_reached(
        &Question {
            only: Some("ext:httpz".to_owned()),
            ..asking("shop/kart.py", None)
        },
        Direction::Reach,
    ));

    assert_eq!(
        twice,
        Some((
            Part::Asked,
            "//shop/kart.py".to_owned(),
            [
                "//shop/cart.py union importers(//shop/cart.py)",
                "//shop/tax.py union importers(//shop/tax.py)",
                "//shop/price.py union importers(//shop/price.py)"
            ]
            .map(str::to_owned)
            .to_vec()
        ))
    );
    assert_eq!(
        path_first,
        Some((Part::Asked, "//shop/kart.py".to_owned(), Vec::new()))
    );
    assert_eq!(
        package_first,
        Some((Part::Asked, "ext:httpz".to_owned(), Vec::new()))
    );
    assert_eq!(
        other_part,
        Some((Part::Asked, "//shop/kart.py".to_owned(), Vec::new()))
    );
}

/// An offer writes once each operand that its replacement makes repeat another of its operation, and each set is offered once.
///
/// Scenario: on the shop, where the files nearest to `shop/kart.py` are `shop/cart.py`, `shop/tax.py` and `shop/price.py`, in that order: `reach 'shop/cart.py union shop/kart.py'`; `reach 'importers(shop/cart.py intersect shop/kart.py)'`; `reach 'shop/cart.py except shop/tax.py except shop/kart.py'`; and `reach 'shop/cart.py union shop/tax.py union shop/kart.py'`.
///
/// Expected behavior:
/// - the first offers `//shop/cart.py`, `//shop/cart.py union //shop/tax.py` and `//shop/cart.py union //shop/price.py`;
/// - the second offers `importers(//shop/cart.py)`, `importers(//shop/cart.py intersect //shop/tax.py)` and `importers(//shop/cart.py intersect //shop/price.py)`;
/// - the third offers `//shop/cart.py except //shop/tax.py except //shop/cart.py`, since the first operand of a difference repeats none of the rest, `//shop/cart.py except //shop/tax.py` and `//shop/cart.py except //shop/tax.py except //shop/price.py`;
/// - the fourth offers `//shop/cart.py union //shop/tax.py` once, for its first two nearest names, and then `//shop/cart.py union //shop/tax.py union //shop/price.py`.
#[test]
fn an_offer_writes_once_an_operand_that_repeats_another_and_each_set_once() {
    let offered = |set: &str| {
        nothing_named(asked_reached(&asking(set, None), Direction::Reach))
            .map(|(_, _, nearest)| nearest)
    };
    let sets = |sets: &[&str]| Some(sets.iter().map(|set| (*set).to_owned()).collect());

    assert_eq!(
        offered("shop/cart.py union shop/kart.py"),
        sets(&[
            "//shop/cart.py",
            "//shop/cart.py union //shop/tax.py",
            "//shop/cart.py union //shop/price.py"
        ])
    );
    assert_eq!(
        offered("importers(shop/cart.py intersect shop/kart.py)"),
        sets(&[
            "importers(//shop/cart.py)",
            "importers(//shop/cart.py intersect //shop/tax.py)",
            "importers(//shop/cart.py intersect //shop/price.py)"
        ])
    );
    assert_eq!(
        offered("shop/cart.py except shop/tax.py except shop/kart.py"),
        sets(&[
            "//shop/cart.py except //shop/tax.py except //shop/cart.py",
            "//shop/cart.py except //shop/tax.py",
            "//shop/cart.py except //shop/tax.py except //shop/price.py"
        ])
    );
    assert_eq!(
        offered("shop/cart.py union shop/tax.py union shop/kart.py"),
        sets(&[
            "//shop/cart.py union //shop/tax.py",
            "//shop/cart.py union //shop/tax.py union //shop/price.py"
        ])
    );
}

/// An offer counts the operands of a grouped `union` or `intersect` within one of the same operator as its own, and keeps the point of a walk.
///
/// Scenario: on the shop, where the files nearest to `shop/kart.py` are `shop/cart.py`, `shop/tax.py` and `shop/price.py`, in that order: `reach '(shop/cart.py union shop/tax.py) union (shop/kart.py union shop/tax.py)'`; `reach '(shop/cart.py intersect shop/tax.py) intersect (shop/kart.py intersect shop/tax.py)'`; and `reach 'reach(shop/cart.py union shop/kart.py, when=at-import)'`.
///
/// Expected behavior:
/// - the first offers `//shop/cart.py union //shop/tax.py`, once for its first two nearest names, and `//shop/cart.py union //shop/tax.py union //shop/price.py`;
/// - the second offers `//shop/cart.py intersect //shop/tax.py`, once, and `//shop/cart.py intersect //shop/tax.py intersect //shop/price.py`;
/// - the third offers `reach(//shop/cart.py, when=at-import)`, `reach(//shop/cart.py union //shop/tax.py, when=at-import)` and `reach(//shop/cart.py union //shop/price.py, when=at-import)`.
#[test]
fn an_offer_counts_a_group_of_the_same_operator_and_keeps_a_walk_s_point() {
    let offered = |set: &str| {
        nothing_named(asked_reached(&asking(set, None), Direction::Reach))
            .map(|(_, _, nearest)| nearest)
    };
    let sets = |sets: &[&str]| Some(sets.iter().map(|set| (*set).to_owned()).collect());

    assert_eq!(
        offered("(shop/cart.py union shop/tax.py) union (shop/kart.py union shop/tax.py)"),
        sets(&[
            "//shop/cart.py union //shop/tax.py",
            "//shop/cart.py union //shop/tax.py union //shop/price.py"
        ])
    );
    assert_eq!(
        offered(
            "(shop/cart.py intersect shop/tax.py) intersect (shop/kart.py intersect shop/tax.py)"
        ),
        sets(&[
            "//shop/cart.py intersect //shop/tax.py",
            "//shop/cart.py intersect //shop/tax.py intersect //shop/price.py"
        ])
    );
    assert_eq!(
        offered("reach(shop/cart.py union shop/kart.py, when=at-import)"),
        sets(&[
            "reach(//shop/cart.py, when=at-import)",
            "reach(//shop/cart.py union //shop/tax.py, when=at-import)",
            "reach(//shop/cart.py union //shop/price.py, when=at-import)"
        ])
    );
}

/// A file nearest to a name that names nothing whose path holds a double quote, which no selector writes, is not offered.
///
/// Scenario: a graph of `a"b.py` and `ab.py`, each one step from `a_b.py`: `reach a_b.py`.
///
/// Expected behavior:
/// - it is refused for its set, `//a_b.py`, offering `//ab.py` alone.
#[test]
fn a_nearest_file_whose_path_holds_a_double_quote_is_not_offered() {
    let mut builder = Builder::default();
    builder.file("a\"b.py", Kind::Source);
    builder.file("ab.py", Kind::Source);
    let snapshot: Snapshot = builder.freeze().unwrap();
    let empty = nothing();

    let asked: Result<Members, Unasked> = Read::of(&asking("a_b.py", None), "", &Graph::of(&empty))
        .and_then(|read| {
            reached(
                &Graph::<Head>::of(&snapshot),
                &read,
                (Direction::Reach, Counted::FIRST),
                None,
            )
        });

    assert_eq!(
        nothing_named(asked),
        Some((
            Part::Asked,
            "//a_b.py".to_owned(),
            vec!["//ab.py".to_owned()]
        ))
    );
}

/// A path that is a dotted name for which the lookup gives files is offered as the paths that it stands for alone: a module by its file's path, a package by its folder (5.5 of `docs/spec/questions.md`).
///
/// Scenario: a graph of `shop/__init__.py`, `shop/order.py`, `shop/orders.py` and `shop/cart/__init__.py`, each given by its dotted name: `reach shop.orders`; `reach shop.cart`; and `reach shop.kart`, for which the lookup gives nothing.
///
/// Expected behavior:
/// - the first is refused for its set, `//shop.orders`, offering `//shop/orders.py` alone, and not `//shop/order.py`, which is as near to it by its path;
/// - the second offers `//shop/cart` alone;
/// - the third offers three files, by the measure on their paths.
#[test]
fn a_dotted_name_of_a_module_is_offered_as_its_path_and_a_package_as_its_folder() {
    let mut builder = Builder::default();
    for (path, name) in [
        ("shop/__init__.py", "shop"),
        ("shop/order.py", "shop.order"),
        ("shop/orders.py", "shop.orders"),
        ("shop/cart/__init__.py", "shop.cart"),
    ] {
        builder.file(path, Kind::Source);
        builder.module(path, name);
    }
    let snapshot: Snapshot = builder.freeze().unwrap();
    let empty = nothing();
    let offered = |asked: &str| {
        let read = Read::of(&asking(asked, None), "", &Graph::of(&empty));
        let graph = Graph::<Head>::of(&snapshot);
        let refused =
            read.and_then(|read| reached(&graph, &read, (Direction::Reach, Counted::FIRST), None));
        nothing_named(refused).map(|(_, name, nearest)| (name, nearest))
    };

    let (module, package, other) = (
        offered("shop.orders"),
        offered("shop.cart"),
        offered("shop.kart"),
    );

    let one = |name: &str, path: &str| Some((name.to_owned(), vec![path.to_owned()]));
    assert_eq!(module, one("//shop.orders", "//shop/orders.py"));
    assert_eq!(package, one("//shop.cart", "//shop/cart"));
    assert_eq!(other.map(|(_, nearest)| nearest.len()), Some(3));
}
