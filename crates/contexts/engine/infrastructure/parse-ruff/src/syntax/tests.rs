// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a file's parse status, through the extractor. An expected
//! line comes from the grammar of Python as its reference states it (PEP
//! 810 for `lazy import`, and the three sequences that end a physical
//! line), and an expected message from the parser's own text for it. And
//! the test of how much text the count's scan for a later statement looks
//! through, which no clock holds; and of the tokens that say whether a text
//! may compute a string.

use std::num::NonZeroU32;

use facts::{ParseStatus, Unparsed};

use super::{fits, parse, too_long};
use crate::tests::extracted;

/// The public sample: a module in the grammar of Python 3.15.
const SAMPLE: &[u8] = include_bytes!("../../benches/sample/grammar.py");

/// Returns the line of each place that the grammar refuses in `file`, and
/// nothing for a valid file.
fn lines(file: &[u8]) -> Vec<u32> {
    match extracted(file).header.parse {
        ParseStatus::Invalid(places) => places.iter().map(|place| place.line.get()).collect(),
        ParseStatus::Valid | ParseStatus::NotUtf8 { .. } | ParseStatus::Encoded { .. } => {
            Vec::new()
        }
    }
}

/// A module in the grammar of Python 3.15 is valid under Python 3.15.
///
/// Scenario: the public sample, which holds a form of each version's grammar from 3.8 to 3.15, two lazy imports among them, is read.
///
/// Expected behavior:
/// - the parse status is that the file is valid.
#[test]
fn a_module_in_the_grammar_of_python_3_15_is_valid_under_it() {
    let facts = extracted(SAMPLE);

    assert_eq!(facts.header.parse, ParseStatus::Valid);
}

/// A place that the grammar of an earlier version alone admits is refused, in the parser's words.
///
/// Scenario: a file whose second line is `f((a)=1)`, a keyword argument whose name stands in parentheses, which Python admitted before 3.8 and no version since, is read.
///
/// Expected behavior:
/// - the parse status is refused at one place, on line 2, in the parser's own words for syntax that a version removed.
#[test]
fn a_place_that_an_earlier_grammar_alone_admits_is_refused_in_the_parser_s_words() {
    let facts = extracted(b"x = 1\nf((a)=1)\n");

    assert_eq!(
        facts.header.parse,
        ParseStatus::Invalid(vec![Unparsed {
            line: NonZeroU32::new(2).unwrap(),
            message: "Cannot use parenthesized keyword argument name on Python 3.15 (syntax was removed in Python 3.8)".to_owned(),
        }])
    );
}

/// Text that no version's grammar admits is a syntax error at its line.
///
/// Scenario: a file whose first line is an assignment and whose second is `def f(:`, a parameter list that opens on a colon, is read.
///
/// Expected behavior:
/// - the parse status is refused, and its first place is on line 2;
/// - no place that it gives is on line 1, which the grammar admits.
#[test]
fn text_that_no_version_s_grammar_admits_is_a_syntax_error_at_its_line() {
    let found = lines(b"x = 1\ndef f(:\n    pass\n");

    assert_eq!(found.first(), Some(&2));
    assert!(found.iter().all(|line| *line >= 2), "{found:?}");
}

/// Every place that the grammar refuses is given, in the order of the file's lines.
///
/// Scenario: a file holds `x = = 1` on line 1, an assignment on line 2 and `def f(:` on line 3, so that the parser meets two places that it refuses, two lines apart. A second file holds `f((a)=1)` on line 1, which an earlier grammar alone admits, and `x = = 1` on line 2: the parser keeps the two kinds of place apart, and names the second line first.
///
/// Expected behavior:
/// - the first place of the first file is on line 1;
/// - a place on line 3 follows it;
/// - the lines of the places never go back;
/// - the places of the second file are on lines 1 and 2, in that order.
#[test]
fn every_place_that_the_grammar_refuses_is_given_in_the_order_of_the_lines() {
    let found = lines(b"x = = 1\ny = 2\ndef f(:\n");
    let kinds = lines(b"f((a)=1)\nx = = 1\n");

    assert_eq!(found.first(), Some(&1));
    assert!(found.contains(&3), "{found:?}");
    assert!(found.is_sorted(), "{found:?}");
    assert_eq!((kinds.first(), kinds.last()), (Some(&1), Some(&2)));
}

/// Bytes that are not UTF-8 are not read, and the answer names the first such byte.
///
/// Scenario: a file of six bytes of ASCII, `x = 1` and a line feed, then the byte `0xFF`, which no text in UTF-8 holds, is read.
///
/// Expected behavior:
/// - the parse status is that the file is not UTF-8 from offset 6;
/// - the facts hold no definition, though the first line assigns a name.
#[test]
fn bytes_that_are_not_utf_8_are_not_read_and_the_first_such_byte_is_named() {
    let facts = extracted(b"x = 1\n\xff\n");

    assert_eq!(facts.header.parse, ParseStatus::NotUtf8 { offset: 6 });
    assert_eq!(facts.definitions, []);
}

/// The parser admits a lazy import inside a function, which Python refuses where it compiles.
///
/// Scenario: a file whose function holds `lazy import json` is read: PEP 810 permits a lazy import at a module's top alone, so Python 3.15 refuses the file, and a parser that reads how a statement is written and not where it stands admits it.
///
/// Expected behavior:
/// - the parse status is that the file is valid, which is what the parser can see and no more.
#[test]
fn the_parser_admits_a_lazy_import_inside_a_function() {
    let facts = extracted(b"def load():\n    lazy import json\n");

    assert_eq!(facts.header.parse, ParseStatus::Valid);
}

/// Each line end of Python ends one line, alone or mixed with the others.
///
/// Scenario: the members are four files whose last line holds `= =`, which no grammar admits: three lines that each end in `\n`, three that each end in `\r\n`, three that each end in a bare `\r`, and four whose lines end in `\n`, `\r\n`, `\r` and `\n`; each is read, under a grammar whose reference says that each of the three sequences ends one physical line.
///
/// Expected behavior:
/// - the first place of each of the three-line files is on line 3;
/// - the first place of the mixed file is on line 4.
#[test]
fn each_line_end_of_python_ends_one_line_alone_or_mixed() {
    let files: [(&[u8], u32); 4] = [
        (b"x = 1\ny = 2\nz = = 3\n", 3),
        (b"x = 1\r\ny = 2\r\nz = = 3\r\n", 3),
        (b"x = 1\ry = 2\rz = = 3\r", 3),
        (b"x = 1\ny = 2\r\nw = 3\rz = = 4\n", 4),
    ];

    for (file, line) in files {
        let found = lines(file);
        assert_eq!(found.first(), Some(&line), "{file:?}");
    }
}

/// A place at the end of a file is on its last line, as Python reports it.
///
/// Scenario: the members are three files of two lines whose second line, `y = (`, leaves a bracket open to the end of the file: one that ends in a line end, one that does not, and one that opens with the byte order mark of UTF-8 and ends in a line end; each is read, where Python reports the open bracket on line 2.
///
/// Expected behavior:
/// - each file has at least one place;
/// - every place of each file is on line 2, and none is on a line that the file does not have.
#[test]
fn a_place_at_the_end_of_a_file_is_on_its_last_line() {
    let files: [&[u8]; 3] = [
        b"x = 1\ny = (\n",
        b"x = 1\ny = (",
        b"\xef\xbb\xbfx = 1\ny = (\n",
    ];

    for file in files {
        let found = lines(file);
        assert!(!found.is_empty(), "{file:?}");
        assert!(found.iter().all(|line| *line == 2), "{file:?}: {found:?}");
    }
}

/// The parser reads a text of 4,294,967,295 bytes, and none that is longer.
///
/// Scenario: the bound on a text's length is asked of the two lengths at its edge, on a machine whose sizes hold both, and the parse status of a text past it is taken. No text of that length is read here: it would fill 4 GiB of memory, so the extractor's own refusal of such bytes is the code alone.
///
/// Expected behavior:
/// - a text of 4,294,967,295 bytes fits, and one of 4,294,967,296 does not;
/// - the parse status of a text that does not fit is refused at one place, on line 1, in the parser's words for it.
#[test]
fn the_parser_reads_a_text_of_4294967295_bytes_and_none_that_is_longer() {
    let edge = usize::try_from(u32::MAX).unwrap();

    let fit = [fits(edge), edge.checked_add(1).is_some_and(fits)];
    let refused = too_long();

    assert_eq!(fit, [true, false]);
    assert_eq!(
        refused,
        ParseStatus::Invalid(vec![Unparsed {
            line: NonZeroU32::MIN,
            message: "Lexer only supports files with a size up to 4GB".to_owned(),
        }])
    );
}

/// The scan for a later statement at the top looks through each byte of a text once for each kind of line end, however many statements the text leaves out.
///
/// Scenario: the members are four texts of 300 pairs of lines, each a statement that nests 1,025 parentheses and then an import: the lines ended by line feeds alone, by bare carriage returns alone, by a carriage return and a line feed, and by line feeds save the last, which a bare carriage return ends, so that a carriage return found far ahead is kept. Each is counted, and the bytes that every finder of line ends on the thread looked through are added up, however many finders the count made.
///
/// Expected behavior:
/// - each text has 300 statements left out;
/// - the finders looked through at least as many bytes as the text holds after its first statement, so that a count that stops counting is red: for one kind of line end, the finder of the kind the text lacks looks through all of them; for a carriage return and a line feed, neither finder looks through the 1,028 bytes of a deep line before its count passes the bound, and the two together look through the rest, from there to the line end that each finds next and on through the import's line, as many bytes as the text holds;
/// - they looked through at most twice the text's bytes, once for each kind of line end, where a scan that looked from each statement left out to the end of the text again would look through about 150 times the text.
#[test]
fn the_scan_for_a_later_statement_looks_through_each_byte_once_for_each_kind_of_line_end() {
    let deep = format!("x = {}0{}", "(".repeat(1_025), ")".repeat(1_025));
    let ended = |ends: [&str; 2]| {
        let mut text = String::new();
        for pair in 0..300 {
            text.push_str(&deep);
            text.push_str(ends[0]);
            text.push_str("import a");
            text.push_str(if pair == 299 { ends[1] } else { ends[0] });
        }
        text
    };
    let texts = [["\n", "\n"], ["\r", "\r"], ["\r\n", "\r\n"], ["\n", "\r"]].map(ended);

    for text in &texts {
        super::top::searched();
        let left_out = super::depth::too_deep(text);
        let searched = super::top::searched();

        let last = text.get(text.len() - 2..);
        assert_eq!(left_out.len(), 300, "{last:?}");
        assert!(
            searched >= text.len() - deep.len(),
            "{searched} bytes for {} {last:?}",
            text.len()
        );
        assert!(
            searched <= 2 * text.len(),
            "{searched} bytes for {} {last:?}",
            text.len()
        );
    }
}

/// A comment's directives are read in one pass, however many of them open and none closes.
///
/// Scenario: comments of 20,000, 40,000 and 80,000 repetitions of `#a:b(`, each a directive whose arguments open after every `#` and no bracket ever closes, are read for their directives. A reading that looked for the closing bracket from each `#` to the comment's end again would look through about a hundred times the comment's length at the smallest size, and twice as many times at each next one.
///
/// Expected behavior:
/// - no directive is read from any of them;
/// - at each size, the bytes looked through for a closing bracket are no more than the comment's length.
#[test]
fn a_comment_s_directives_are_read_in_one_pass_however_many_open_and_none_closes() {
    for repeats in [20_000, 40_000, 80_000] {
        let comment = "#a:b(".repeat(repeats);
        let lines = crate::text::Lines::of(&comment);

        super::pragmas::looked_through();
        let read = super::pragmas(&comment, std::iter::once(0..comment.len()), &lines);
        let looked = super::pragmas::looked_through();

        assert_eq!(read, [], "{repeats}");
        assert!(
            looked <= comment.len(),
            "{looked} bytes for {}",
            comment.len()
        );
    }
}

/// A text may compute a string where its tokens hold an f-string, or a string literal beside a `+` or a `%` or before a `.`, through parentheses, comments and line ends inside brackets; and in no other.
///
/// Scenario: ten texts that each write a computed string: an f-string, a literal on either side of a `+` and of a `%`, the receiver of a `.format` and of a `.join`, a literal in parentheses with a comment and a line end before its `)` and a `+`, a literal after a `+` and an opened parenthesis, and an implicit concatenation before a `+`; and four that write none: an assignment of a literal, a `+` and a `%` of names, a call with a literal, and a literal times a number.
///
/// Expected behavior:
/// - each of the ten may compute a string;
/// - none of the four may.
#[test]
fn a_text_may_compute_a_string_only_where_its_tokens_say_so() {
    let computing = [
        "f\"{x}\"\n",
        "\"a\" + x\n",
        "x + \"a\"\n",
        "\"%s\" % x\n",
        "x % \"a\"\n",
        "\"{}\".format(x)\n",
        "\".\".join(x)\n",
        "(\"a\"\n # c\n) + x\n",
        "x + (\n\"a\")\n",
        "\"a\" \"b\" + x\n",
    ];
    let plain = [
        "x = \"a\"\n",
        "y = a + b % c\n",
        "print(\"a\")\n",
        "\"a\" * 2\n",
    ];

    let computes: Vec<bool> = computing
        .iter()
        .map(|text| parse(text).computes())
        .collect();
    let plains: Vec<bool> = plain.iter().map(|text| parse(text).computes()).collect();

    assert_eq!(computes, [true; 10]);
    assert_eq!(plains, [false; 4]);
}
