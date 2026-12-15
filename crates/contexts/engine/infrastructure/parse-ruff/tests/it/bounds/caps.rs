// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a cap leaves out: each statement at the top past the bound, alone,
//! from its start to the start of the next statement at the top, with a cap
//! at its line; the reading goes on after it, and every place after it is
//! where the file has it. From the first place that is not well formed, the
//! rest of the file is one statement, as `src/syntax/depth.rs` says.

use facts::{Cap, Change, Extent, Guard, Names, ParseStatus};

use super::limits::{blocks, capped, found, modules};
use crate::given::{at, extracted, function, guard, import, imports, module, read, stands};

/// Returns a cap of the bound, 4,096, at each of `lines`.
fn caps(lines: &[u32]) -> Vec<Cap> {
    lines
        .iter()
        .map(|line| Cap::Depth {
            bound: 4_096,
            line: std::num::NonZeroU32::new(*line).unwrap_or(std::num::NonZeroU32::MIN),
        })
        .collect()
}

/// Returns a statement of one line that nests 1,025 parentheses deep, 4,100 units, past the bound.
fn deep(before: &str) -> String {
    format!("{before}{}0{}\n", "(".repeat(1_025), ")".repeat(1_025))
}

/// Each statement past the bound is left out alone, with a cap at its line, and every statement after it is read where it stands.
///
/// Scenario: a file of six lines: `import before`; on lines 2 and 3 an assignment of a string of 5,000 `é`, two bytes each, beside 1,024 parentheses, inside one more, 4,100 units; `import middle` on line 4; on line 5 an assignment that nests 1,025 parentheses; and `import after` on line 6.
///
/// Expected behavior:
/// - the file has two caps, of bound 4,096, at line 2 and at line 5, in that order;
/// - `before`, `middle` and `after` are read, each at column 1 of its own line, 1, 4 and 6;
/// - the file is valid: each statement left out is blank to the parser.
#[test]
fn each_statement_past_the_bound_is_left_out_alone_and_the_reading_goes_on() {
    let source = format!(
        "import before\nx = (\"{}\",\n{}0{})\nimport middle\n{}import after\n",
        "é".repeat(5_000),
        "(".repeat(1_024),
        ")".repeat(1_024),
        deep("y = ")
    );

    let facts = extracted(source.as_bytes());

    assert_eq!(facts.header.caps, caps(&[2, 5]));
    assert_eq!(
        imports(&facts),
        [
            import(module("before"), 1, 1, vec![]),
            import(module("middle"), 4, 1, vec![]),
            import(module("after"), 6, 1, vec![]),
        ]
    );
    assert_eq!(facts.header.parse, ParseStatus::Valid);
}

/// The last statement of a file is left out with a cap at its line where it passes the bound, and what stands before it is read.
///
/// Scenario: a file holds `import before` and then a statement that nests 1,025 parentheses, the last of the file.
///
/// Expected behavior:
/// - the file has one cap, of bound 4,096, at line 2;
/// - `before` is read.
#[test]
fn the_last_statement_past_the_bound_is_left_out_with_a_cap() {
    let source = format!("import before\n{}", deep("x = "));

    let facts = extracted(source.as_bytes());

    assert_eq!(found(&facts), (caps(&[2]), modules(&["before"])));
}

/// After a statement left out, a text that is not well formed is read where it could not pass the bound, and left out to the end of the file where it could.
///
/// Scenario: two files that open with `import before`, a statement that nests 1,025 parentheses on line 2, and `import middle` on line 3, and then hold a line `)`, which closes nothing and makes the rest not well formed: in the first, `import after` follows it; in the second, `x = ` and 5,000 `not` before `a`, then `import after`.
///
/// Expected behavior:
/// - the first file has one cap, at line 2, and `before`, `middle` and `after` are read;
/// - the second has two caps, at line 2 and at line 4, where the rest of the file is left out, and `before` and `middle` are read.
#[test]
fn a_text_not_well_formed_after_a_statement_left_out_is_weighed_on_its_own() {
    let opening = format!("import before\n{}import middle\n)\n", deep("x = "));
    let light = format!("{opening}import after\n");
    let heavy = format!("{opening}x = {}a\nimport after\n", "not ".repeat(5_000));

    let read_light = extracted(light.as_bytes());
    let read_heavy = extracted(heavy.as_bytes());

    assert_eq!(
        found(&read_light),
        (caps(&[2]), modules(&["before", "middle", "after"]))
    );
    assert_eq!(
        found(&read_heavy),
        (caps(&[2, 4]), modules(&["before", "middle"]))
    );
}

/// The place of a statement read after one left out is where the file has it, its columns counted in characters.
///
/// Scenario: a file whose first statement nests 1,025 parentheses around a string of 1,000 `é`, and whose second line is `x = "é"; import after`, an import after a string of one character of two bytes.
///
/// Expected behavior:
/// - the file has one cap, at line 1;
/// - `after` is read at line 2, column 10, the tenth character of its line.
#[test]
fn a_place_after_a_statement_left_out_is_where_the_file_has_it() {
    let source = format!(
        "{}\"{}\"{}\nx = \"é\"; import after\n",
        "(".repeat(1_025),
        "é".repeat(1_000),
        ")".repeat(1_025)
    );

    let facts = extracted(source.as_bytes());

    assert_eq!(facts.header.caps, caps(&[1]));
    assert_eq!(imports(&facts), [import(module("after"), 2, 10, vec![])]);
}

/// The lines of a statement left out are kept as the file ends them, so that a line after it is where the file has it, whichever line ends the file writes.
///
/// Scenario: two files of `import before`, a statement that nests 1,025 parentheses, and `import after`. In the first, every line ends with a carriage return and a line feed, and the statement spans two lines, its outer parenthesis open across the first line end. In the second, every line ends with a bare carriage return.
///
/// Expected behavior:
/// - the first file has one cap, at line 2, and reads `before` at line 1 and `after` at line 4;
/// - the second has one cap, at line 2, and reads `before` at line 1 and `after` at line 3.
#[test]
fn the_lines_of_a_statement_left_out_are_kept_as_the_file_ends_them() {
    let fed = format!(
        "import before\r\nx = (\r\n{}0{})\r\nimport after\r\n",
        "(".repeat(1_024),
        ")".repeat(1_024)
    );
    let returned = format!("import before\r{}\rimport after\r", deep("x = ").trim_end());

    let read_fed = extracted(fed.as_bytes());
    let read_returned = extracted(returned.as_bytes());

    assert_eq!(read_fed.header.caps, caps(&[2]));
    assert_eq!(
        imports(&read_fed),
        [
            import(module("before"), 1, 1, vec![]),
            import(module("after"), 4, 1, vec![]),
        ]
    );
    assert_eq!(read_returned.header.caps, caps(&[2]));
    assert_eq!(
        imports(&read_returned),
        [
            import(module("before"), 1, 1, vec![]),
            import(module("after"), 3, 1, vec![]),
        ]
    );
}

/// A line whose indentation the lexer refuses stays in the statement left out that holds it.
///
/// Scenario: three files hold `import before`; then, from line 2, an `if` whose body nests 1,025 parentheses on line 3, holds a deeper line, and then a line indented six spaces, an indentation that no line before it has, that assigns `z`; then `import after`. In the second, a backslash and a line end stand before the six spaces, which continue the line's indentation; in the third, a form feed, which an indentation holds too.
///
/// Expected behavior:
/// - each file has one cap, at line 2;
/// - of each, `before` and `after` are read, and no definition: the assignment to `z` is left out with the `if`.
#[test]
fn a_line_whose_indentation_is_refused_stays_in_the_statement_left_out() {
    let files = ["", "\\\n", "\x0c"].map(|continued| {
        format!(
            "import before\nif a:\n{}        b\n{continued}      z = 1\nimport after\n",
            deep("    x = ")
        )
    });

    for source in &files {
        let facts = extracted(source.as_bytes());

        assert_eq!(
            found(&facts),
            (caps(&[2]), modules(&["before", "after"])),
            "{:?}",
            source.get(source.len() - 30..)
        );
        assert_eq!(
            facts.definitions,
            [],
            "{:?}",
            source.get(source.len() - 30..)
        );
    }
}

/// Nesting far past the bound is answered at once, with a cap, and never read by the parser.
///
/// Scenario: the members are six files whose first statement nests far past the bound: 100,000 parentheses; 100,000 `not`; 100,000 `+`; 100,000 calls of a call; 3,000 blocks, each indented one space more than the last; and a square bracket that is never closed, with 3,000 such blocks written inside it, which the parser reads as blocks once it gives the bracket up.
///
/// Expected behavior:
/// - each file has one cap, of bound 4,096, at line 1;
/// - none holds an import or a definition, and none is read past its first line, so none has a place that the grammar refuses.
#[test]
fn nesting_far_past_the_bound_is_answered_with_a_cap() {
    let far = 100_000;
    let files = [
        format!("{}0{}\n", "(".repeat(far), ")".repeat(far)),
        format!("{}a\n", "not ".repeat(far)),
        format!("{}a\n", "a + ".repeat(far)),
        format!("a{}\n", "()".repeat(far)),
        blocks(3_000),
        format!("x = [\n{}", blocks(3_000)),
    ];

    let read_files = files.map(|file| read(&file));

    for facts in &read_files {
        assert_eq!(facts.header.caps, capped(1));
        assert_eq!(
            (
                &facts.header.parse,
                facts.imports.len(),
                facts.definitions.len()
            ),
            (&ParseStatus::Valid, 0, 0)
        );
    }
}

/// A statement left out ends every spelling of `TYPE_CHECKING` in the module's scope, as a statement that may bind any name would, and the import written again gives it back.
///
/// Scenario: the members are six files, each with a statement that nests 1,025 parentheses, `D`, and then `import d` under a test: a `try` that imports the name from `typing` and, in its `except ImportError`, assigns it `False` and holds `D` on the same line, before `if TYPE_CHECKING:`; the name imported from `typing`, then `TYPE_CHECKING = bool(D)`, before `if TYPE_CHECKING:`; `typing` imported, then `D`, before `if typing.TYPE_CHECKING:`; the same with `typing_extensions`; the name imported, then `D`, then a function that imports the name from `typing` in its own body before its test; and the name imported, then `D`, then the import written again, before `if TYPE_CHECKING:`.
///
/// Expected behavior:
/// - in the first four, `d` stands in one guard, an `if`: its statement is read as one that runs;
/// - in the fifth, `d` stands in the function and `TypeChecking`: the function's own import gives its own spelling;
/// - in the sixth, `d` stands in `TypeChecking`.
#[test]
fn a_statement_left_out_ends_every_spelling_of_type_checking_in_the_module() {
    let d = deep("x = ");
    let deep_value = format!("({}0{})", "(".repeat(1_024), ")".repeat(1_024));
    let members = [
        (
            format!(
                "try:\n    from typing import TYPE_CHECKING\nexcept ImportError:\n    TYPE_CHECKING = False; {d}if TYPE_CHECKING:\n    import d\n"
            ),
            vec![guard(Guard::If)],
        ),
        (
            format!(
                "from typing import TYPE_CHECKING\nTYPE_CHECKING = bool{deep_value}\nif TYPE_CHECKING:\n    import d\n"
            ),
            vec![guard(Guard::If)],
        ),
        (
            format!("import typing\n{d}if typing.TYPE_CHECKING:\n    import d\n"),
            vec![guard(Guard::If)],
        ),
        (
            format!(
                "import typing_extensions\n{d}if typing_extensions.TYPE_CHECKING:\n    import d\n"
            ),
            vec![guard(Guard::If)],
        ),
        (
            format!(
                "from typing import TYPE_CHECKING\n{d}def f():\n    from typing import TYPE_CHECKING\n    if TYPE_CHECKING:\n        import d\n"
            ),
            vec![function("f"), guard(Guard::TypeChecking)],
        ),
        (
            format!(
                "from typing import TYPE_CHECKING\n{d}from typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    import d\n"
            ),
            vec![guard(Guard::TypeChecking)],
        ),
    ];

    for (source, expected) in &members {
        let stood: Vec<_> = stands(&extracted(source.as_bytes()))
            .into_iter()
            .filter(|(name, _)| name == "d")
            .collect();
        assert_eq!(
            stood,
            [("d".to_owned(), expected.clone())],
            "{:?}",
            source.get(..40)
        );
    }
}

/// A statement left out sets both lists of names, where it stands, to names that the text does not give.
///
/// Scenario: two files set `__all__` to `["a"]` on line 1 and `__lazy_modules__` to `{"b"}` on line 2, and hold on line 3 a statement that nests 1,025 parentheses. In the first, `__all__ += ["c"]` follows on line 4. In the second, a line `)` follows, which closes nothing, then `x = ` and 5,000 `not` before `a`, so that the rest of the file is left out from line 4.
///
/// Expected behavior:
/// - in the first, `__all__` is set to `a`, whole, at line 1, set to no literal, in part, at line 3, and extended with `c`, whole, at line 4; `__lazy_modules__` is set to `b` at line 2 and to no literal, in part, at line 3;
/// - in the second, each list is set in part at line 3 and at line 4, after what lines 1 and 2 set.
#[test]
fn a_statement_left_out_sets_both_name_lists_in_part_where_it_stands() {
    let opening = format!(
        "__all__ = [\"a\"]\n__lazy_modules__ = {{\"b\"}}\n{}",
        deep("x = ")
    );
    let middle = format!("{opening}__all__ += [\"c\"]\n");
    let tail = format!("{opening})\nx = {}a\n", "not ".repeat(5_000));
    let names = |line, change, names: &[&str], extent| Names {
        place: at(line, 1),
        guards: Vec::new(),
        change,
        names: names.iter().map(|name| (*name).to_owned()).collect(),
        extent,
    };
    let unknown = |line| names(line, Change::Sets, &[], Extent::Partial);

    let read_middle = extracted(middle.as_bytes());
    let read_tail = extracted(tail.as_bytes());

    assert_eq!(
        read_middle.all,
        [
            names(1, Change::Sets, &["a"], Extent::Whole),
            unknown(3),
            names(4, Change::Extends, &["c"], Extent::Whole),
        ]
    );
    assert_eq!(
        read_middle.lazy_modules,
        [names(2, Change::Sets, &["b"], Extent::Whole), unknown(3)]
    );
    assert_eq!(
        read_tail.all,
        [
            names(1, Change::Sets, &["a"], Extent::Whole),
            unknown(3),
            unknown(4)
        ]
    );
    assert_eq!(
        read_tail.lazy_modules,
        [
            names(2, Change::Sets, &["b"], Extent::Whole),
            unknown(3),
            unknown(4)
        ]
    );
}

/// A string left open at the start of the statement after one left out is weighed with that statement alone.
///
/// Scenario: a file holds `import before`, a statement that nests 1,025 parentheses on line 2, a line `'abc` that opens a string and leaves it open, and `import after`.
///
/// Expected behavior:
/// - the file has one cap, at line 2: the statement left out ends where the string's line starts, and that statement could not pass the bound;
/// - `before` and `after` are read.
#[test]
fn a_string_left_open_after_a_statement_left_out_is_weighed_on_its_own() {
    let source = format!("import before\n{}'abc\nimport after\n", deep("x = "));

    let facts = extracted(source.as_bytes());

    assert_eq!(found(&facts), (caps(&[2]), modules(&["before", "after"])));
}

/// A file of many statements left out has a cap for each, at its line, and reads each statement that stands between them where it stands.
///
/// Scenario: a file holds 300 pairs of lines, each a statement that nests 1,025 parentheses and then `import m0`, `import m1` and so on, every line ended by a line feed. How much text the count looks through for it is held apart, by `the_scan_for_a_later_statement_looks_through_each_byte_once_for_each_kind_of_line_end`.
///
/// Expected behavior:
/// - the file has 300 caps, at the odd lines from 1 to 599;
/// - 300 imports are read, `m0` to `m299`, at the even lines from 2 to 600, each at column 1.
#[test]
fn a_file_of_many_statements_left_out_has_a_cap_for_each_and_reads_what_stands_between() {
    let mut source = String::new();
    for number in 0..300 {
        source.push_str(&deep("x = "));
        source.push_str("import m");
        source.push_str(&number.to_string());
        source.push('\n');
    }

    let facts = extracted(source.as_bytes());

    let odd: Vec<u32> = (0..300).map(|pair| 2 * pair + 1).collect();
    assert_eq!(facts.header.caps, caps(&odd));
    let expected: Vec<_> = (0..300_u32)
        .map(|pair| import(module(&format!("m{pair}")), 2 * pair + 2, 1, vec![]))
        .collect();
    assert_eq!(imports(&facts), expected);
}

/// The line after a statement left out starts at the nearer of the two kinds of line end, whichever kind ends a line further on.
///
/// Scenario: a file of two lines: a statement that nests 1,025 parentheses, ended by a line feed, and `import a`, ended by a bare carriage return, so that the first carriage return after the statement stands past the line feed.
///
/// Expected behavior:
/// - the file has one cap, at line 1;
/// - `a` is read: the statement left out ends at its line feed, not at the carriage return.
#[test]
fn the_line_after_a_statement_left_out_starts_at_the_nearer_line_end() {
    let source = format!("{}import a\r", deep("x = "));

    let facts = extracted(source.as_bytes());

    assert_eq!(found(&facts), (caps(&[1]), modules(&["a"])));
}

/// The indentations of a statement count in its own depth, never in that of the statement after it.
///
/// Scenario: a file whose first statement is a list over three lines, its middle line indented by one space inside the bracket, which counts as a block does, 2 units; then a statement that nests 1,024 parentheses, 4,096 units, at the bound; then `import a`.
///
/// Expected behavior:
/// - the file has no cap: the second statement is at the bound, its count not holding the first statement's indentation;
/// - `a` is read.
#[test]
fn the_indentations_of_a_statement_count_in_its_own_depth_alone() {
    let source = format!(
        "y = [\n 1,\n]\nx = {}0{}\nimport a\n",
        "(".repeat(1_024),
        ")".repeat(1_024)
    );

    let facts = extracted(source.as_bytes());

    assert_eq!(found(&facts), (caps(&[]), modules(&["a"])));
}

/// A comment at the top starts no statement: a statement left out after a comment's line starts at its own line.
///
/// Scenario: a file of three lines: a comment, a statement that nests 1,025 parentheses, and `import a`.
///
/// Expected behavior:
/// - the file has one cap, at line 2, the statement's own line, not at the comment's line;
/// - `a` is read.
#[test]
fn a_comment_at_the_top_starts_no_statement() {
    let source = format!("# a comment\n{}import a\n", deep("x = "));

    let facts = extracted(source.as_bytes());

    assert_eq!(found(&facts), (caps(&[2]), modules(&["a"])));
}
