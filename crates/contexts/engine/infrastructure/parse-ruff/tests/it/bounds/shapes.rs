// SPDX-License-Identifier: MIT OR Apache-2.0
//! Texts that are not well formed, in the shapes that make a parser recover
//! deeper than their tokens say: an open field of an f-string that takes
//! the rest of the file for a string, a bracket closed by another kind, a
//! `lambda` whose parameters swallow a closing bracket, and a word written
//! against a number, which the lexer reads apart; `lines.rs` holds the
//! lines inside a bracket that the parser reads as blocks. Each is read at
//! every size without the process ending, and past the bound each is
//! left out whole: one cap, and nothing read at or after its line.
//!
//! Each shape states the most repetitions of it that are read with no cap,
//! which the count's rule gives: the bound is 4,096 units, and a text that
//! is not well formed is weighed from the start of its statement to the end
//! of the file with nothing taken as closed, 4 for each opening bracket, 1
//! for each quote, 1 for each operator, dot and colon, 1 for `if`, for
//! `not` and for `await`, 2 for `async`, 3 for `lambda` and for `yield`,
//! and 2 for each distinct indentation that a line is written with. A run
//! of letters and digits that opens with a digit weighs each such word
//! that it holds.

use facts::{Cap, Facts, ParseStatus};
use ordy_parse_ruff::{Ruff, extract};
use ports::Parser as _;

/// One shape: its name, the most repetitions of it that are read with no
/// cap, and the text of so many repetitions.
pub(super) type Shape = (&'static str, usize, fn(usize) -> String);

/// How many repetitions of a shape are read far past its bound: where a
/// reading with no cap ends the process for each shape of `lines.rs` whose
/// lines nest with nothing closing them between, which on the machine where
/// it was measured happens between 6,000 and 7,000, so that a build whose
/// frames are smaller still overflows with no cap.
pub(super) const FAR: usize = 10_000;

/// What a reading of a text answers, as the caller of the extractor sees
/// it.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Answer {
    /// No cap: the text is read whole, the parser's verdict whatever it is.
    Whole,
    /// One cap, and nothing at its line or after it in the facts: no place
    /// that the parser refuses, no import and no definition, so that no
    /// part of the statement left out reached the parser.
    LeftOut,
    /// A cap, and something at or after its line, or another cap.
    Partly,
}

impl Answer {
    /// Returns what `facts` answer.
    fn of(facts: &Facts) -> Self {
        let lines: Vec<u32> = facts
            .header
            .caps
            .iter()
            .map(|cap| match cap {
                Cap::Depth { line, .. } => line.get(),
            })
            .collect();
        let refused = match &facts.header.parse {
            ParseStatus::Invalid(places) => places.iter().map(|place| place.line.get()).collect(),
            ParseStatus::Valid | ParseStatus::NotUtf8 { .. } | ParseStatus::Encoded { .. } => {
                Vec::new()
            }
        };
        let read = facts
            .imports
            .iter()
            .map(|import| import.place.line.get())
            .chain(
                facts
                    .definitions
                    .iter()
                    .map(|definition| definition.place.line.get()),
            )
            .chain(refused);
        match lines.as_slice() {
            [] => Self::Whole,
            [cap] if read.into_iter().all(|line| line < *cap) => Self::LeftOut,
            _ => Self::Partly,
        }
    }
}

/// Returns what the text of `repetitions` of `shape` answers, read from a
/// thread whose stack is the one that the parser states, as the engine's
/// readers are, and nothing where the thread did not start or did not
/// answer.
pub(super) fn answer(shape: fn(usize) -> String, repetitions: usize) -> Option<Answer> {
    let text = shape(repetitions);
    let reading = std::thread::Builder::new()
        .stack_size(Ruff.stack())
        .spawn(move || Answer::of(&extract(text.as_bytes())));
    reading.ok().and_then(|reading| reading.join().ok())
}

/// Asserts that each of `shapes` is left out whole at [`FAR`] repetitions,
/// is read with no cap at none and at the most that it states, and is left
/// out whole at one more, the process ending at none of them.
fn assert_capped_and_never_ended(shapes: &[Shape]) {
    for shape in shapes {
        assert_capped_and_never_ended_at(shape, FAR);
    }
}

/// Asserts that `shape` is left out whole at `far` repetitions, is read
/// with no cap at none and at the most that it states, and is left out
/// whole at one more, the process ending at none of them.
pub(super) fn assert_capped_and_never_ended_at(shape: &Shape, far: usize) {
    let (name, most, text) = *shape;
    assert_eq!(answer(text, far), Some(Answer::LeftOut), "{name} at {far}");
    assert_eq!(answer(text, 0), Some(Answer::Whole), "{name} at none");
    assert_eq!(answer(text, most), Some(Answer::Whole), "{name} at {most}");
    assert_eq!(
        answer(text, most + 1),
        Some(Answer::LeftOut),
        "{name} past {most}"
    );
}

/// Returns a line of `open` repeated, then `0`, then `close` repeated.
fn nested(open: &str, close: &str, repetitions: usize) -> String {
    format!(
        "{}0{}\n",
        open.repeat(repetitions),
        close.repeat(repetitions)
    )
}

/// Returns `repetitions` lines of `line`, each one space deeper than the
/// one before it, each written after `before` and ended by `end`.
pub(super) fn deeper(before: &str, line: &str, end: &str, repetitions: usize) -> String {
    let mut text = String::new();
    for level in 0..repetitions {
        text.push_str(before);
        text.push_str(&" ".repeat(level + 1));
        text.push_str(line);
        text.push_str(end);
    }
    text
}

/// An open field of an f-string, whose rest the parser reads as code, never ends the process.
///
/// Scenario: the first eleven members are texts whose first line opens a field of a triple-quoted string and closes the string with the field still open, so that a lexer takes the rest of the file for a string and the parser reads it as code; the second line nests. The first lines are `x = f'''{a'''`, the same with `t`, with `"""`, with `!r` after the name, and with a comment after it, each before parentheses; then the first of them before square brackets, minus signs, `lambda:`, `a +`, `.b`, and nested `if` blocks. The first line weighs 10, its six quotes and its brace. A bracket weighs 4, and so does `lambda:`, so 1,021 of either are read (10 + 4 × 1,021 = 4,094); a minus sign, a plus sign and a dot weigh 1, so 4,086 are read; the `if a:` under the first line weighs 2 and each deeper one 4, its indentation among them, so 1,021 are read (12 + 4 × 1,021 = 4,096). The twelfth member leaves a field open on one line, `x = f"{a"`, and writes on the next `}`, parentheses and `"`, which a lexer takes for the rest of the string and the parser reads as code: its three quotes and its brace weigh 7, so 1,022 parentheses are read (7 + 4 × 1,022 = 4,095). Each is read from a thread of 1 MiB at 10,000 repetitions, at none, at the most that are read, and at one more.
///
/// Expected behavior:
/// - at 10,000 repetitions each is left out whole, and at none each is read with no cap;
/// - at the most repetitions that its weight gives each is read with no cap, and one repetition more is left out whole;
/// - the process ends at none of them.
#[test]
fn an_open_field_of_an_f_string_never_ends_the_process() {
    let shapes: [Shape; 12] = [
        ("f''' before parentheses", 1_021, |n| {
            format!("x = f'''{{a'''\n{}", nested("(", ")", n))
        }),
        ("t''' before parentheses", 1_021, |n| {
            format!("x = t'''{{a'''\n{}", nested("(", ")", n))
        }),
        ("f\"\"\" before parentheses", 1_021, |n| {
            format!("x = f\"\"\"{{a\"\"\"\n{}", nested("(", ")", n))
        }),
        ("!r before parentheses", 1_021, |n| {
            format!("x = f'''{{a!r'''\n{}", nested("(", ")", n))
        }),
        ("a comment before parentheses", 1_021, |n| {
            format!("x = f'''{{a''' # c\n{}", nested("(", ")", n))
        }),
        ("square brackets", 1_021, |n| {
            format!("x = f'''{{a'''\n{}", nested("[", "]", n))
        }),
        ("minus signs", 4_086, |n| {
            format!("x = f'''{{a'''\n{}a\n", "-".repeat(n))
        }),
        ("lambda", 1_021, |n| {
            format!("x = f'''{{a'''\n{}0\n", "lambda:".repeat(n))
        }),
        ("plus", 4_086, |n| {
            format!("x = f'''{{a'''\n{}a\n", "a +".repeat(n))
        }),
        ("attributes", 4_086, |n| {
            format!("x = f'''{{a'''\na{}\n", ".b".repeat(n))
        }),
        ("blocks", 1_021, |n| {
            format!("x = f'''{{a'''\nif a:\n{}", deeper("", "if a:", "\n", n))
        }),
        ("a field left open on one line", 1_022, |n| {
            format!("x = f\"{{a\"\n}}{}\"\n", "(".repeat(n))
        }),
    ];

    assert_capped_and_never_ended(&shapes);
}

/// A bracket closed by another kind, which the parser skips, and one that holds what is no token, never end the process.
///
/// Scenario: the members are seven texts. In six, each opening bracket is followed by a closing bracket of another kind, which closes nothing: `x = ` before `[),` repeated; before `{),`; before `f(],`; before `[},`; before `[)` with no comma; and a line `[)` repeated. In the seventh, `x = ` before `($),` repeated, each bracket holds `$`, which is no token of Python, so that nothing after the first is taken as closed. Each opening bracket weighs 4, so 1,024 are read (4 × 1,024 = 4,096). Each is read from a thread of 1 MiB at 10,000 repetitions, at none, at the most that are read, and at one more.
///
/// Expected behavior:
/// - at 10,000 repetitions each is left out whole, and at none each is read with no cap;
/// - at the most repetitions that its weight gives each is read with no cap, and one repetition more is left out whole;
/// - the process ends at none of them.
#[test]
fn a_bracket_closed_by_another_kind_never_ends_the_process() {
    let shapes: [Shape; 7] = [
        ("[),", 1_024, |n| format!("x = {}\n", "[),".repeat(n))),
        ("{),", 1_024, |n| format!("x = {}\n", "{),".repeat(n))),
        ("f(],", 1_024, |n| format!("x = {}\n", "f(],".repeat(n))),
        ("[},", 1_024, |n| format!("x = {}\n", "[},".repeat(n))),
        ("[)", 1_024, |n| format!("x = {}\n", "[)".repeat(n))),
        ("a line of [)", 1_024, |n| "[)\n".repeat(n)),
        ("($),", 1_024, |n| format!("x = {}\n", "($),".repeat(n))),
    ];

    assert_capped_and_never_ended(&shapes);
}

/// A `lambda` whose parameters swallow a closing bracket, and a statement before a statement, never end the process.
///
/// Scenario: the members are six texts in which the parser keeps a level open that the tokens seem to close: `(lambda ) :` repeated on one line, where each closing parenthesis stands among a lambda's parameters; the same with a line end after each; `[lambda ] :` repeated; `lambda` alone on a line and `: (` on the next, repeated; `lambda` alone on a line and `:` on the next, repeated, where each line end stands among a lambda's parameters; and `async` repeated before `def f(): pass`. A bracket, a `lambda` and a colon weigh 8 together, so 512 of each of the first four are read (8 × 512 = 4,096); a `lambda` and a colon weigh 4, so 1,024 of the fifth are read; the last is well formed, each `async` counts 2 beside the 4 of the parenthesis, so 2,046 are read (4 + 2 × 2,046 = 4,096). Each is read from a thread of 1 MiB at 10,000 repetitions, at none, at the most that are read, and at one more.
///
/// Expected behavior:
/// - at 10,000 repetitions each is left out whole, and at none each is read with no cap;
/// - at the most repetitions that its weight gives each is read with no cap, and one repetition more is left out whole;
/// - the process ends at none of them.
#[test]
fn a_lambda_whose_parameters_swallow_a_closing_bracket_never_ends_the_process() {
    let shapes: [Shape; 6] = [
        ("(lambda ) :", 512, |n| {
            format!("x = {}0\n", "(lambda ) : ".repeat(n))
        }),
        ("(lambda ) and a line end", 512, |n| {
            format!("{}0\n", "(lambda )\n: ".repeat(n))
        }),
        ("[lambda ] :", 512, |n| {
            format!("x = {}0\n", "[lambda ] : ".repeat(n))
        }),
        ("lambda and a line end", 512, |n| {
            format!("{}0\n", "lambda\n: (".repeat(n))
        }),
        ("lambda, a line end and a colon", 1_024, |n| {
            format!("{}0\n", "lambda\n: ".repeat(n))
        }),
        ("async", 2_046, |n| {
            format!("{}def f(): pass\n", "async ".repeat(n))
        }),
    ];

    assert_capped_and_never_ended(&shapes);
}

/// A word written against a number, which the lexer reads apart, never ends the process.
///
/// Scenario: the members are eleven texts that are not well formed and hold `0if 0else ` repeated before a last `0`: a conditional expression in each `else` of the one before, whose `if` the lexer reads apart from the `0` that it is written against. The text is made not well formed by a closing parenthesis on its first line, in the first member; in the second the same holds `1e5if 1jelse `, an exponent and a complex number; then by `$`, which is no token; by a string left open on the first line, whose quote weighs 1; and by a line that goes back to an indentation that no line before it has, after `if a:` and a line of eight spaces, which weigh 6 with the two indentations. Then, after the closing parenthesis, the expression stands in a decorator of `def f(): pass`, which weighs 6 with its `@`; in the body of a `lambda`, which weighs 4 with its colon; in the guard of a `case`, which weighs 5 with its `if`, its two colons and its indentation; after a form feed, and after a backslash and a line end, each an indentation, which weighs 2. Each `0if` weighs 1, so 4,096 are read less what the rest of the text weighs. In the last member each repetition is `0if0if 0else `, whose first run holds the word twice and weighs 2, so 2,048 are read. Each is read from a thread of 1 MiB at 10,000 repetitions, at none, at the most that are read, and at one more.
///
/// Expected behavior:
/// - at 10,000 repetitions each is left out whole, and at none each is read with no cap;
/// - at the most repetitions that its weight gives each is read with no cap, and one repetition more is left out whole;
/// - the process ends at none of them.
#[test]
fn a_word_written_against_a_number_never_ends_the_process() {
    let shapes: [Shape; 11] = [
        ("after a parenthesis that closes nothing", 4_096, |n| {
            format!(")\nx = {}0\n", "0if 0else ".repeat(n))
        }),
        ("an exponent and a complex number", 4_096, |n| {
            format!(")\nx = {}0\n", "1e5if 1jelse ".repeat(n))
        }),
        ("after what is no token", 4_096, |n| {
            format!("$\nx = {}0\n", "0if 0else ".repeat(n))
        }),
        ("after a string left open", 4_095, |n| {
            format!("x = \"a\ny = {}0\n", "0if 0else ".repeat(n))
        }),
        ("after an indentation that no line before has", 4_090, |n| {
            format!("if a:\n        b\n    c\nx = {}0\n", "0if 0else ".repeat(n))
        }),
        ("in a decorator", 4_090, |n| {
            format!(")\n@{}0\ndef f(): pass\n", "0if 0else ".repeat(n))
        }),
        ("in the body of a lambda", 4_092, |n| {
            format!(")\nx = lambda: {}0\n", "0if 0else ".repeat(n))
        }),
        ("in the guard of a case", 4_091, |n| {
            format!(
                ")\nmatch x:\n case _ if {}0: pass\n",
                "0if 0else ".repeat(n)
            )
        }),
        ("after a form feed", 4_094, |n| {
            format!(")\n\x0cx = {}0\n", "0if 0else ".repeat(n))
        }),
        ("after a backslash and a line end", 4_094, |n| {
            format!(")\n\\\nx = {}0\n", "0if 0else ".repeat(n))
        }),
        ("the word twice in one run", 2_048, |n| {
            format!(")\nx = {}0\n", "0if0if 0else ".repeat(n))
        }),
    ];

    assert_capped_and_never_ended(&shapes);
}

/// Each word and each operator that takes what follows it weighs in a text that is not well formed.
///
/// Scenario: the members are fourteen texts that open with a closing parenthesis on a line of its own, which makes them not well formed, and then nest by one word or one operator. `x = ` before `not ` repeated, and before `await ` repeated, each of which weighs 1, so 4,096 are read. `async ` repeated before `def f(): pass`, which weighs 5 with its parenthesis and its colon: each `async` weighs 2, so 2,045 are read (5 + 2 × 2,045 = 4,095). In a function of one indented line, which weighs 7 with its parenthesis, its colon and its indentation, `x = ` before `yield ` repeated: each weighs 3, so 1,363 are read (7 + 3 × 1,363 = 4,096). Then `x = ` before `~` repeated; and `x = a` before each of `*a`, `/a`, `%a`, `@a`, `<a`, `>a`, `&a`, `|a` and `^a` repeated: each operator weighs 1, so 4,096 are read. Each is read from a thread of 1 MiB at 10,000 repetitions, at none, at the most that are read, and at one more.
///
/// Expected behavior:
/// - at 10,000 repetitions each is left out whole, and at none each is read with no cap;
/// - at the most repetitions that its weight gives each is read with no cap, and one repetition more is left out whole;
/// - the process ends at none of them.
#[test]
fn each_word_and_each_operator_weighs_in_a_text_that_is_not_well_formed() {
    let shapes: [Shape; 14] = [
        ("not", 4_096, |n| format!(")\nx = {}a\n", "not ".repeat(n))),
        ("await", 4_096, |n| {
            format!(")\nx = {}a\n", "await ".repeat(n))
        }),
        ("async", 2_045, |n| {
            format!(")\n{}def f(): pass\n", "async ".repeat(n))
        }),
        ("yield", 1_363, |n| {
            format!(")\ndef f():\n x = {}a\n", "yield ".repeat(n))
        }),
        ("~", 4_096, |n| format!(")\nx = {}a\n", "~".repeat(n))),
        ("*", 4_096, |n| format!(")\nx = a{}\n", "*a".repeat(n))),
        ("/", 4_096, |n| format!(")\nx = a{}\n", "/a".repeat(n))),
        ("%", 4_096, |n| format!(")\nx = a{}\n", "%a".repeat(n))),
        ("@", 4_096, |n| format!(")\nx = a{}\n", "@a".repeat(n))),
        ("<", 4_096, |n| format!(")\nx = a{}\n", "<a".repeat(n))),
        (">", 4_096, |n| format!(")\nx = a{}\n", ">a".repeat(n))),
        ("&", 4_096, |n| format!(")\nx = a{}\n", "&a".repeat(n))),
        ("|", 4_096, |n| format!(")\nx = a{}\n", "|a".repeat(n))),
        ("^", 4_096, |n| format!(")\nx = a{}\n", "^a".repeat(n))),
    ];

    assert_capped_and_never_ended(&shapes);
}
