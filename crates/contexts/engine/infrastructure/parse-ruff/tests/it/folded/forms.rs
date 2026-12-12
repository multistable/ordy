// SPDX-License-Identifier: MIT OR Apache-2.0
//! The forms that are folded, each to an operation of `ordy-fold`, and the
//! forms that are any string.

use super::{known, open, values};

/// A literal, `True`, `None` and an integer are the text that `str` gives them, and `+`, an f-string's plain field, `str` and a conditional fold what they make.
///
/// Scenario: a module binds `A = "pkg"` and then writes `A + ".mod"`; `f"{A}.{True}"`; `f"{A}.n{None}"`; `f"{A}.v{7}"`; `f"{A!s}.y"`; `str(A) + ".z"`; `(A if flag else "other") + ".w"`; and `f"{A}.big{99999999999999999999}"`, an integer past 64 bits.
///
/// Expected behavior:
/// - the values are `pkg.mod`, `pkg.True`, `pkg.nNone`, `pkg.v7`, `pkg.y`, `pkg.z`, the two strings `other.w` and `pkg.w` in order, and an open value of the prefix `pkg.big`;
/// - none starts with an anchor.
#[test]
fn literals_and_the_forms_that_join_them_fold_to_the_strings_that_they_make() {
    let source = "A = \"pkg\"\nA + \".mod\"\nf\"{A}.{True}\"\nf\"{A}.n{None}\"\nf\"{A}.v{7}\"\nf\"{A!s}.y\"\nstr(A) + \".z\"\n(A if flag else \"other\") + \".w\"\nf\"{A}.big{99999999999999999999}\"\n";

    let found = values(source);

    assert_eq!(
        found,
        [
            (None, known(&["pkg.mod"])),
            (None, known(&["pkg.True"])),
            (None, known(&["pkg.nNone"])),
            (None, known(&["pkg.v7"])),
            (None, known(&["pkg.y"])),
            (None, known(&["pkg.z"])),
            (None, known(&["other.w", "pkg.w"])),
            (None, open("pkg.big", "")),
        ]
    );
}

/// A field with a conversion other than `!s`, a format or `=` is any string, and so is a form that no operation computes.
///
/// Scenario: a module binds `A = "pkg"` and writes `f"x.{A!r}"`, `f"x.{A!a}"`, `f"x.{A:>4}"`, `f"x.{A=}"`, `f"x.{A[0]}"`, `f"x.{A.upper()}"`, `f"x.{A or 'b'}"`, `f"x.{1.5}"` and `f"x.{-1}"`; and `f"{A!r}.y"`, whose any string comes first.
///
/// Expected behavior:
/// - each of the first nine is the open value of the prefix `x.`, which is kept once, at the first;
/// - the last, any string followed by `.y`, is not kept: its prefix holds no dot.
#[test]
fn a_field_read_otherwise_than_str_reads_it_and_a_form_that_no_operation_computes_are_any_string() {
    let source = "A = \"pkg\"\nf\"x.{A!r}\"\nf\"x.{A!a}\"\nf\"x.{A:>4}\"\nf\"x.{A=}\"\nf\"x.{A[0]}\"\nf\"x.{A.upper()}\"\nf\"x.{A or 'b'}\"\nf\"x.{1.5}\"\nf\"x.{-1}\"\nf\"{A!r}.y\"\n";

    let found = values(source);

    assert_eq!(found, [(None, open("x.", ""))]);
}

/// A `+` with no string among its operands may be arithmetic, and is any string; one with a string on either side is a concatenation.
///
/// Scenario: a module binds `X = 1`, `Y = 2`, `P = "a."` and `Q = "b"`, and writes `f"pkg.{X + Y}"`, `f"{P + Q}"` and `"c." + (X + Y)`.
///
/// Expected behavior:
/// - `f"pkg.{X + Y}"` is the open value of the prefix `pkg.`, and not the string `pkg.12`;
/// - `f"{P + Q}"` is the string `a.b`;
/// - `"c." + (X + Y)` is the open value of the prefix `c.`.
#[test]
fn a_plus_with_no_string_among_its_operands_is_any_string() {
    let source =
        "X = 1\nY = 2\nP = \"a.\"\nQ = \"b\"\nf\"pkg.{X + Y}\"\nf\"{P + Q}\"\n\"c.\" + (X + Y)\n";

    let found = values(source);

    assert_eq!(
        found,
        [
            (None, open("pkg.", "")),
            (None, known(&["a.b"])),
            (None, open("c.", "")),
        ]
    );
}

/// `sep.join` folds a tuple or a list written in place, a starred item standing for any number of any strings, and any other argument is any string.
///
/// Scenario: a module binds `B = "b"` and writes `".".join(("a", B))`, `".".join(["c", "d", B])`, `".".join(())`, `".".join(parts)`, `".".join(("e", *rest))`, `"f.".join((x, "g"))` and `".".join(("h", "i"), extra)`.
///
/// Expected behavior:
/// - the first two are the strings `a.b` and `c.d.b`;
/// - the empty tuple gives the empty text, and the name that nothing binds and the call of two arguments any string, none of which is kept;
/// - `".".join(("e", *rest))` is `e` alone, which is not kept, or any string after `e.`, which is;
/// - `"f.".join((x, "g"))` is any string followed by `f.g`, which is not kept.
#[test]
fn a_join_folds_a_tuple_or_a_list_written_in_place() {
    let source = "B = \"b\"\n\".\".join((\"a\", B))\n\".\".join([\"c\", \"d\", B])\n\".\".join(())\n\".\".join(parts)\n\".\".join((\"e\", *rest))\n\"f.\".join((x, \"g\"))\n\".\".join((\"h\", \"i\"), extra)\n";

    let found = values(source);

    assert_eq!(
        found,
        [
            (None, known(&["a.b"])),
            (None, known(&["c.d.b"])),
            (None, open("e.", ""))
        ]
    );
}

/// `str` folds its argument only where it is the builtin, and `os.path.join` is never folded.
///
/// Scenario: a module writes `str("a") + ".b"`, then a function that binds its own `str` and writes `str("c") + ".d"` in it, and then `os.path.join("e", "f") + ".g"` and `"h." + os.path.join("i", "j")`.
///
/// Expected behavior:
/// - `str("a") + ".b"` is the string `a.b`;
/// - in the function, the call of its own `str` is any string, and `str("c") + ".d"` is not kept;
/// - `os.path.join` is any string: the first is not kept, and the second is the open value of the prefix `h.`.
#[test]
fn str_folds_only_where_it_is_the_builtin_and_a_path_is_never_folded() {
    let source = "str(\"a\") + \".b\"\ndef f(str):\n    str(\"c\") + \".d\"\nos.path.join(\"e\", \"f\") + \".g\"\n\"h.\" + os.path.join(\"i\", \"j\")\n";

    let found = values(source);

    assert_eq!(found, [(None, known(&["a.b"])), (None, open("h.", ""))]);
}
