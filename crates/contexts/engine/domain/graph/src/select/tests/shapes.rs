// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a selector is at its top: each atom that a writer of another form reads, a union of its operands, an `except` of what it keeps and what it takes out, and anything else (1.1 to 1.16 and 2.1 to 2.3 of `docs/spec/selector.md`).

use crate::{Selector, Shape};

/// Returns the selector that `text` writes, read from the top.
fn read(text: &str) -> Selector {
    Selector::read(text, "").unwrap()
}

/// Returns the canonical forms of `selectors`.
fn forms(selectors: &[Selector]) -> Vec<String> {
    selectors.iter().map(ToString::to_string).collect()
}

/// Each atom that names a path, a unit, an external package, the member in hand or its siblings is that atom, by what it names.
///
/// Scenario: a path, a glob, a unit, a glob of units, an external package, `self` and `siblings(self)`, each read from the top.
///
/// Expected behavior:
/// - the path and the glob are each a path, from the top, the glob with its stars;
/// - the unit and the glob of units are each a unit, by its name;
/// - the external package is one, by its dotted name;
/// - `self` is the member, and `siblings(self)` the siblings.
#[test]
fn each_atom_is_the_atom_that_it_names() {
    let atoms = [
        ("//shop/cart.py", Shape::Path("shop/cart.py")),
        ("//shop/*/web", Shape::Path("shop/*/web")),
        ("unit:shop", Shape::Unit("shop")),
        ("unit:shop/*", Shape::Unit("shop/*")),
        (
            "ext:requests.adapters",
            Shape::External("requests.adapters"),
        ),
        ("self", Shape::Member),
        ("siblings(self)", Shape::Siblings),
    ];

    for (text, expected) in atoms {
        let selector = read(text);

        assert_eq!(selector.shape(), expected, "{text}");
    }
}

/// A union is its operands in their order, a union in parentheses among them read as its own operands.
///
/// Scenario: `//a union (//b union ext:c) union unit:d`, read from the top.
///
/// Expected behavior:
/// - it is a union of four operands, `//a`, `//b`, `ext:c` and `unit:d`, in this order.
#[test]
fn a_union_is_its_operands_with_a_union_within_it_read_in_its_place() {
    let selector = read("//a union (//b union ext:c) union unit:d");

    let Shape::Union(operands) = selector.shape() else {
        panic!("{selector} is no union");
    };

    assert_eq!(forms(&operands), ["//a", "//b", "ext:c", "unit:d"]);
}

/// An `except` is what it keeps and the union of what it takes out.
///
/// Scenario: `(//a union //b) except //a/x except ext:c`, and `//a except (//b intersect //c)`, each read from the top.
///
/// Expected behavior:
/// - the first keeps `//a union //b`, and takes out `//a/x union ext:c`;
/// - the second keeps `//a`, and takes out the intersection whole.
#[test]
fn an_except_is_what_it_keeps_and_the_union_of_what_it_takes_out() {
    let first = read("(//a union //b) except //a/x except ext:c");
    let second = read("//a except (//b intersect //c)");

    let (Shape::Except(kept, taken), Shape::Except(other, out)) = (first.shape(), second.shape())
    else {
        panic!("{first} or {second} is no except");
    };

    assert_eq!(
        forms(&[kept, taken, other, out]),
        [
            "//a union //b",
            "//a/x union ext:c",
            "//a",
            "//b intersect //c"
        ]
    );
}

/// What is neither an atom of a path, a unit, a package or a member, nor a union or an `except`, is something else.
///
/// Scenario: an intersection, a kind, missing names and a call, each read from the top.
///
/// Expected behavior:
/// - each is something else.
#[test]
fn an_intersection_a_kind_missing_names_and_a_call_are_something_else() {
    let shapes: Vec<bool> = ["//a intersect //b", "kind:test", "missing:", "reach(//a)"]
        .iter()
        .map(|text| read(text).shape() == Shape::Other)
        .collect();

    assert_eq!(shapes, [true, true, true, true]);
}
