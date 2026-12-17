// SPDX-License-Identifier: MIT OR Apache-2.0
//! The canonical form (8.25 to 8.27 of `docs/spec/selector.md`).

use crate::graph::{Followed, Point};
use crate::selector::{Selector, canonical, read};

/// Returns the canonical form of the selector that `text` writes, read from
/// the folder `shop`.
fn canonical_of(text: &str) -> String {
    let selector = read(text, "shop").unwrap_or_else(|refused| panic!("{text}: {refused:?}"));
    canonical(&selector).unwrap_or_default()
}

/// A canonical form has its paths from the top, one space around an operator and after a comma, the options in their order and quotes where they are asked for.
///
/// Scenario: texts with other spaces, relative paths, quotes that nothing asks for, quotes that each ending character asks for, options in the other order and each call are read and written.
///
/// Expected behavior:
/// - each is written as the statement says.
#[test]
fn a_canonical_form_has_one_spelling_of_paths_spaces_options_and_quotes() {
    for (text, form) in [
        ("a", "//shop/a"),
        ("../", "//"),
        ("\"a\"", "//shop/a"),
        ("\"a b\"", "\"//shop/a b\""),
        ("\"a\tb\"", "\"//shop/a\tb\""),
        ("\"a\nb\"", "\"//shop/a\nb\""),
        ("\"a\rb\"", "\"//shop/a\rb\""),
        ("\"a(b\"", "\"//shop/a(b\""),
        ("\"a)b\"", "\"//shop/a)b\""),
        ("\"a,b\"", "\"//shop/a,b\""),
        ("\"a=b\"", "\"//shop/a=b\""),
        ("\"a:b\"", "//shop/a:b"),
        ("unit:\"a b\"", "unit:\"a b\""),
        ("unit:\"a\"", "unit:a"),
        ("ext:\"a=b\"", "ext:\"a=b\""),
        ("kind:source", "kind:source"),
        ("kind:test", "kind:test"),
        ("siblings ( self )", "siblings(self)"),
        ("//a\n union\t//b", "//a union //b"),
        (
            "reach( //a ,avoiding = //b,when=at-import )",
            "reach(//a, when=at-import, avoiding=//b)",
        ),
        (
            "dependents(//a,when=mentioned)",
            "dependents(//a, when=mentioned)",
        ),
        ("imports(//a,when=loaded)", "imports(//a, when=loaded)"),
        ("importers(//a)", "importers(//a)"),
        ("units(files(self))", "units(files(self))"),
    ] {
        assert_eq!(canonical_of(text), form, "{text}");
        assert_eq!(canonical_of(form), form, "{form}");
    }
}

/// In a canonical form, parentheses stand around a second operand that is an operation and around a first of another operator, and nowhere else.
///
/// Scenario: for each two operators, the same or not, three paths are read with the first two in parentheses and with the last two; and one path in parentheses, and an operation in them inside a call.
///
/// Expected behavior:
/// - the first two keep their parentheses where the operators differ and lose them where they are one;
/// - the last two keep theirs;
/// - the path and the call's operation lose them.
#[test]
fn parentheses_stand_in_a_canonical_form_only_where_another_reading_would_be_read() {
    let operators = ["union", "intersect", "except"];
    for one in operators {
        for other in operators {
            let left = format!("(//a {one} //b) {other} //c");
            let right = format!("//a {one} (//b {other} //c)");
            let expected = if one == other {
                format!("//a {one} //b {other} //c")
            } else {
                left.clone()
            };

            assert_eq!(canonical_of(&left), expected);
            assert_eq!(canonical_of(&right), right);
        }
    }
    assert_eq!(canonical_of("((//a))"), "//a");
    assert_eq!(
        canonical_of("reach((//a except //b), avoiding=(//c union //d))"),
        "reach(//a except //b, avoiding=//c union //d)"
    );
}

/// A list of paths is written as their union, and a selector that no text writes has no canonical form.
///
/// Scenario: lists of one path and of three are written, the second as the operand of a difference on each side; then a list of none, a reach that names mechanisms, a path and a unit that hold a double quote, and a unit of no name.
///
/// Expected behavior:
/// - the lists are the path, and the union in the order given, in parentheses beside another operator;
/// - each of the others has none.
#[test]
fn a_list_of_paths_is_their_union_and_what_no_text_writes_has_no_canonical_form() {
    let three = || Selector::paths(&["a", "b", "c"]);
    let one = || Selector::paths(&["a"]);

    assert_eq!(canonical(&one()).as_deref(), Some("//a"));
    assert_eq!(
        canonical(&Selector::difference(three(), three())).as_deref(),
        Some("(//a union //b union //c) except (//a union //b union //c)")
    );
    for unwritten in [
        Selector::paths(&[]),
        Selector::reach_following(
            one(),
            Followed::naming(Point::Loaded, &["import statement"]),
        ),
        Selector::paths(&["a\"b"]),
        Selector::unit("a\"b"),
        Selector::unit(""),
        Selector::external(""),
    ] {
        assert_eq!(canonical(&unwritten), None, "{unwritten:?}");
    }
}
