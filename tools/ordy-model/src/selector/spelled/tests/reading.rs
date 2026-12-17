// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a text writes (8.1 to 8.4, 8.6 to 8.10, 8.12 to 8.17 and 8.19 to 8.21 of `docs/spec/selector.md`).

use crate::graph::{Kind, Point};
use crate::selector::{Own, Selector, read};

/// Returns the selector that `text` writes, read from the folder `shop/web`.
fn reads(text: &str) -> Selector {
    read(text, "shop/web").unwrap_or_else(|refused| panic!("{text}: {refused:?}"))
}

/// An operation on two selectors.
type Operation = fn(Selector, Selector) -> Selector;

/// Returns the selector of one path from the top.
fn path(path: &str) -> Selector {
    Selector::paths(&[path])
}

/// Each atom is read as its prefix or its word says, and every other word as a path.
///
/// Scenario: a path from the top, a unit by a name and by a glob, an external package, both kinds, and the two names of a member are read; and so are words that only resemble them: a path that is a word of no form, and paths whose first part is `unit`, `when` or `tag`.
///
/// Expected behavior:
/// - each of the first is the atom of its name;
/// - each of the last four is a path, read from the home.
#[test]
fn each_atom_is_read_by_its_prefix_or_word_and_any_other_word_is_a_path() {
    assert_eq!(reads("//a.py"), path("a.py"));
    assert_eq!(reads("unit:src/app"), Selector::unit("src/app"));
    assert_eq!(reads("unit:src/**"), Selector::unit("src/**"));
    assert_eq!(
        reads("ext:google.cloud"),
        Selector::external("google.cloud")
    );
    assert_eq!(reads("kind:source"), Selector::kind(Kind::Source));
    assert_eq!(reads("kind:test"), Selector::kind(Kind::Test));
    assert_eq!(reads("self"), Selector::Member);
    assert_eq!(reads("siblings(self)"), Selector::Siblings);
    for word in ["a.py", "unit", "when", "tag/a.py"] {
        assert_eq!(reads(word), path(&format!("shop/web/{word}")), "{word}");
    }
}

/// An operation is of two selectors, parentheses group, and one operator repeated reads from the left.
///
/// Scenario: each operator is read between two paths, each repeated over three, and each with its second two in parentheses; and one path in two parentheses.
///
/// Expected behavior:
/// - each operator is its operation;
/// - three paths read as the operation of the first two, then the third;
/// - in parentheses, the second and the third are the second operand;
/// - the path in parentheses is the path.
#[test]
fn an_operation_is_of_two_selectors_and_one_operator_repeated_reads_from_the_left() {
    let operators: [(&str, Operation); 3] = [
        ("union", Selector::union),
        ("intersect", Selector::intersection),
        ("except", Selector::difference),
    ];
    for (word, operation) in operators {
        let two = reads(&format!("//a {word} //b"));
        let left = reads(&format!("//a {word} //b {word} //c"));
        let right = reads(&format!("//a {word} (//b {word} //c)"));

        assert_eq!(two, operation(path("a"), path("b")), "{word}");
        assert_eq!(
            left,
            operation(operation(path("a"), path("b")), path("c")),
            "{word}"
        );
        assert_eq!(
            right,
            operation(path("a"), operation(path("b"), path("c"))),
            "{word}"
        );
    }
    assert_eq!(reads("((//a))"), path("a"));
}

/// Two different operators are read where parentheses say which is first.
///
/// Scenario: a union and a difference of three paths are read with parentheses around the first two, then around the last two.
///
/// Expected behavior:
/// - the first is the difference of the union, and the second the union with the difference.
#[test]
fn two_operators_are_read_where_parentheses_say_which_is_first() {
    assert_eq!(
        reads("(//a union //b) except //c"),
        Selector::difference(Selector::union(path("a"), path("b")), path("c"))
    );
    assert_eq!(
        reads("//a union (//b except //c)"),
        Selector::union(path("a"), Selector::difference(path("b"), path("c")))
    );
}

/// Each call is read with the options that it takes, in any order.
///
/// Scenario: each of the six calls is read of a path with no option; `reach` and `dependents` with each option alone and with both in both orders; `imports` and `importers` with `when`; and each of the three points.
///
/// Expected behavior:
/// - each call is its operator, with no option given none;
/// - both orders of two options give the same selector, with both;
/// - a value of `avoiding` is a whole selector, an operation among them;
/// - each point is the one of its name.
#[test]
fn each_call_is_read_with_the_options_that_it_takes_in_any_order() {
    let a = || path("a");
    let set = || Box::new(a());
    assert_eq!(reads("reach(//a)"), Selector::reach(a()));
    assert_eq!(reads("dependents(//a)"), Selector::dependents(a()));
    assert_eq!(reads("imports(//a)"), Selector::imports(a()));
    assert_eq!(reads("importers(//a)"), Selector::importers(a()));
    assert_eq!(reads("units(//a)"), Selector::units_of(a()));
    assert_eq!(reads("files(//a)"), Selector::files_of(a()));
    let both = || Own {
        when: Some(Point::Loaded),
        ..Own::avoiding(Selector::union(path("b"), path("c")))
    };
    for text in [
        "when=loaded, avoiding=//b union //c",
        "avoiding=//b union //c, when=loaded",
    ] {
        assert_eq!(
            reads(&format!("reach(//a, {text})")),
            Selector::Reach(set(), both())
        );
        assert_eq!(
            reads(&format!("dependents(//a, {text})")),
            Selector::Dependents(set(), both())
        );
    }
    assert_eq!(
        reads("reach(//a, avoiding=self)"),
        Selector::reach_avoiding(a(), Selector::Member)
    );
    for (word, point) in [
        ("at-import", Point::AtImport),
        ("loaded", Point::Loaded),
        ("mentioned", Point::Mentioned),
    ] {
        let when = Own {
            when: Some(point),
            ..Own::default()
        };
        assert_eq!(
            reads(&format!("reach(//a, when={word})")),
            Selector::Reach(set(), when)
        );
        assert_eq!(
            reads(&format!("imports(//a, when={word})")),
            Selector::imports_up_to(a(), point)
        );
        assert_eq!(
            reads(&format!("importers(//a, when={word})")),
            Selector::importers_up_to(a(), point)
        );
    }
}

/// A path is read from the home, or from the top where it begins with `//`, its dots and its empty parts read away.
///
/// Scenario: from the folder `shop/web`, a path, one with dots, one with two dots, one that climbs to the top, the home itself by one dot and the top by `//`, paths with empty parts, and globs, one of which `..` follows a part before.
///
/// Expected behavior:
/// - each is the path from the top that its parts give.
#[test]
fn a_path_is_read_from_the_home_or_the_top_with_its_dots_read_away() {
    for (text, from_the_top) in [
        ("a.py", "shop/web/a.py"),
        ("./a.py", "shop/web/a.py"),
        ("./x/./a.py", "shop/web/x/a.py"),
        ("../a.py", "shop/a.py"),
        ("../../a.py", "a.py"),
        ("../..", ""),
        (".", "shop/web"),
        ("//", ""),
        ("//a/../b", "b"),
        ("//a//b/", "a/b"),
        ("///a", "a"),
        ("x/", "shop/web/x"),
        ("*/a.py", "shop/web/*/a.py"),
        ("../*.py", "shop/*.py"),
        ("//**/x/../a", "**/a"),
    ] {
        assert_eq!(reads(text), path(from_the_top), "{text}");
    }
    assert_eq!(read("a.py", ""), Ok(path("a.py")));
}

/// A home is read as a path is, its dots and its empty parts read away.
///
/// Scenario: the path `x` and one from the top are read from the homes `.`, `./shop/`, `a/../shop`, `shop/web/..` and `shop/./web//`.
///
/// Expected behavior:
/// - `x` is `x` from the top, from the first; `shop/x` from the next three; and `shop/web/x` from the last;
/// - the path from the top is that path from each.
#[test]
fn a_home_is_read_as_a_path_is() {
    for (home, x) in [
        (".", "x"),
        ("./shop/", "shop/x"),
        ("a/../shop", "shop/x"),
        ("shop/web/..", "shop/x"),
        ("shop/./web//", "shop/web/x"),
    ] {
        assert_eq!(read("x", home), Ok(path(x)), "{home}");
        assert_eq!(read("//a", home), Ok(path("a")), "{home}");
    }
}

/// What stands in double quotes is a path or a name whole, and never a word of the form.
///
/// Scenario: paths and names that hold each character which ends a word are read in double quotes, and so are the words `union`, `reach` and `self`, a word with a colon, and no character.
///
/// Expected behavior:
/// - each is the path or the name whole, a path read from the home;
/// - no character is the home itself.
#[test]
fn what_stands_in_double_quotes_is_read_whole_and_never_as_a_word_of_the_form() {
    for held in [
        "a b", "a\tb", "a\nb", "a\rb", "a(b", "a)b", "a,b", "a=b", "union", "reach", "self", "a:b",
    ] {
        assert_eq!(
            reads(&format!("\"{held}\"")),
            path(&format!("shop/web/{held}")),
            "{held}"
        );
        assert_eq!(
            reads(&format!("unit:\"{held}\"")),
            Selector::unit(held),
            "{held}"
        );
        assert_eq!(
            reads(&format!("ext:\"{held}\"")),
            Selector::external(held),
            "{held}"
        );
    }
    assert_eq!(reads("\"//a b\""), path("a b"));
    assert_eq!(reads("\"\""), path("shop/web"));
}

/// A `./` before a word of the form makes it a path, as it makes a path of one whose first part has a colon.
///
/// Scenario: each word of the form is read after `./`, and so are `unit:a` and `a:b`; and a path whose second part has a colon is read with none.
///
/// Expected behavior:
/// - each is a path, from the home.
#[test]
fn a_dot_and_a_slash_before_a_word_of_the_form_make_it_a_path() {
    for word in [
        "union",
        "intersect",
        "except",
        "reach",
        "dependents",
        "imports",
        "importers",
        "units",
        "files",
        "self",
        "siblings",
        "unit:a",
        "a:b",
    ] {
        assert_eq!(
            reads(&format!("./{word}")),
            path(&format!("shop/web/{word}")),
            "{word}"
        );
    }
    assert_eq!(reads("x/a:b"), path("shop/web/x/a:b"));
}

/// Spaces, tabs and ends of lines between words are not read, and none is needed beside a parenthesis, a comma or an equals sign.
///
/// Scenario: one selector is read with none but the two that stand beside its operator, then with each of the four between every two words, at its start and at its end.
///
/// Expected behavior:
/// - each reads as the same selector.
#[test]
fn white_space_between_words_is_not_read() {
    let words = [
        "reach", "(", "//a", ",", "when", "=", "loaded", ",", "avoiding", "=", "//b", ")", "union",
        "siblings", "(", "self", ")",
    ];
    let bare = reads("reach(//a,when=loaded,avoiding=//b)union siblings(self)");
    for space in [" ", "\t", "\n", "\r\n"] {
        let text = format!("{space}{}{space}", words.join(space));

        assert_eq!(reads(&text), bare, "{space:?}");
    }
}

/// Sixty-four parentheses and calls within each other are read.
///
/// Scenario: a path is read inside 64 pairs of parentheses, inside 64 calls of `units`, and, inside 63 parentheses, as a call's set to avoid; in a union of 1,000 paths, which nests nothing; and `siblings(self)` is read inside 63 parentheses, its own the 64th.
///
/// Expected behavior:
/// - the first is the path, the last the siblings of the member, and each of the others is read.
#[test]
fn sixty_four_parentheses_and_calls_within_each_other_are_read() {
    let parentheses = format!("{}//a{}", "(".repeat(64), ")".repeat(64));
    let calls = format!("{}//a{}", "units(".repeat(64), ")".repeat(64));
    let avoided = format!(
        "{}reach(//a, avoiding=//b){}",
        "(".repeat(63),
        ")".repeat(63)
    );
    let long = ["//a"; 1000].join(" union ");

    assert_eq!(reads(&parentheses), path("a"));
    assert!(read(&calls, "").is_ok());
    assert!(read(&avoided, "").is_ok());
    assert!(read(&long, "").is_ok());
    assert_eq!(
        reads(&format!(
            "{}siblings(self){}",
            "(".repeat(63),
            ")".repeat(63)
        )),
        Selector::Siblings
    );
}
