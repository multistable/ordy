// SPDX-License-Identifier: MIT OR Apache-2.0
//! The selectors that texts write, by their canonical forms (8.1 to 8.21, 8.25 to 8.27 and 8.29 of `docs/spec/selector.md`).

use crate::{Reason, Selector};

/// Returns the canonical form of the selector that `text` writes, read from
/// the folder `shop`; or its refusal's text.
fn form(text: &str) -> String {
    match Selector::read(text, "shop") {
        Ok(selector) => selector.to_string(),
        Err(refusal) => refusal.to_string(),
    }
}

/// Holds that each text of `pairs` is read as a selector of the canonical
/// form beside it, and that the form is read as that selector, from the top.
fn assert_forms(pairs: &[(&str, &str)]) {
    for (text, expected) in pairs {
        let form = form(text);

        assert_eq!(form, *expected, "{text}");
        assert_eq!(
            Selector::read(&form, ""),
            Selector::read(text, "shop"),
            "{text}"
        );
    }
}

/// Each atom is read by its prefix or its word, any other word is a path, and what stands in quotes is a path or a name whole.
///
/// Scenario: each atom is read, bare and in quotes that each ending character asks for or that nothing asks for; words of the form are read in quotes and after `./`; and paths whose first part holds a colon or only resembles a word.
///
/// Expected behavior:
/// - each is written with its path from the top, and in quotes only where a character of it ends a word;
/// - a word of the form in quotes or after `./` is a path.
#[test]
fn each_atom_is_read_and_written_in_one_spelling() {
    assert_forms(&[
        ("a.py", "//shop/a.py"),
        ("//a.py", "//a.py"),
        ("\"a.py\"", "//shop/a.py"),
        ("\"a b\"", "\"//shop/a b\""),
        ("\"a\tb\"", "\"//shop/a\tb\""),
        ("\"a\nb\"", "\"//shop/a\nb\""),
        ("\"a\rb\"", "\"//shop/a\rb\""),
        ("\"a(b\"", "\"//shop/a(b\""),
        ("\"a)b\"", "\"//shop/a)b\""),
        ("\"a,b\"", "\"//shop/a,b\""),
        ("\"a=b\"", "\"//shop/a=b\""),
        ("\"\"", "//shop"),
        ("unit:src/app", "unit:src/app"),
        ("unit:\"a b\"", "unit:\"a b\""),
        ("unit:\"a\"", "unit:a"),
        ("ext:google.cloud", "ext:google.cloud"),
        ("ext:\"a=b\"", "ext:\"a=b\""),
        ("kind:source", "kind:source"),
        ("kind:test", "kind:test"),
        ("self", "self"),
        ("siblings ( self )", "siblings(self)"),
        ("\"self\"", "//shop/self"),
        ("\"union\"", "//shop/union"),
        ("./reach", "//shop/reach"),
        ("./unit:a", "//shop/unit:a"),
        ("x/a:b", "//shop/x/a:b"),
        ("unit", "//shop/unit"),
        ("Self", "//shop/Self"),
    ]);
}

/// A path is read from the home, or from the top where it begins with `//`, its dots and its empty parts read away.
///
/// Scenario: paths with one dot, two dots, empty parts and globs are read from the folder `shop`.
///
/// Expected behavior:
/// - each is written as the path from the top that its parts give.
#[test]
fn a_path_is_read_from_the_home_or_the_top() {
    assert_forms(&[
        ("./x/./a.py", "//shop/x/a.py"),
        ("../a.py", "//a.py"),
        ("..", "//"),
        (".", "//shop"),
        ("//", "//"),
        ("//a/../b", "//b"),
        ("//a//b/", "//a/b"),
        ("*/a.py", "//shop/*/a.py"),
        ("//**/x/../a", "//**/a"),
    ]);
}

/// A home is read as a path is, its dots and its empty parts read away, and the canonical form of what is read from it is read back as the same selector from the top.
///
/// Scenario: the path `x`, a glob under it and a path from the top are read from the homes `.`, `./shop/`, `a/../shop`, `shop/web/..` and `shop/./web//`; and, from the home `..`, a path from the top and an operation whose second path is read from the home.
///
/// Expected behavior:
/// - from each of the first four, `x` is `//shop/x`, from the top as `.` writes it, and from the last `//shop/web/x`;
/// - each form is read from the top as the selector that the text is read as from its home;
/// - from `..`, the path from the top is read, and the operation is refused at its second path, as read from a home that climbs above the top.
#[test]
fn a_home_is_read_as_a_path_is() {
    for (home, folder) in [
        (".", ""),
        ("./shop/", "shop"),
        ("a/../shop", "shop"),
        ("shop/web/..", "shop"),
        ("shop/./web//", "shop/web"),
    ] {
        for (text, from_the_top) in [("x", "x"), ("x/*.py", "x/*.py"), ("//a", "a")] {
            let read = Selector::read(text, home).unwrap();
            let expected = if text.starts_with("//") || folder.is_empty() {
                format!("//{from_the_top}")
            } else {
                format!("//{folder}/{from_the_top}")
            };

            assert_eq!(read.to_string(), expected, "{home}: {text}");
            assert_eq!(Selector::read(&expected, ""), Ok(read), "{home}: {text}");
        }
    }
    assert_eq!(
        Selector::read("//a", "..").map(|read| read.to_string()),
        Ok("//a".to_owned())
    );
    assert_eq!(
        Selector::read("//a union x", "..").map_err(|refusal| (refusal.at, refusal.reason)),
        Err((10, Reason::HomeClimbs))
    );
    assert_eq!(
        Selector::read("x", "a/../..").map_err(|refusal| (refusal.at, refusal.reason)),
        Err((0, Reason::HomeClimbs))
    );
}

/// An operation is of two selectors, one operator repeated reads from the left, and parentheses are written only where they change what is read.
///
/// Scenario: for each two operators, the same or not, three paths are read with the first two in parentheses, with the last two, and, for one operator, with none; and a path in two pairs of parentheses, and an operation in them inside a call.
///
/// Expected behavior:
/// - with the first two in parentheses, the form keeps them where the operators differ and loses them where they are one;
/// - with the last two, it keeps them;
/// - with none, it has none;
/// - the path and the call's operation lose theirs.
#[test]
fn an_operation_is_written_with_the_parentheses_that_it_needs() {
    let operators = ["union", "intersect", "except"];
    for one in operators {
        let bare = format!("//a {one} //b {one} //c");
        assert_forms(&[(&bare, &bare)]);
        for other in operators {
            let left = format!("(//a {one} //b) {other} //c");
            let right = format!("//a {one} (//b {other} //c)");
            let expected = if one == other { &bare } else { &left };

            assert_forms(&[(&left, expected), (&right, &right)]);
        }
    }
    assert_forms(&[
        ("((//a))", "//a"),
        (
            "reach((//a except //b), avoiding=(//c union //d))",
            "reach(//a except //b, avoiding=//c union //d)",
        ),
    ]);
}

/// Each call is read with the options that it takes, in any order and with any spaces, and written in one.
///
/// Scenario: each call is read with none, `reach` and `dependents` with each option and with both in both orders, `imports` and `importers` with a point, each of the three points among them, and one selector with each blank character between its words.
///
/// Expected behavior:
/// - each is written with `when` before `avoiding`, and one space after each comma.
#[test]
fn each_call_is_read_with_its_options_and_written_in_one_order() {
    assert_forms(&[
        ("reach(//a)", "reach(//a)"),
        ("dependents(//a)", "dependents(//a)"),
        ("imports(//a)", "imports(//a)"),
        ("importers(//a)", "importers(//a)"),
        ("units(files(self))", "units(files(self))"),
        (
            "reach(//a,avoiding=//b,when=at-import)",
            "reach(//a, when=at-import, avoiding=//b)",
        ),
        (
            "dependents(//a, when=loaded, avoiding=//b union self)",
            "dependents(//a, when=loaded, avoiding=//b union self)",
        ),
        (
            "dependents(//a, when=mentioned)",
            "dependents(//a, when=mentioned)",
        ),
        ("reach(//a, avoiding=//b)", "reach(//a, avoiding=//b)"),
        ("imports(//a, when=loaded)", "imports(//a, when=loaded)"),
        ("importers(//a, when=loaded)", "importers(//a, when=loaded)"),
        (
            "\treach\r\n(\t//a\n,\rwhen = loaded ) union //b\n",
            "reach(//a, when=loaded) union //b",
        ),
    ]);
}

/// Sixty-four parentheses and calls within each other are read, and as many operands of one operator as a text holds.
///
/// Scenario: a path is read inside 64 pairs of parentheses, inside 64 calls, as a set to avoid inside 63 of either, and in a union of 10,000 paths; and `siblings(self)` inside 63 parentheses, its own the 64th.
///
/// Expected behavior:
/// - each is read, the parentheses as what they hold.
#[test]
fn sixty_four_parentheses_and_calls_and_any_number_of_operands_are_read() {
    let calls = format!("{}//a{}", "units(".repeat(64), ")".repeat(64));
    let avoided = format!(
        "{}reach(//a, avoiding=//b){}",
        "(".repeat(63),
        ")".repeat(63)
    );
    let long = vec!["//a"; 10_000].join(" union ");

    assert_eq!(
        form(&format!("{}//a{}", "(".repeat(64), ")".repeat(64))),
        "//a"
    );
    assert_eq!(form(&calls), calls);
    assert_eq!(form(&avoided), "reach(//a, avoiding=//b)");
    assert_eq!(form(&long), long);
    assert_eq!(
        form(&format!(
            "{}siblings(self){}",
            "(".repeat(63),
            ")".repeat(63)
        )),
        "siblings(self)"
    );
}

/// A selector that is one path, and no glob, gives that path from the top; any other gives none.
///
/// Scenario: the selectors `cart.py` and `"//a b.py"`, read from `shop`, and `cart*.py`, `ext:httpx`, `kind:test` and `cart.py union a.py`.
///
/// Expected behavior:
/// - the first two give `shop/cart.py` and `a b.py`;
/// - each of the other four gives none.
#[test]
fn a_selector_that_is_one_path_gives_that_path() {
    let path = |text: &str| {
        Selector::read(text, "shop")
            .ok()
            .and_then(|selector| selector.path().map(str::to_owned))
    };

    assert_eq!(path("cart.py"), Some("shop/cart.py".to_owned()));
    assert_eq!(path("\"//a b.py\""), Some("a b.py".to_owned()));
    for other in ["cart*.py", "ext:httpx", "kind:test", "cart.py union a.py"] {
        assert_eq!(path(other), None, "{other}");
    }
}

/// A selector that is one external package gives its dotted name; any other gives none.
///
/// Scenario: the selectors `ext:httpx` and `ext:google.cloud`, and `cart.py`, `ext:httpx union ext:os` and `reach(ext:httpx)`.
///
/// Expected behavior:
/// - the first two give `httpx` and `google.cloud`;
/// - each of the other three gives none.
#[test]
fn a_selector_that_is_one_package_gives_its_name() {
    let package = |text: &str| {
        Selector::read(text, "")
            .ok()
            .and_then(|selector| selector.package().map(str::to_owned))
    };

    assert_eq!(package("ext:httpx"), Some("httpx".to_owned()));
    assert_eq!(package("ext:google.cloud"), Some("google.cloud".to_owned()));
    for other in ["cart.py", "ext:httpx union ext:os", "reach(ext:httpx)"] {
        assert_eq!(package(other), None, "{other}");
    }
}

/// The selector of a kind and the selector of every missing name, made with no text, are the ones that their texts write.
///
/// Scenario: the selectors of `Kind::Source` and `Kind::Test` and of every missing name are made, and compared with what `kind:source`, `kind:test` and `missing:` read as, from the top.
///
/// Expected behavior:
/// - each is equal to the selector that its text writes, and displays as that text.
#[test]
fn the_selectors_made_with_no_text_are_those_that_their_texts_write() {
    let made = [
        (Selector::of_kind(crate::Kind::Source), "kind:source"),
        (Selector::of_kind(crate::Kind::Test), "kind:test"),
        (Selector::every_missing(), "missing:"),
    ];

    for (selector, text) in made {
        assert_eq!(Ok(selector.clone()), Selector::read(text, ""), "{text}");
        assert_eq!(selector.to_string(), text);
    }
}

/// A selector made from one that another selector holds is the one that its text writes, whether it shares that one or takes it.
///
/// Scenario: the union of `//a`, `//b` and `//c` is made, and kept; of it, the selectors less `//b` and less `//c` are made, and that one with `//d` beside it; and the same union, no longer held elsewhere, with `//d` beside it.
///
/// Expected behavior:
/// - the two selectors less one path are those that `(//a union //b union //c) except //b` and `… except //c` write, and display as those texts;
/// - the union with `//d` beside it, made from the held union and from one held nowhere else, is the one that `//a union //b union //c union //d` writes, each.
#[test]
fn a_selector_made_from_a_held_one_is_the_one_that_its_text_writes() {
    let read = |text: &str| Selector::read(text, "");
    let union = Selector::at("a")
        .or(Selector::at("b"))
        .or(Selector::at("c"));

    let less_b = union.clone().except(Selector::at("b"));
    let less_c = union.clone().except(Selector::at("c"));
    let beside = union.clone().or(Selector::at("d"));
    let alone = union.or(Selector::at("d"));

    let whole = "//a union //b union //c";
    assert_eq!(Ok(less_b.clone()), read(&format!("({whole}) except //b")));
    assert_eq!(less_c.to_string(), format!("({whole}) except //c"));
    assert_eq!(Ok(less_c), read(&format!("({whole}) except //c")));
    let four = read(&format!("{whole} union //d"));
    assert_eq!((Ok(beside), Ok(alone)), (four.clone(), four));
    assert_eq!(less_b.to_string(), format!("({whole}) except //b"));
}
