// SPDX-License-Identifier: MIT OR Apache-2.0
//! The set that one selector names, asked by itself: each member with how surely, a name that names nothing, and a set that no list answers.

use graph::{Graph, Head};

use super::super::{listable, selected};
use super::{Counted, Found, Members, Part, Posed, Read, Sure, Unasked, asking, nothing, shop};

/// Returns what `select` answers of `selector` on the shop, read from the top.
fn asked_select(selector: &str) -> Result<Members, Unasked> {
    let snapshot = shop();
    selected(
        &Graph::<Head>::of(&snapshot),
        &Read::of(&asking(selector, None), "", &Graph::of(&nothing()))?,
        Counted::EVERY,
    )
}

/// Returns each file, then each package, that `members` lists, with how surely.
fn surely(members: Members) -> Vec<(String, Sure)> {
    [members.files.listed, members.packages.listed].concat()
}

/// A selector asked by itself names every member of its strict reading, each certain where its lenient reading names it too.
///
/// Scenario: on the shop, where `shop/cart.py` imports `shop/tax.py` perhaps and `shop/price.py` surely, which imports `httpx`: the reach of `shop/cart.py`; the folder `shop` less that reach; and the folder `shop` alone, an external package beside it.
///
/// Expected behavior:
/// - the first names `shop/cart.py`, `shop/price.py` and `httpx` certainly and `shop/tax.py` possibly, each followed up to `mentioned`;
/// - the second names `shop/tax.py` alone, possibly, since the edge to it may not be there;
/// - the third names the folder's three files and the package, each certain.
#[test]
fn a_selector_asked_by_itself_names_each_member_with_how_surely() {
    let reach = asked_select("reach(shop/cart.py)").unwrap();
    let left = asked_select("shop except reach(shop/cart.py)").unwrap();
    let folder = asked_select("shop union ext:httpx").unwrap();
    let member = |name: &str, sure| (name.to_owned(), sure);

    assert_eq!(
        (reach.selector.as_str(), reach.when.as_str()),
        ("reach(//shop/cart.py)", "mentioned")
    );
    assert_eq!(
        (reach.files.total, reach.files.certain),
        (3, 2),
        "the files are counted with the certain ones"
    );
    assert_eq!(
        surely(reach),
        [
            member("shop/cart.py", Sure::Certain),
            member("shop/price.py", Sure::Certain),
            member("shop/tax.py", Sure::Possible),
            member("httpx", Sure::Certain),
        ]
    );
    assert_eq!(surely(left), [member("shop/tax.py", Sure::Possible)]);
    assert_eq!(
        surely(folder),
        [
            member("shop/cart.py", Sure::Certain),
            member("shop/price.py", Sure::Certain),
            member("shop/tax.py", Sure::Certain),
            member("httpx", Sure::Certain),
        ]
    );
}

/// A selector asked by itself is refused where a name of it names nothing, and says the one file that it names.
///
/// Scenario: on the shop, `shop/crat.py` is selected; then `shop/cart.py`.
///
/// Expected behavior:
/// - the first is refused as a set asked of that names nothing, `//shop/cart.py` offered first in its place;
/// - the second is found as `//shop/cart.py`.
#[test]
fn a_selector_one_of_whose_names_names_nothing_is_refused_with_the_nearest() {
    let refused = asked_select("shop/crat.py").unwrap_err();
    let one = asked_select("shop/cart.py").unwrap();

    let Unasked::NamesNothing {
        part,
        name,
        nearest,
        posed,
        ..
    } = refused
    else {
        panic!("the name names nothing: {refused:?}");
    };
    assert_eq!((part, name.as_str()), (Part::Asked, "//shop/crat.py"));
    assert_eq!(nearest.first().map(String::as_str), Some("//shop/cart.py"));
    assert_eq!(
        *posed,
        Posed {
            asked: "//shop/crat.py".to_owned(),
            ..Posed::default()
        }
    );
    assert_eq!(
        one.found,
        Found {
            asked: Some("//shop/cart.py".to_owned()),
            ..Found::default()
        }
    );
}

/// Returns whether a list answers the set that `selector` writes, read from the top.
fn asked_listable(selector: &str) -> Result<(), Unasked> {
    listable(&Read::of(
        &asking(selector, None),
        "",
        &Graph::of(&nothing()),
    )?)
}

/// A selector that holds a unit, or missing names, anywhere in its text is no set that a list answers, judged on the text alone, units first.
///
/// Scenario: the texts `units(shop/cart.py)`, `unit:shop`, `files(units(shop/cart.py))`, `files(unit:shop)`, `shop union units(shop/cart.py)` and `reach(shop, avoiding=unit:shop)`; `missing:`, `shop union missing:pkg` and `reach(missing:pkg)`; `units(missing:)`; and `shop except reach(shop/cart.py)` are read and judged.
///
/// Expected behavior:
/// - the first six hold units, each refused with its canonical form, those whose whole names a set of files among them;
/// - the next three hold missing names, the last inside a call;
/// - `units(missing:)`, which holds both, is refused for its units;
/// - the last, which holds neither, is listed.
#[test]
fn a_selector_that_holds_units_or_missing_names_is_no_set_that_a_list_answers() {
    let units = |selector: &str| {
        Err(Unasked::HoldsUnits {
            selector: selector.to_owned(),
        })
    };
    let missing = |selector: &str| {
        Err(Unasked::HoldsMissing {
            selector: selector.to_owned(),
        })
    };

    assert_eq!(
        [
            "units(shop/cart.py)",
            "unit:shop",
            "files(units(shop/cart.py))",
            "files(unit:shop)",
            "shop union units(shop/cart.py)",
            "reach(shop, avoiding=unit:shop)",
        ]
        .map(asked_listable),
        [
            "units(//shop/cart.py)",
            "unit:shop",
            "files(units(//shop/cart.py))",
            "files(unit:shop)",
            "//shop union units(//shop/cart.py)",
            "reach(//shop, avoiding=unit:shop)",
        ]
        .map(units)
    );
    assert_eq!(
        ["missing:", "shop union missing:pkg", "reach(missing:pkg)"].map(asked_listable),
        ["missing:", "//shop union missing:pkg", "reach(missing:pkg)"].map(missing)
    );
    assert_eq!(asked_listable("units(missing:)"), units("units(missing:)"));
    assert_eq!(asked_listable("shop except reach(shop/cart.py)"), Ok(()));
}
