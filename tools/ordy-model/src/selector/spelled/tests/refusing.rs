// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each text that writes no selector, with the byte at which it is refused and why (8.5, 8.8, 8.11, 8.13, 8.16, 8.18, 8.19, 8.21 to 8.24 and 8.29 of `docs/spec/selector.md`).

use crate::laws::{Hand, Mix, Random, broken, set, spelled, tree};
use crate::selector::{Place, Selector, Why, read};

/// Returns the byte at which `text`, read from the folder `shop`, is
/// refused, and why.
fn refused(text: &str) -> (usize, Why) {
    match read(text, "shop") {
        Ok(selector) => panic!("{text}: {selector:?}"),
        Err(refused) => (refused.at, refused.why),
    }
}

/// Returns a word that is not known in its place.
fn unknown(place: Place, word: &str) -> Why {
    Why::Unknown(place, word.to_owned())
}

/// A text with a part missing is refused at the byte where the part would stand.
///
/// Scenario: texts that lack a selector are read: none, white space, parentheses around none, an operator with none before it, after it or beside it, a call of none, and an option's value of none; then texts that lack a parenthesis, a name, an option, its equals sign and its value, and a closing quote, at the end and in the middle.
///
/// Expected behavior:
/// - each is refused at the byte of the word that stands in the part's place, or at the text's end, and for the part that it lacks.
#[test]
fn a_text_with_a_part_missing_is_refused_where_the_part_would_stand() {
    for (text, at, why) in [
        ("", 0, Why::NoSelector),
        (" \t", 2, Why::NoSelector),
        ("()", 1, Why::NoSelector),
        ("union //a", 0, Why::NoSelector),
        ("//a union", 9, Why::NoSelector),
        ("//a union except //b", 10, Why::NoSelector),
        ("reach()", 6, Why::NoSelector),
        (",", 0, Why::NoSelector),
        ("=", 0, Why::NoSelector),
        ("reach(//a, avoiding=)", 20, Why::NoSelector),
        ("reach", 5, Why::NotOpened),
        ("reach //a", 6, Why::NotOpened),
        ("siblings", 8, Why::NotOpened),
        ("siblings self", 9, Why::NotOpened),
        ("(//a", 4, Why::NotClosed),
        ("(//a, //b)", 4, Why::NotClosed),
        ("reach(//a", 9, Why::NotClosed),
        ("reach(//a, when=loaded", 22, Why::NotClosed),
        ("siblings(self", 13, Why::NotClosed),
        ("siblings(self, //a)", 13, Why::NotClosed),
        ("unit:", 5, Why::NoName),
        ("unit: a", 5, Why::NoName),
        ("ext:\"\"", 4, Why::NoName),
        ("ext: \"a\"", 4, Why::NoName),
        ("reach(//a,)", 10, Why::NoOption),
        ("reach(//a, \"when\"=loaded)", 11, Why::NoOption),
        ("reach(//a, when)", 15, Why::NoValue),
        ("reach(//a, when=)", 16, Why::NoValue),
        ("reach(//a, when=\"loaded\")", 16, Why::NoValue),
        ("\"a", 0, Why::NotUnquoted),
        ("//a union \"a", 10, Why::NotUnquoted),
        ("//a \"a", 4, Why::NotUnquoted),
        ("unit:\"a", 5, Why::NotUnquoted),
        ("reach(\"a)", 6, Why::NotUnquoted),
    ] {
        assert_eq!(refused(text), (at, why), "{text}");
    }
}

/// A text that goes on after a selector that nothing continues is refused where it goes on.
///
/// Scenario: a selector is followed by a closing parenthesis, a comma, an equals sign, an opening parenthesis after one in parentheses, a quoted path, and by what stands in quotes against a name.
///
/// Expected behavior:
/// - each is refused as not ended, at the byte where it goes on.
#[test]
fn a_text_that_goes_on_after_a_selector_is_refused_where_it_goes_on() {
    for (text, at) in [
        ("//a)", 3),
        ("//a, //b", 3),
        ("//a=b", 3),
        ("(//a)(//b)", 5),
        ("//a \"b\"", 4),
        ("unit:a\"b\"", 6),
        ("self(//a)", 4),
    ] {
        assert_eq!(refused(text), (at, Why::NotEnded), "{text}");
    }
}

/// Two different operators side by side are refused at the second, with both readings in their canonical form.
///
/// Scenario: a union and a difference of three paths are read with no parentheses, then a chain of one operator with another at its end, an operator and another inside a call, and three operators, the refusal being at the first that differs.
///
/// Expected behavior:
/// - each is refused at the operator that differs from the one before it;
/// - the two readings are the operation of what stands before it and the selector after it, and what stands before with its last operand joined to that selector, each a text that is read.
#[test]
fn two_different_operators_side_by_side_are_refused_with_both_readings() {
    for (text, at, left, right) in [
        (
            "a union //b except //c",
            12,
            "(//shop/a union //b) except //c",
            "//shop/a union (//b except //c)",
        ),
        (
            "//a except //b except //c intersect self",
            26,
            "(//a except //b except //c) intersect self",
            "//a except //b except (//c intersect self)",
        ),
        (
            "reach(//a union //b, avoiding=//c intersect //d union //e)",
            48,
            "(//c intersect //d) union //e",
            "//c intersect (//d union //e)",
        ),
        (
            "//a union //b except //c union //d",
            14,
            "(//a union //b) except //c",
            "//a union (//b except //c)",
        ),
    ] {
        assert_eq!(
            refused(text),
            (at, Why::Mixed(left.to_owned(), right.to_owned())),
            "{text}"
        );
        assert!(read(left, "").is_ok(), "{left}");
        assert!(read(right, "").is_ok(), "{right}");
    }
}

/// A word that is not known in its place is refused at its byte, with the place and the word.
///
/// Scenario: a call, an operator, an option, a point, a kind and a prefix, each misspelt; `union` and `reach` in large letters, where an operator and a call stand; the key `mechanisms`, which no call takes; no kind; and no prefix before a colon.
///
/// Expected behavior:
/// - each is refused at the first byte of the word, a kind's after its colon, with the place and the word.
#[test]
fn a_word_that_is_not_known_in_its_place_is_refused_with_the_word() {
    for (text, at, why) in [
        ("//a union reech(//b)", 10, unknown(Place::Call, "reech")),
        ("Reach(//b)", 0, unknown(Place::Call, "Reach")),
        ("//a unio //b", 4, unknown(Place::Operator, "unio")),
        ("//a UNION //b", 4, unknown(Place::Operator, "UNION")),
        ("reach(//a, avoid=//b)", 11, unknown(Place::Option, "avoid")),
        (
            "reach(//a, mechanisms=x)",
            11,
            unknown(Place::Option, "mechanisms"),
        ),
        (
            "reach(//a, when=import)",
            16,
            unknown(Place::Point, "import"),
        ),
        ("kind:tests", 5, unknown(Place::Kind, "tests")),
        ("kind:", 5, unknown(Place::Kind, "")),
        ("units:a", 0, unknown(Place::Prefix, "units")),
        (":a", 0, unknown(Place::Prefix, "")),
        ("path:a", 0, unknown(Place::Prefix, "path")),
    ] {
        assert_eq!(refused(text), (at, why), "{text}");
    }
}

/// The prefixes `tag:` and `changed:` are refused as kept for a later version.
///
/// Scenario: each is read with a name, with none and in a call.
///
/// Expected behavior:
/// - each is refused at its byte, with the prefix.
#[test]
fn tag_and_changed_are_refused_as_kept() {
    for (text, at, prefix) in [
        ("tag:router", 0, "tag"),
        ("tag:", 0, "tag"),
        ("changed:main", 0, "changed"),
        ("reach(changed:main)", 6, "changed"),
    ] {
        assert_eq!(refused(text), (at, Why::Kept(prefix.to_owned())), "{text}");
    }
}

/// An option that a call does not take, one given again, and what is given to `siblings` other than `self`, are refused.
///
/// Scenario: `avoiding` is given to the imports and the importers, and each option to the units and the files of a set; each option is given twice to a reach, in its place and after the other; and `siblings` is given a path and nothing.
///
/// Expected behavior:
/// - each is refused at the option's word, with the option and the call, or with the option given again;
/// - `siblings` is refused where `self` would stand.
#[test]
fn an_option_not_taken_or_given_again_is_refused_and_so_is_a_sibling_of_no_self() {
    for call in ["imports", "importers"] {
        assert_eq!(
            refused(&format!("{call}(//a, avoiding=//b)")),
            (
                call.len() + 6,
                Why::NotTaken("avoiding".to_owned(), call.to_owned())
            )
        );
    }
    for call in ["units", "files"] {
        for option in ["when=loaded", "avoiding=//b"] {
            let key = option.split('=').next().unwrap_or_default();
            assert_eq!(
                refused(&format!("{call}(//a, {option})")),
                (11, Why::NotTaken(key.to_owned(), call.to_owned()))
            );
        }
    }
    for (text, at, option) in [
        ("reach(//a, when=loaded, when=loaded)", 24, "when"),
        ("reach(//a, avoiding=//b, avoiding=//c)", 25, "avoiding"),
        (
            "reach(//a, when=loaded, avoiding=//b, when=loaded)",
            38,
            "when",
        ),
    ] {
        assert_eq!(refused(text), (at, Why::Again(option.to_owned())), "{text}");
    }
    assert_eq!(refused("siblings(//a)"), (9, Why::NotSelf));
    assert_eq!(refused("siblings()"), (9, Why::NotSelf));
}

/// A path that climbs above the top, that begins with one slash, or whose two dots take away a glob is refused at its byte.
///
/// Scenario: from the folder `shop`, paths that climb above it twice, from the top once, and twice from a folder of it; paths of one slash; and two dots after a part with a star, at the end of one and after a part `**`; each alone and the first in double quotes.
///
/// Expected behavior:
/// - each is refused at the byte where the path starts, for its own reason.
#[test]
fn a_path_that_climbs_above_the_top_or_has_one_slash_or_climbs_from_a_glob_is_refused() {
    for (text, at, why) in [
        ("../../a", 0, Why::Climbs),
        ("\"../../a\"", 0, Why::Climbs),
        ("//..", 0, Why::Climbs),
        ("x/../../..", 0, Why::Climbs),
        ("//a union //b/../../c", 10, Why::Climbs),
        ("/a", 0, Why::OneSlash),
        ("/", 0, Why::OneSlash),
        ("*/../a", 0, Why::UpFromAGlob),
        ("a*b/..", 0, Why::UpFromAGlob),
        ("//**/..", 0, Why::UpFromAGlob),
    ] {
        assert_eq!(refused(text), (at, why), "{text}");
    }
}

/// An external package's name with an empty part is refused, as no dotted name.
///
/// Scenario: `ext:` with a name that ends with a dot, one that begins with one, one that holds two together in double quotes, and one dot alone.
///
/// Expected behavior:
/// - each is refused at the byte where its `ext:` starts, as no dotted name.
#[test]
fn an_external_package_with_an_empty_part_is_refused() {
    for (text, at) in [
        ("ext:google.", 0),
        ("//a union ext:.google", 10),
        ("ext:\"google..cloud\"", 0),
        ("ext:.", 0),
    ] {
        assert_eq!(refused(text), (at, Why::NotDotted), "{text}");
    }
}

/// A path read from a home that climbs above the top is refused, and one from the top is read from any home.
///
/// Scenario: the path `x` is read from the homes `..` and `a/../..`; an operation of a path from the top and one from the home, from `..`; and a path from the top, from `..`.
///
/// Expected behavior:
/// - each path from the home is refused at the byte where it starts, as read from a home that climbs above the top;
/// - the path from the top is read.
#[test]
fn a_path_read_from_a_home_that_climbs_above_the_top_is_refused() {
    let refusal =
        |text: &str, home: &str| read(text, home).map_err(|refused| (refused.at, refused.why));

    assert_eq!(refusal("x", ".."), Err((0, Why::HomeClimbs)));
    assert_eq!(refusal("x", "a/../.."), Err((0, Why::HomeClimbs)));
    assert_eq!(refusal("//a union x", ".."), Err((10, Why::HomeClimbs)));
    assert_eq!(read("//a", ".."), Ok(Selector::paths(&["a"])));
}

/// Sixty-five parentheses and calls within each other are refused at the sixty-fifth.
///
/// Scenario: a path is read inside 65 pairs of parentheses, inside 65 calls of `units`, and inside 64 parentheses as a call's argument; and `siblings(self)` inside 64 parentheses, its own the 65th.
///
/// Expected behavior:
/// - each is refused as too deep, at the 65th opening parenthesis.
#[test]
fn sixty_five_parentheses_and_calls_within_each_other_are_refused() {
    let parentheses = format!("{}//a{}", "(".repeat(65), ")".repeat(65));
    let calls = format!("{}//a{}", "units(".repeat(65), ")".repeat(65));
    let both = format!("{}reach(//a){}", "(".repeat(64), ")".repeat(64));

    assert_eq!(refused(&parentheses), (64, Why::TooDeep));
    assert_eq!(refused(&calls), (64 * 6 + 5, Why::TooDeep));
    assert_eq!(refused(&both), (64 + 5, Why::TooDeep));
    let siblings = format!("{}siblings(self){}", "(".repeat(64), ")".repeat(64));
    assert_eq!(refused(&siblings), (64 + 8, Why::TooDeep));
}

/// A text broken in one place is read, or is refused at a byte of it.
///
/// Scenario: 2,000 selectors of drawn trees are spelled, and each text is broken in one place, as `broken` says, and read from the folder `app`.
///
/// Expected behavior:
/// - each refusal is at a byte where a character of the text starts, or at its end;
/// - more than one in ten of the texts are read, and more than one in ten are refused.
#[test]
fn a_text_broken_in_one_place_is_read_or_refused_at_a_byte_of_it() {
    let (mut met, mut refusals) = (0, 0);
    for seed in 0..2000 {
        let mut random = Random::new(seed);
        let graph = tree(&mut random, Mix::Mixed);
        let selector = set(&mut random, &graph, 3, Hand::Member);
        let Some(text) = spelled(&mut random, &selector, "app") else {
            continue;
        };
        let text = broken(&mut random, &text);
        met += 1;
        if let Err(refused) = read(&text, "app") {
            refusals += 1;
            assert!(text.is_char_boundary(refused.at), "{text:?}: {refused:?}");
        }
    }

    assert!(refusals * 10 > met, "{refusals} of {met}");
    assert!((met - refusals) * 10 > met, "{refusals} of {met}");
}
