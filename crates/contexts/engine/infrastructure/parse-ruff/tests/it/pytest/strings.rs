// SPDX-License-Identifier: MIT OR Apache-2.0
//! The string literals that read as a dotted name, wherever they are
//! written, once for each text in each innermost enclosure.

use facts::{Guard, Place, Within};

use crate::given::{around, at, class, function, guard, method, read};

/// One string as the test states it: its text, where it is first written,
/// and what it stands in, from the outside in.
type Stated = (String, Place, Vec<Within>);

/// Returns the string `text`, first written at `line` and `column`, in
/// `within`.
fn string(text: &str, line: u32, column: u32, within: Vec<Within>) -> Stated {
    (text.to_owned(), at(line, column), within)
}

/// Returns each string of the file whose text is `source`, as the test
/// states one.
fn strings(source: &str) -> Vec<Stated> {
    let facts = read(source);
    facts
        .strings
        .iter()
        .map(|each| (each.text.clone(), each.place, around(&facts, each.within)))
        .collect()
}

/// A string is kept where its whole value is two or more names joined by dots, as the parser reads a name.
///
/// Scenario: a file of string literals: `"a.b"`; `"a"`, of one part; `"a..b"`, `".a"` and `"a."`, with an empty part; `"a.1b"`, whose part starts with a digit; `"a.b c"` and `"a.b-c"`, whose part holds a character that no name holds; `"_x.__y__"`, of underscores; `"é.ñ"` and `"日本.語"`, of letters past ASCII; `"a.b.c.d"`, of four parts; `b"x.y"`, a bytes literal; `"a.b" "c.d"`, two literals joined by the parser into `"a.bc.d"`; and `"p." "q"`, joined into `"p.q"`.
///
/// Expected behavior:
/// - the strings are exactly `a.b`, `_x.__y__`, `é.ñ`, `日本.語`, `a.b.c.d`, `a.bc.d` and `p.q`, each at the first character of its literal, the column counted in characters;
/// - the literal of one part, those with an empty part, a part that is no name, and the bytes literal are not kept.
#[test]
fn a_string_is_kept_where_its_value_is_two_or_more_names_joined_by_dots() {
    let source = "\"a.b\"\n\"a\"\n\"a..b\"\n\".a\"\n\"a.\"\n\"a.1b\"\n\"a.b c\"\n\"a.b-c\"\n\"_x.__y__\"\n\"é.ñ\"\nx = \"日本.語\"\n\"a.b.c.d\"\nb\"x.y\"\n\"a.b\" \"c.d\"\n\"p.\" \"q\"\n";

    let found = strings(source);

    assert_eq!(
        found,
        [
            string("a.b", 1, 1, vec![]),
            string("_x.__y__", 9, 1, vec![]),
            string("é.ñ", 10, 1, vec![]),
            string("日本.語", 11, 5, vec![]),
            string("a.b.c.d", 12, 1, vec![]),
            string("a.bc.d", 14, 1, vec![]),
            string("p.q", 15, 1, vec![]),
        ]
    );
}

/// A string is kept wherever it is written, and a literal part of an f-string or a t-string is no string.
///
/// Scenario: a file whose dotted strings stand in a docstring; a decorator's argument; a parameter's annotation and its default; what a function returns; the body of a function, of a method and of a `lambda`; a field of an f-string and the format of a field; a pattern of a `case`, which stands where its `match` stands, and a class's keyword argument; a key of a dictionary; a comprehension's condition; and the subscript of a type alias's value. Beside them, `f"a.b{x}"`, `f"c.d"`, `t"e.f"` and `"g.h" f"i"`, an f-string whose first part is a plain literal.
///
/// Expected behavior:
/// - every dotted string written in code is kept, in the order written, each with the enclosure that its statement stands in: the body of `f` for the body's own, and none for a decorator, an annotation and a default, which stand where the `def` stands;
/// - nothing of the f-strings and the t-string is kept, not even a literal part written apart from the fields.
#[test]
fn a_string_is_kept_wherever_it_is_written_and_no_part_of_an_f_string_is_one() {
    let source = "\"\"\"mod.doc\"\"\"\n@d(\"in.decorator\")\ndef f(a: \"in.annotation\" = \"in.default\") -> \"in.returns\":\n    g = lambda: \"in.lambda\"\n    return f\"{x:{'in.format'}}{'in.field'}\"\nclass C(k=\"in.keyword\"):\n    def m(self):\n        match x:\n            case \"in.case\":\n                pass\ny = {\"in.key\": 1}\nz = [v for v in w if v == \"in.condition\"]\ntype T = dict[\"in.alias\", int]\nf\"a.b{x}\"\nf\"c.d\"\nt\"e.f\"\n\"g.h\" f\"i\"\n";

    let found = strings(source);

    let body = || vec![function("f")];
    assert_eq!(
        found,
        [
            string("mod.doc", 1, 1, vec![]),
            string("in.decorator", 2, 4, vec![]),
            string("in.annotation", 3, 10, vec![]),
            string("in.default", 3, 28, vec![]),
            string("in.returns", 3, 45, vec![]),
            string("in.lambda", 4, 17, body()),
            string("in.format", 5, 18, body()),
            string("in.field", 5, 32, body()),
            string("in.keyword", 6, 11, vec![]),
            string("in.case", 9, 18, vec![class("C"), method("m")]),
            string("in.key", 11, 6, vec![]),
            string("in.condition", 12, 27, vec![]),
            string("in.alias", 13, 15, vec![]),
        ]
    );
}

/// A string is kept once in each innermost enclosure, at the place where it is first written there.
///
/// Scenario: `"a.b"` written twice at the top, then in a function's body twice, then in an `if` inside that body, then at the top once more; and `"c.d"` once, after them.
///
/// Expected behavior:
/// - `a.b` is kept three times: at the top at its first place, in the body of `f` at its first place there, and in the `if` inside it;
/// - its other places are not kept, nor how many times it is written;
/// - `c.d` is kept once, after the strings of `a.b` that come before it.
#[test]
fn a_string_is_kept_once_in_each_innermost_enclosure_at_its_first_place() {
    let source = "x = \"a.b\"\ny = \"a.b\"\ndef f():\n    p = \"a.b\"\n    q = \"a.b\"\n    if p:\n        r = \"a.b\"\nz = \"a.b\"\nw = \"c.d\"\n";

    let found = strings(source);

    assert_eq!(
        found,
        [
            string("a.b", 1, 5, vec![]),
            string("a.b", 4, 9, vec![function("f")]),
            string("a.b", 7, 13, vec![function("f"), guard(Guard::If)]),
            string("c.d", 9, 5, vec![]),
        ]
    );
}

/// A string written in the type of an `except` clause is kept, where the clause stands.
///
/// Scenario: a file whose `try` has `except getattr(errors, "pkg.Error"):`, a type computed from a string.
///
/// Expected behavior:
/// - the strings are exactly `pkg.Error`, at the top, at the first character of its literal.
#[test]
fn a_string_in_the_type_of_an_except_clause_is_kept() {
    let source = "try:\n    pass\nexcept getattr(errors, \"pkg.Error\"):\n    pass\n";

    let found = strings(source);

    assert_eq!(found, [string("pkg.Error", 3, 24, vec![])]);
}

/// A string written in a mapping pattern or a class pattern is kept, a key and a value, a positional argument and a keyword argument, in the order written.
///
/// Scenario: a file's `match` has `case {"m.key": "m.value", "n.key": "n.value"}:`, a mapping of two pairs, and `case C("c.positional", k="c.keyword"):`.
///
/// Expected behavior:
/// - the strings are exactly `m.key`, `m.value`, `n.key`, `n.value`, `c.positional` and `c.keyword`, in that order, the first pair before the second, each at the first character of its literal, at the top, where the `match` stands.
#[test]
fn a_string_in_a_mapping_or_a_class_pattern_is_kept_in_the_order_written() {
    let source = "match x:\n    case {\"m.key\": \"m.value\", \"n.key\": \"n.value\"}:\n        pass\n    case C(\"c.positional\", k=\"c.keyword\"):\n        pass\n";

    let found = strings(source);

    assert_eq!(
        found,
        [
            string("m.key", 2, 11, vec![]),
            string("m.value", 2, 20, vec![]),
            string("n.key", 2, 31, vec![]),
            string("n.value", 2, 40, vec![]),
            string("c.positional", 4, 12, vec![]),
            string("c.keyword", 4, 30, vec![]),
        ]
    );
}
