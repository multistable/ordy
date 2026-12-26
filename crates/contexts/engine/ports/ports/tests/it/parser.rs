// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of a parser, held to the suite of the parser.

use std::num::NonZeroU32;

use facts::{ContentId, Extractor, Facts, Header, ParseStatus, Unparsed};
use ordy_ports::MemoryParser;
use ports_suite::parser::{assert_reads_by_content, assert_states_the_stack_it_parses_on};

/// The parser in memory reads each file by its content alone.
///
/// Scenario: a parser in memory of the extractor of version 3 is given what three of the suite's own six files say: of `def (`, that the grammar refuses it on its first line; and of the file that declares `latin-1` on its first line, and of the one that declares it on its second, that each is encoded in `latin-1`. Of every other file it is given nothing. It is held to the suite with `x = 1` and `y = 2`.
///
/// Expected behavior:
/// - two files of different bytes are given;
/// - the header of each file's facts states the content id of its bytes;
/// - each file's facts hold together, and are written as bytes;
/// - each file asked twice gives the same facts, and a parser that has read nothing gives the same;
/// - each of the two files that are read as encoded declares `latin-1`, and no other file is read so;
/// - the suite's own file that is not UTF-8 and declares nothing is read as not UTF-8 from offset 17, in bytes;
/// - no file that is UTF-8 is read as not UTF-8;
/// - the one file that is read as invalid is refused at one place;
/// - `def (` is read as invalid, the suite's own file that declares UTF-8 as valid, and each of its two that declare `latin-1` as encoded in it;
/// - every file's facts state one extractor, the one that the parser says that it reads with.
#[test]
fn the_parser_in_memory_reads_each_file_by_its_content_alone() {
    let saying = |parse| Facts {
        header: Header {
            extractor: Extractor::new(3),
            content: ContentId::of(b""),
            parse,
            caps: Vec::new(),
        },
        enclosures: Vec::new(),
        definitions: Vec::new(),
        imports: Vec::new(),
        lazy_modules: Vec::new(),
        all: Vec::new(),
        strings: Vec::new(),
        chains: Vec::new(),
        fixtures: Vec::new(),
        requests: Vec::new(),
        pytest_plugins: Vec::new(),
        pragmas: Vec::new(),
        folded: Vec::new(),
        catching: Vec::new(),
        installs: false,
        main_guards: Vec::new(),
        calls: Vec::new(),
        pragmas_within: Vec::new(),
        named_guards: Vec::new(),
    };
    let refused = ParseStatus::Invalid(vec![Unparsed {
        line: NonZeroU32::MIN,
        message: "a name is expected".to_owned(),
    }]);
    let latin_1 = || ParseStatus::Encoded {
        encoding: "latin-1".to_owned(),
    };
    let on_the_first_line: &[u8] = "# coding: latin-1\nx = '\u{e9}'\n".as_bytes();
    let on_the_second: &[u8] =
        b"#!/usr/bin/env python\n# -*- coding: latin-1 -*-\nword = 'caf\xe9'\n";
    let parser = MemoryParser::new(saying(ParseStatus::Valid))
        .with(b"def (\n", saying(refused))
        .with(on_the_first_line, saying(latin_1()))
        .with(on_the_second, saying(latin_1()));

    assert_reads_by_content(|| parser.clone(), &[b"x = 1\n", b"y = 2\n"]);
}

/// The parser in memory states the stack that a test gives it, and 2 MiB until one does.
///
/// Scenario: a parser in memory that reads every file as saying nothing is held to the suite's check of its stack as made, with 2 MiB, and once given 24 MiB, with 24 MiB.
///
/// Expected behavior:
/// - as made, it states 2 MiB, the stack that it parses on;
/// - given 24 MiB, it states 24 MiB.
#[test]
fn the_parser_in_memory_states_the_stack_that_a_test_gives_it() {
    let blank = Facts {
        header: Header {
            extractor: Extractor::new(3),
            content: ContentId::of(b""),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        enclosures: Vec::new(),
        definitions: Vec::new(),
        imports: Vec::new(),
        lazy_modules: Vec::new(),
        all: Vec::new(),
        strings: Vec::new(),
        chains: Vec::new(),
        fixtures: Vec::new(),
        requests: Vec::new(),
        pytest_plugins: Vec::new(),
        pragmas: Vec::new(),
        folded: Vec::new(),
        catching: Vec::new(),
        installs: false,
        main_guards: Vec::new(),
        calls: Vec::new(),
        pragmas_within: Vec::new(),
        named_guards: Vec::new(),
    };
    let made = MemoryParser::new(blank.clone());
    let given = MemoryParser::new(blank).with_stack(24 << 20);

    assert_states_the_stack_it_parses_on(&made, 2 << 20);
    assert_states_the_stack_it_parses_on(&given, 24 << 20);
}
