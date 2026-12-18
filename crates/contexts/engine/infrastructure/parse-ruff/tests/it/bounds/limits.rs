// SPDX-License-Identifier: MIT OR Apache-2.0
//! The bound on nesting: a statement at the bound is read, and one past it
//! is left out with a cap at its line, the reading going on after it. Each source is built to a depth
//! that its test states, counted as `src/syntax/depth.rs` counts it, in
//! units: two for each indentation that a line of the statement is written
//! with; four for a bracket that is open, and one for each closed since the
//! last comma of its level; five for a field of an f-string; one for an
//! operator that takes an operand, for `if`, `not` and `await`; two for
//! `async`; three for `lambda` and for `yield`. What the parser reads in a
//! loop weighs nothing.

use std::num::NonZeroU32;

use facts::{Cap, Facts, Guard, Imported, ParseStatus};
use ordy_parse_ruff::DEPTH;

use crate::given::{guard, import, imports, module, read};

/// One text that a test writes with so many levels, the most levels that
/// the bound admits, and the modules read of it with one level more.
type Member = (fn(usize) -> String, usize, &'static [&'static str]);

/// Returns the cap of a file whose statement on `line` nests past the bound.
pub(super) fn capped(line: u32) -> Vec<Cap> {
    vec![Cap::Depth {
        bound: 4_096,
        line: NonZeroU32::new(line).unwrap_or(NonZeroU32::MIN),
    }]
}

/// Returns a file of three statements: `import before` on line 1, then
/// `statement`, which ends in a line end, then `import after`.
pub(super) fn between(statement: &str) -> String {
    format!("import before\n{statement}import after\n")
}

/// Returns `levels` nested `if x:` blocks, each indented one space more
/// than the one around it, the innermost holding `import deep`: a statement
/// written with `levels` indentations, so `levels` times two deep at its
/// innermost line.
pub(super) fn blocks(levels: usize) -> String {
    let mut text = String::new();
    for level in 0..levels {
        text.push_str(&" ".repeat(level));
        text.push_str("if x:\n");
    }
    text.push_str(&" ".repeat(levels));
    text.push_str("import deep\n");
    text
}

/// Returns the caps of `facts`, and the modules that its imports name.
pub(super) fn found(facts: &Facts) -> (Vec<Cap>, Vec<String>) {
    let modules = facts
        .imports
        .iter()
        .filter_map(|import| match &import.imported {
            Imported::Module { module, .. } => Some(module.clone()),
            Imported::Name { .. } | Imported::Star { .. } => None,
        })
        .collect();
    (facts.header.caps.clone(), modules)
}

/// Returns `names` as owned texts.
pub(super) fn modules(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// The bound on nesting is 4,096 units.
///
/// Scenario: the crate's constant is read.
///
/// Expected behavior:
/// - `DEPTH` is 4,096, the number that every other test of this file builds its sources to.
#[test]
fn the_bound_on_nesting_is_4096_units() {
    let bound = DEPTH;

    assert_eq!(bound, 4_096);
}

/// A statement under as many blocks as the bound admits is read, and one block more is left out with a cap at the statement's line.
///
/// Scenario: two files of three statements: `import before`, then nested `if x:` blocks around `import deep`, starting on line 2, then `import after`. The first has 2,048 blocks, each written with an indentation of its own, 4,096 deep at the innermost line; the second has 2,049 blocks, 4,098 deep.
///
/// Expected behavior:
/// - the first file hits no cap, and its three imports are read, the middle one in 2,048 guards, at line 2,050 and column 2,049;
/// - the second file has one cap, of bound 4,096, at line 2, where the statement that is too deep starts;
/// - of the second file, `import before` and `import after` are read: the deep statement alone is not in the facts;
/// - both files are valid: the statement left out is blank to the parser.
#[test]
fn a_statement_at_the_bound_is_read_and_one_block_more_is_a_cap_at_its_line() {
    let at_bound = read(&between(&blocks(2_048)));
    let past = read(&between(&blocks(2_049)));

    assert_eq!(
        found(&at_bound),
        (vec![], modules(&["before", "deep", "after"]))
    );
    assert_eq!(
        imports(&at_bound).get(1),
        Some(&import(
            module("deep"),
            2_050,
            2_049,
            vec![guard(Guard::If); 2_048]
        ))
    );
    assert_eq!(found(&past), (capped(2), modules(&["before", "after"])));
    assert_eq!(
        (at_bound.header.parse, past.header.parse),
        (ParseStatus::Valid, ParseStatus::Valid)
    );
}

/// One way of nesting an expression: its name, the most levels of it that a
/// statement at the bound holds, and the statement of so many levels, on
/// one line that ends in a line end.
type Way = (&'static str, usize, fn(usize) -> String);

/// Each way of nesting an expression, with the levels that the bound
/// admits. A bracket inside a bracket counts four, so 1,024 fit; an
/// operator counts one, so 4,096 fit; a call of a call counts one once it
/// is closed, and its last bracket three more while it is open, so 4,093
/// fit; a `lambda` counts three, so 1,365 fit; a conditional expression
/// counts one, for its `if`, so 4,096 fit; an assignment expression with
/// its bracket, and an f-string or a t-string with its field, count five,
/// so 819 fit; `async` counts two, so 2,048 fit; and a `yield` counts
/// three, in a function whose one indentation counts two, so 1,364 fit.
pub(super) const WAYS: [Way; 20] = [
    ("parentheses", 1_024, |levels| {
        format!("{}0{}\n", "(".repeat(levels), ")".repeat(levels))
    }),
    ("square brackets", 1_024, |levels| {
        format!("{}{}\n", "[".repeat(levels), "]".repeat(levels))
    }),
    ("braces", 1_024, |levels| {
        format!("{}0{}\n", "{".repeat(levels), "}".repeat(levels))
    }),
    ("a call inside a call", 1_024, |levels| {
        format!("{}{}\n", "f(".repeat(levels), ")".repeat(levels))
    }),
    ("a subscript inside a subscript", 1_024, |levels| {
        format!("{}0{}\n", "a[".repeat(levels), "]".repeat(levels))
    }),
    ("a dict inside a dict", 1_024, |levels| {
        format!("{}0{}\n", "{0: ".repeat(levels), "}".repeat(levels))
    }),
    ("not", 4_096, |levels| {
        format!("{}a\n", "not ".repeat(levels))
    }),
    ("a minus sign", 4_096, |levels| {
        format!("{}a\n", "-".repeat(levels))
    }),
    ("await", 4_096, |levels| {
        format!("{}a\n", "await ".repeat(levels))
    }),
    ("plus", 4_096, |levels| {
        format!("{}a\n", "a + ".repeat(levels))
    }),
    ("power", 4_096, |levels| {
        format!("{}a\n", "a ** ".repeat(levels))
    }),
    ("an attribute of an attribute", 4_096, |levels| {
        format!("a{}\n", ".b".repeat(levels))
    }),
    ("a conditional expression", 4_096, |levels| {
        format!("{}c\n", "a if b else ".repeat(levels))
    }),
    ("a call of a call", 4_093, |levels| {
        format!("a{}\n", "()".repeat(levels))
    }),
    ("a subscript of a subscript", 4_093, |levels| {
        format!("a{}\n", "[0]".repeat(levels))
    }),
    ("lambda", 1_365, |levels| {
        format!("{}0\n", "lambda: ".repeat(levels))
    }),
    ("an assignment expression", 819, |levels| {
        format!("{}0{}\n", "(y := ".repeat(levels), ")".repeat(levels))
    }),
    ("an f-string", 819, |levels| {
        format!("{}x{}\n", "f\"{".repeat(levels), "}\"".repeat(levels))
    }),
    ("a t-string", 819, |levels| {
        format!("{}x{}\n", "t\"{".repeat(levels), "}\"".repeat(levels))
    }),
    ("async", 2_048, |levels| {
        format!("{}pass\n", "async ".repeat(levels))
    }),
];

/// Each way of nesting an expression is read at the bound, and is a cap one level past it.
///
/// Scenario: the members are twenty ways of nesting, each written as the middle statement of two files, between `import before` and `import after`: with the most levels that the bound admits, and with one level more. Parentheses, square brackets, braces, a call inside a call, a subscript inside a subscript and a dict inside a dict: 1,024 levels and 1,025. `not`, a minus sign, `await`, `+`, `**`, an attribute of an attribute and a conditional expression: 4,096 and 4,097. A call of a call and a subscript of a subscript: 4,093 and 4,094. A `lambda`: 1,365 and 1,366. An assignment expression, an f-string and a t-string: 819 and 820. `async` before `async`: 2,048 and 2,049.
///
/// Expected behavior:
/// - with the most levels that the bound admits, each file hits no cap, and `before` and `after` are both read;
/// - with one level more, each file has one cap, of bound 4,096, at line 2, and `before` and `after` are read.
#[test]
fn each_way_of_nesting_an_expression_is_read_at_the_bound_and_a_cap_one_past_it() {
    for (way, levels, statement) in WAYS {
        let at_bound = read(&between(&statement(levels)));
        let past = read(&between(&statement(levels + 1)));

        assert_eq!(
            found(&at_bound),
            (vec![], modules(&["before", "after"])),
            "{way}"
        );
        assert_eq!(
            found(&past),
            (capped(2), modules(&["before", "after"])),
            "{way}"
        );
    }
}

/// A `yield` before a `yield` is read at the bound, and is a cap one past it.
///
/// Scenario: two files whose second statement is a function of one line, `x = yield yield … a`, the line written with one indentation, which counts two, and each `yield` three: with 1,364 of them, 4,094 deep, and with 1,365, 4,097 deep.
///
/// Expected behavior:
/// - the first file hits no cap, and `before` and `after` are both read;
/// - the second file has one cap, of bound 4,096, at line 2, and `before` and `after` are read.
#[test]
fn a_yield_before_a_yield_is_read_at_the_bound_and_a_cap_one_past_it() {
    let yields = |levels: usize| format!("def f():\n    x = {}a\n", "yield ".repeat(levels));

    let at_bound = read(&between(&yields(1_364)));
    let past = read(&between(&yields(1_365)));

    assert_eq!(found(&at_bound), (vec![], modules(&["before", "after"])));
    assert_eq!(found(&past), (capped(2), modules(&["before", "after"])));
}

/// What the parser reads in a loop weighs nothing: a long flat statement is read whole.
///
/// Scenario: a file holds, between `import before` and `import after`, sixteen statements that are each long and flat, with more parts than the bound has units: an assignment to 5,000 targets, `a = a = … 1`; 5,000 names joined by `or`, and 5,000 by `and`; a comparison of 5,000 names; `from m import` and `import` of 5,000 names with no parentheses; `del` and `global` of 5,000 names; a `lambda` of 5,000 parameters; a function that returns 5,000 names; a list of 5,000 items `a + a`; a call with 5,000 such arguments; 5,000 statements `a + a` on one line, apart by semicolons; an `if` with 5,000 `elif` clauses; a `lambda` with 5,000 statements `a.b` after it, one to a line, each of which starts its count again; and a function that holds 5,000 sums `a + a` apart by commas on the line after a `yield`, and 5,000 more after a `yield` and a semicolon, where the `yield` before takes the commas of its own statement and of no other. A sum of 800 terms, which counts 799, stands among them.
///
/// Expected behavior:
/// - the file hits no cap;
/// - 5,002 imports of a module are read: `before`, the 5,000 of the long `import`, and `after`.
#[test]
fn what_the_parser_reads_in_a_loop_weighs_nothing() {
    let names = "a, ".repeat(4_999);
    let sums = "a + a, ".repeat(5_000);
    let statements = [
        format!("{}1\n", "a = ".repeat(5_000)),
        format!("x = {}a\n", "a or ".repeat(4_999)),
        format!("x = {}a\n", "a and ".repeat(4_999)),
        format!("x = {}a\n", "a < ".repeat(4_999)),
        format!("from m import {names}a\n"),
        format!("import {names}a\n"),
        format!("del {names}a\n"),
        format!("global {names}a\n"),
        format!("f = lambda {names}a: 0\n"),
        format!("def f():\n    return {names}a\n"),
        format!("x = {}a\n", "a + ".repeat(799)),
        format!("x = [{}]\n", "a + a, ".repeat(5_000)),
        format!("f({})\n", "a + a, ".repeat(5_000)),
        format!("{}a\n", "a + a; ".repeat(5_000)),
        format!("if x:\n    pass\n{}", "elif x:\n    pass\n".repeat(5_000)),
        format!("f = lambda: 0\n{}", "a.b\n".repeat(5_000)),
        format!("def g():\n    yield a\n    x = {sums}a\n    yield a; y = {sums}a\n"),
    ];

    let facts = read(&between(&statements.concat()));

    let (caps, read_modules) = found(&facts);
    assert_eq!(caps, []);
    assert_eq!(read_modules.len(), 5_002);
    assert_eq!(
        (read_modules.first(), read_modules.last()),
        (Some(&"before".to_owned()), Some(&"after".to_owned()))
    );
}

/// What stands beside what came before it is not nested in it: strings and fields side by side are read whole.
///
/// Scenario: a file holds, between `import before` and `import after`, four kinds of statement, each with more parts than the bound has units: 5,000 string literals side by side in parentheses; an f-string of 5,000 fields; a call of 5,000 f-strings side by side; and 5,000 blocks `if x:` of one line each, one after the other.
///
/// Expected behavior:
/// - the file hits no cap;
/// - `before` and `after` are both read.
#[test]
fn what_stands_beside_what_came_before_it_is_not_nested_in_it() {
    let statements = [
        format!("x = ({})\n", "\"s\" ".repeat(5_000)),
        format!("x = f\"{}\"\n", "{a}".repeat(5_000)),
        format!("f({})\n", "f\"{a}\" ".repeat(5_000)),
        "if x:\n    y = 1\n".repeat(5_000),
    ];

    let facts = read(&between(&statements.concat()));

    assert_eq!(found(&facts), (vec![], modules(&["before", "after"])));
}

/// A comma that is taken into what is being read starts no count again: between a `lambda` and its colon, and after `yield`.
///
/// Scenario: the members are two files whose second statement nests 1,400 levels through commas: `lambda a, b:` 1,400 times before `0`, where each comma stands among a lambda's parameters; and, in a function, `yield a,` 1,400 times before `a`, where each comma is taken into the tuple that the `yield` before it gives. Each level counts three: 4,200, past the bound.
///
/// Expected behavior:
/// - each file has one cap, of bound 4,096, at line 2, where the statement starts;
/// - of each file, `before` and `after` are read.
#[test]
fn a_comma_taken_into_what_is_being_read_starts_no_count_again() {
    let lambdas = format!("x = {}0\n", "lambda a, b: ".repeat(1_400));
    let yields = format!("def f():\n    x = {}a\n", "yield a, ".repeat(1_400));

    let read_files = [lambdas, yields].map(|statement| read(&between(&statement)));

    for facts in &read_files {
        assert_eq!(found(facts), (capped(2), modules(&["before", "after"])));
    }
}

/// Each indentation that a line inside a bracket is written with counts as a block does, since the parser reads such lines as blocks where it takes the bracket for unclosed.
///
/// Scenario: two files whose second statement is `x = (`, then lines of `a,` that are each indented one space more than the line before, then `)`. The open bracket counts four, and each such line two. The first has 2,046 lines, 4,096 deep at the last; the second has 2,047, 4,098 deep.
///
/// Expected behavior:
/// - the first file hits no cap, and `before` and `after` are both read;
/// - the second file has one cap, of bound 4,096, at line 2, and `before` and `after` are read.
#[test]
fn each_indentation_of_a_line_inside_a_bracket_counts_as_a_block_does() {
    let stairs = |lines: usize| {
        let mut text = String::from("x = (\n");
        for line in 1..=lines {
            text.push_str(&" ".repeat(line));
            text.push_str("a,\n");
        }
        text.push_str(")\n");
        text
    };

    let at_bound = read(&between(&stairs(2_046)));
    let past = read(&between(&stairs(2_047)));

    assert_eq!(found(&at_bound), (vec![], modules(&["before", "after"])));
    assert_eq!(found(&past), (capped(2), modules(&["before", "after"])));
}

/// The statement left out is the whole statement at the top that is too deep: its decorators and its clauses are its own.
///
/// Scenario: the members are five files that each open with `import before` and hold, from line 2, a statement at the top with a part 1,025 parentheses deep in a block, 4,102 deep, and then `import after`: a `def` under a decorator, deep in its body; a `try` that imports `inside` and is deep in its `except`; a `try` that is deep in its `finally`; an `if` that is deep in its `elif`; and an `if` that is deep in its `else`.
///
/// Expected behavior:
/// - each file has one cap, of bound 4,096, at line 2: the line of the decorator, of the `try` and of the `if`, and not that of the `def` or of the clause;
/// - of each file, `before` and `after` are read: the import inside the `try` is left out with its statement;
/// - each file is valid: the statement left out, its decorators and clauses with it, is blank to the parser.
#[test]
fn a_statement_left_out_is_the_whole_statement_at_the_top_that_is_too_deep() {
    let deep = format!("    {}0{}\n", "(".repeat(1_025), ")".repeat(1_025));
    let statements = [
        format!("@decorator\ndef f():\n{deep}"),
        format!("try:\n    import inside\nexcept E:\n{deep}"),
        format!("try:\n    pass\nfinally:\n{deep}"),
        format!("if a:\n    pass\nelif b:\n{deep}"),
        format!("if a:\n    pass\nelse:\n{deep}"),
    ];

    let read_files = statements.map(|statement| read(&between(&statement)));

    for facts in &read_files {
        assert_eq!(found(facts), (capped(2), modules(&["before", "after"])));
        assert_eq!(facts.header.parse, ParseStatus::Valid);
    }
}

/// A text that is not well formed is weighed from the start of the statement at the top that holds its first such place, and a line whose indentation the lexer refuses starts no statement of its own.
///
/// Scenario: the members are two files that each open with `import before` and end with `import after`. In the first, line 2 is `$`, which is no token, alone at the start of its line, and line 3 assigns 5,000 `not` before a name. In the second, line 2 is `if a:`, line 3 is indented eight spaces, and line 4 goes back to four spaces, an indentation that no line before it has, and assigns 5,000 `not` before a name.
///
/// Expected behavior:
/// - the first file has one cap, of bound 4,096, at line 2, where `$` starts a statement of its own, and `before` alone is read;
/// - the second file has one cap at line 2, the line of the `if` that the refused line stands in, and not at line 4; `before` alone is read.
#[test]
fn a_text_that_is_not_well_formed_is_weighed_from_the_statement_that_holds_the_place() {
    let deep = format!("{}a\n", "not ".repeat(5_000));
    let refused = format!("$\nx = {deep}");
    let dedented = format!("if a:\n        b\n    c = {deep}");

    let read_files = [refused, dedented].map(|statement| read(&between(&statement)));

    for facts in &read_files {
        assert_eq!(found(facts), (capped(2), modules(&["before"])));
    }
}

/// The indentation of a file's own first line counts two, as any other line's does, in a text well formed and in one that is not.
///
/// Scenario: the members are five texts whose first line is indented, then `import after`, each with the most levels that the bound admits beside the indentation and with one more: `x = ` and parentheses around `0`, indented one space, 1,023 and 1,024 of them, each four; the same after a byte order mark; and three that are not well formed, whose first line is ` )`, which closes nothing, and whose next line is `x = ` and `not` before `a`, 4,094 and 4,095 of them, each one: as it is, after a byte order mark, and with a backslash and a line end before the space, which continue the first line's indentation, so that the line end inside it starts no line.
///
/// Expected behavior:
/// - with the most levels, the file hits no cap, and `after` is read;
/// - with one more, the file has one cap, of bound 4,096, at line 1: of the two that are well formed, the first line is left out and `after` is read; of the three that are not, the rest of the file is left out with it, and nothing is read.
#[test]
fn the_indentation_of_a_file_s_own_first_line_counts_two() {
    let members: [Member; 5] = [
        (
            |levels| format!(" x = {}0{}\n", "(".repeat(levels), ")".repeat(levels)),
            1_023,
            &["after"],
        ),
        (
            |levels| {
                format!(
                    "\u{feff} x = {}0{}\n",
                    "(".repeat(levels),
                    ")".repeat(levels)
                )
            },
            1_023,
            &["after"],
        ),
        (
            |levels| format!(" )\nx = {}a\n", "not ".repeat(levels)),
            4_094,
            &[],
        ),
        (
            |levels| format!("\u{feff} )\nx = {}a\n", "not ".repeat(levels)),
            4_094,
            &[],
        ),
        (
            |levels| format!("\\\n )\nx = {}a\n", "not ".repeat(levels)),
            4_094,
            &[],
        ),
    ];

    for (first, most, past_read) in members {
        let at_bound = read(&format!("{}import after\n", first(most)));
        let past = read(&format!("{}import after\n", first(most + 1)));

        assert_eq!(found(&at_bound), (vec![], modules(&["after"])), "{most}");
        assert_eq!(found(&past), (capped(1), modules(past_read)), "{most}");
    }
}
