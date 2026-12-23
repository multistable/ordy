// SPDX-License-Identifier: MIT OR Apache-2.0
//! The positions of a selector, each with the sign of its place, whether it names the member in hand, whether it holds units, the selector with one atom replaced, and the selector with each operand that repeats another dropped (4.4 of `docs/spec/rules.md`, 4.3 of `docs/spec/selector.md`, 5.5 of `docs/spec/questions.md`).

use crate::{Kind, Position, Selector, Sign};

/// The selector's own sign.
const SAME: Sign = Sign::Same;
/// The other sign.
const OTHER: Sign = Sign::Other;

/// Returns the selector that `text` writes from the top.
fn read(text: &str) -> Selector {
    Selector::read(text, "").unwrap()
}

/// A selector's positions are its atoms, its member in hand and its walks, in the order written, each with whether its place has the other sign.
///
/// Scenario: selectors are read that join atoms of each sort by a union and a difference, nest a difference in the second part of one, chain two differences, walk with a set to avoid, and take the units of the member's files.
///
/// Expected behavior:
/// - the first part of a difference keeps the sign, and each later part has the other sign;
/// - a difference within the second part of one gives back the sign;
/// - a walk stands at its call's place with its set, and the set that it avoids has the other sign;
/// - `units` and `files` add no position, and `self` and `siblings(self)` are positions.
#[test]
fn a_selector_s_positions_are_written_in_order_each_with_the_sign_of_its_place() {
    let joined = read("(//a union kind:test) except (ext:requests union unit:x)");
    let nested = read("//a except (//b except //c)");
    let chained = read("//a except //b except //c");
    let walked = read("reach(//a, avoiding=//b) except importers(//c)");
    let member = read("units(files(self)) intersect siblings(self)");

    assert_eq!(
        joined.positions(),
        [
            (Position::Path("a"), SAME),
            (Position::Kind(Kind::Test), SAME),
            (Position::External("requests"), OTHER),
            (Position::Unit("x"), OTHER),
        ]
    );
    assert_eq!(
        nested.positions(),
        [
            (Position::Path("a"), SAME),
            (Position::Path("b"), OTHER),
            (Position::Path("c"), SAME)
        ]
    );
    assert_eq!(
        chained.positions(),
        [
            (Position::Path("a"), SAME),
            (Position::Path("b"), OTHER),
            (Position::Path("c"), OTHER)
        ]
    );
    assert_eq!(
        walked.positions(),
        [
            (Position::Walk, SAME),
            (Position::Path("a"), SAME),
            (Position::Path("b"), OTHER),
            (Position::Walk, OTHER),
            (Position::Path("c"), OTHER),
        ]
    );
    assert_eq!(
        member.positions(),
        [(Position::Member, SAME), (Position::Siblings, SAME)]
    );
}

/// A selector names a member where it holds `self` or `siblings(self)` at any depth, and an atom's selector is the atom alone.
///
/// Scenario: selectors with `self` or `siblings(self)` inside a walk or a difference, and one with neither, are asked whether they name a member; each position of a selector of every atom, with the member and a walk, is asked for its selector.
///
/// Expected behavior:
/// - the selectors holding `self` or `siblings(self)` name a member, and the one with neither names none;
/// - a path, a unit, an external package and a kind each give the selector of that atom alone, written as it is;
/// - the member, its siblings and a walk give none.
#[test]
fn a_selector_names_a_member_where_it_holds_one_and_an_atom_is_its_own_selector() {
    let atoms = read("reach(//a) union unit:x union ext:requests union kind:test union self");
    let siblings = read("//a except siblings(self)");

    let alone: Vec<Option<String>> = atoms
        .positions()
        .iter()
        .chain(siblings.positions().iter())
        .map(|(position, _)| position.selector().map(|selector| selector.to_string()))
        .collect();

    assert!(atoms.names_a_member() && siblings.names_a_member());
    assert!(!read("reach(//a) union kind:source").names_a_member());
    assert_eq!(
        alone,
        [
            None,
            Some("//a".to_owned()),
            Some("unit:x".to_owned()),
            Some("ext:requests".to_owned()),
            Some("kind:test".to_owned()),
            None,
            Some("//a".to_owned()),
            None,
        ]
    );
}

/// A selector holds units where it holds a unit or the units of a set anywhere in its text, whatever set the whole names.
///
/// Scenario: a unit alone, the units of a file, the files of a unit, a union of a path and a unit, a reach of the files of the units of a file, and a reach that avoids a unit are asked whether they hold units, and so are a path, a reach of a path less a kind, and missing names.
///
/// Expected behavior:
/// - each of the first six holds units, though the last four name sets of files;
/// - none of the last three does.
#[test]
fn a_selector_holds_units_where_its_text_holds_one_at_any_depth() {
    let holding = [
        "unit:shop",
        "units(//a.py)",
        "files(unit:shop)",
        "//a.py union unit:shop",
        "reach(files(units(//a.py)))",
        "reach(//a.py, avoiding=unit:shop)",
    ];
    let free = ["//a.py", "reach(//a.py) except kind:test", "missing:"];

    assert_eq!(holding.map(|text| read(text).holds_units()), [true; 6]);
    assert_eq!(free.map(|text| read(text).holds_units()), [false; 3]);
}

/// A selector with one atom replaced keeps every other part as it was, wherever the atom stands, and is none where the position is no atom's or what replaces it is no atom.
///
/// Scenario: in `reach(//a, avoiding=//b) except importers(units(//c)) except self`, whose positions are a walk, `//a`, `//b`, a walk, `//c` and the member, the atoms at 1, 2 and 4 are replaced by a path or a package; then a walk's position, the member's, a position past the last and an atom's position given a walk to put in its place are asked.
///
/// Expected behavior:
/// - replacing 1 by `//x` gives `reach(//x, avoiding=//b) except importers(units(//c)) except self`;
/// - replacing 2, inside the set to avoid, by `ext:y` gives `reach(//a, avoiding=ext:y) except importers(units(//c)) except self`;
/// - replacing 4, inside `units` inside `importers`, by `//x` gives `reach(//a, avoiding=//b) except importers(units(//x)) except self`;
/// - replacing 0, a walk, 5, the member, or 6, past the last, gives none, and so does replacing 1 by a walk.
#[test]
fn a_selector_with_one_atom_replaced_keeps_the_rest_as_it_was() {
    let selector = read("reach(//a, avoiding=//b) except importers(units(//c)) except self");

    assert_eq!(
        selector.replaced(1, Position::Path("x")),
        Some(read(
            "reach(//x, avoiding=//b) except importers(units(//c)) except self"
        ))
    );
    assert_eq!(
        selector.replaced(2, Position::External("y")),
        Some(read(
            "reach(//a, avoiding=ext:y) except importers(units(//c)) except self"
        ))
    );
    assert_eq!(
        selector.replaced(4, Position::Path("x")),
        Some(read(
            "reach(//a, avoiding=//b) except importers(units(//x)) except self"
        ))
    );
    for at in [0, 5, 6] {
        assert_eq!(selector.replaced(at, Position::Path("x")), None, "{at}");
    }
    assert_eq!(selector.replaced(1, Position::Walk), None);
}

/// A selector collapsed writes once each operand that repeats another of its operation, at any depth, and names the same set: of `union` and `intersect` any, of `except` one after the first, never the first.
///
/// Scenario: `//a union //b union //a`; `//a intersect //a`; `//a except //b except //b` and `//a except //a`; a union of a reach whose set and set to avoid each repeat an operand and the importers of the units of a union that does; `((//a union //b) intersect (//a union //b)) union //c`, whose first operand is left a union; and `//a union (//a intersect //b)`, whose operands differ, are each collapsed.
///
/// Expected behavior:
/// - the first gives `//a union //b`, and the second `//a`;
/// - the third gives `//a except //b`, and the fourth stays `//a except //a`;
/// - the fifth gives `reach(//a, avoiding=//b) union importers(units(//c))`;
/// - the sixth gives the selector that `//a union //b union //c` reads as;
/// - the last stays as it was.
#[test]
fn a_selector_collapsed_writes_once_each_operand_that_repeats_another() {
    let collapsed = |text: &str| read(text).collapsed();

    assert_eq!(collapsed("//a union //b union //a"), read("//a union //b"));
    assert_eq!(collapsed("//a intersect //a"), read("//a"));
    assert_eq!(
        collapsed("//a except //b except //b"),
        read("//a except //b")
    );
    assert_eq!(collapsed("//a except //a"), read("//a except //a"));
    assert_eq!(
        collapsed(
            "reach(//a union //a, avoiding=//b intersect //b) union importers(units(//c union //c))"
        ),
        read("reach(//a, avoiding=//b) union importers(units(//c))")
    );
    assert_eq!(
        collapsed("((//a union //b) intersect (//a union //b)) union //c"),
        read("//a union //b union //c")
    );
    assert_eq!(
        collapsed("//a union (//a intersect //b)"),
        read("//a union (//a intersect //b)")
    );
}

/// A selector collapsed counts the operands of a grouped `union` or `intersect` within one of the same operator as its own, keeps a repeat that only a later operand makes, and keeps each walk's point.
///
/// Scenario: `//a union //b union //c union //c`, whose repeat stands past the second place; `(//a union //b) union (//c union //b)` and `(//a intersect //b) intersect (//c intersect //b)`, each of whose groups repeats `//b`; `//a except (//b except //c)`, a difference grouped in a difference; and `reach(//a union //a, when=at-import) union dependents(//b, when=loaded, avoiding=//c union //c)`, are each collapsed.
///
/// Expected behavior:
/// - the first gives `//a union //b union //c`;
/// - the second gives `//a union //b union //c`, and the third `//a intersect //b intersect //c`;
/// - the fourth stays as it was, since a difference is not read alike however it is grouped;
/// - the last gives `reach(//a, when=at-import) union dependents(//b, when=loaded, avoiding=//c)`, each point kept.
#[test]
fn a_selector_collapsed_counts_a_group_of_the_same_operator_and_keeps_each_point() {
    let collapsed = |text: &str| read(text).collapsed();

    assert_eq!(
        collapsed("//a union //b union //c union //c"),
        read("//a union //b union //c")
    );
    assert_eq!(
        collapsed("(//a union //b) union (//c union //b)"),
        read("//a union //b union //c")
    );
    assert_eq!(
        collapsed("(//a intersect //b) intersect (//c intersect //b)"),
        read("//a intersect //b intersect //c")
    );
    assert_eq!(
        collapsed("//a except (//b except //c)"),
        read("//a except (//b except //c)")
    );
    assert_eq!(
        collapsed(
            "reach(//a union //a, when=at-import) union dependents(//b, when=loaded, avoiding=//c union //c)"
        ),
        read("reach(//a, when=at-import) union dependents(//b, when=loaded, avoiding=//c)")
    );
}
