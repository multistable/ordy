// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the in-memory form of a parser. The facts given here say
//! nothing but their parse status, or one of each thing that a file says.
//! `tests/declared.rs` holds the tests of the encoding that a file
//! declares.

use std::num::NonZeroU32;

use facts::{
    Body, Cap, Change, ContentId, Defined, Definition, Enclosure, Extent, Extractor, Facts, Header,
    Import, Imported, Names, ParseStatus, Place, Within,
};

use super::{MemoryParser, Parser};

mod declared;

/// Returns facts that say nothing but `parse`, under the extractor of
/// version `extractor` and the content id of no bytes.
fn saying(extractor: u32, parse: ParseStatus) -> Facts {
    Facts {
        header: Header {
            extractor: Extractor::new(extractor),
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
    }
}

/// Returns facts under the extractor of version 7 that say `parse` and
/// hold one of each thing that a file says: a cap, an enclosure, a
/// definition in it, an import, a statement of `__lazy_modules__` and one
/// of `__all__`.
fn saying_something(parse: ParseStatus) -> Facts {
    let first = NonZeroU32::MIN;
    let place = Place {
        line: first,
        column: first,
    };
    let names = || Names {
        place,
        guards: Vec::new(),
        change: Change::Sets,
        names: vec!["os".to_owned()],
        extent: Extent::Whole,
    };
    let mut facts = saying(7, parse);
    let (bound, line) = (1, first);
    facts.header.caps.push(Cap::Depth { bound, line });
    facts.enclosures.push(Enclosure {
        within: Within::Body(Body::Class {
            name: "Plugin".to_owned(),
        }),
        inside: None,
    });
    facts.definitions.push(Definition {
        defined: Defined::Function,
        name: "load".to_owned(),
        place,
        within: Some(0),
    });
    facts.imports.push(Import {
        imported: Imported::Module {
            module: "os".to_owned(),
            alias: None,
        },
        place,
        within: None,
        lazy: false,
        used_while_loading: None,
    });
    facts.lazy_modules.push(names());
    facts.all.push(names());
    facts
}

/// The parser in memory gives the facts that it was given for the bytes, under their content id and its own extractor.
///
/// Scenario: a parser made from blank facts of the extractor of version 7 is given, for the bytes `def (`, facts that state the extractor of version 2, the content id of no bytes, and that the grammar refuses the file; those bytes are asked.
///
/// Expected behavior:
/// - the facts say that the grammar refuses the file, as they were given;
/// - their header states the content id of the bytes asked, and the extractor of version 7.
#[test]
fn the_parser_in_memory_gives_the_facts_given_for_the_bytes_under_their_content_id() {
    let refused = ParseStatus::Invalid(Vec::new());
    let parser = MemoryParser::new(saying(7, ParseStatus::Valid))
        .with(b"def (\n", saying(2, refused.clone()));

    let facts = parser.facts(b"def (\n");

    assert_eq!(facts.header.parse, refused);
    assert_eq!(
        (facts.header.content, facts.header.extractor),
        (ContentId::of(b"def (\n"), Extractor::new(7))
    );
}

/// The parser in memory gives the blank facts for bytes that it was given nothing for, under those bytes' content id.
///
/// Scenario: the same parser is asked for the bytes `x = 1`, for which it was given nothing.
///
/// Expected behavior:
/// - the facts are the blank ones, with the content id of the bytes asked in their header.
#[test]
fn the_parser_in_memory_gives_the_blank_facts_for_bytes_that_it_was_given_nothing_for() {
    let parser = MemoryParser::new(saying(7, ParseStatus::Valid))
        .with(b"def (\n", saying(2, ParseStatus::Invalid(Vec::new())));

    let facts = parser.facts(b"x = 1\n");

    let mut blank = saying(7, ParseStatus::Valid);
    blank.header.content = ContentId::of(b"x = 1\n");
    assert_eq!(facts, blank);
}

/// The parser in memory reads bytes that are not UTF-8 as such, with nothing said, whatever it was given.
///
/// Scenario: a parser is given, for the bytes `ab` and then `0xFF`, facts that say that the file is valid and that hold a cap; and for no other bytes anything. Those bytes, and the bytes `0xFF` alone, are asked.
///
/// Expected behavior:
/// - the first file is read as not UTF-8 from offset 2, and its facts hold no cap;
/// - the second is read as not UTF-8 from offset 0.
#[test]
fn the_parser_in_memory_reads_bytes_that_are_not_utf_8_as_such_whatever_it_was_given() {
    let mut given = saying(7, ParseStatus::Valid);
    let (bound, line) = (1, NonZeroU32::MIN);
    given.header.caps.push(Cap::Depth { bound, line });
    let parser = MemoryParser::new(saying(7, ParseStatus::Valid)).with(b"ab\xff", given);

    let (first, second) = (parser.facts(b"ab\xff"), parser.facts(b"\xff"));

    assert_eq!(
        (first.header.parse, first.header.caps),
        (ParseStatus::NotUtf8 { offset: 2 }, Vec::new())
    );
    assert_eq!(second.header.parse, ParseStatus::NotUtf8 { offset: 0 });
}

/// The parser in memory reads facts given as not UTF-8 for bytes that are UTF-8 as valid.
///
/// Scenario: a parser is given, for the bytes `x = 1`, facts that say that the file is not UTF-8 from offset 3; those bytes are asked.
///
/// Expected behavior:
/// - the facts say that the file is valid.
#[test]
fn the_parser_in_memory_reads_facts_given_as_not_utf_8_for_bytes_that_are_as_valid() {
    let parser = MemoryParser::new(saying(7, ParseStatus::Valid))
        .with(b"x = 1\n", saying(7, ParseStatus::NotUtf8 { offset: 3 }));

    let facts = parser.facts(b"x = 1\n");

    assert_eq!(facts.header.parse, ParseStatus::Valid);
}

/// The parser in memory gives facts that say nothing for a file whose text is not read, whatever it was given.
///
/// Scenario: the members are three files, for each of which a parser is given facts that hold one of each thing that a file says: a cap, an enclosure, a definition, an import, a statement of `__lazy_modules__` and one of `__all__`. For the bytes `ab` and then `0xFF`, the facts given say that the file is valid. For a file whose first line is the comment `# coding: latin-1` and whose second holds the byte `0xE9`, which is not UTF-8, they say that it is encoded in `latin-1`. For the same comment above `import os`, which is UTF-8, they say the same. Each file is asked.
///
/// Expected behavior:
/// - the first is read as not UTF-8 from offset 2, and each of the two others as encoded in `latin-1`, the one whose bytes are not UTF-8 too;
/// - the facts of each hold no cap, no enclosure, no definition, no import, and no statement of either list of names;
/// - the facts of each hold together, and are written as bytes.
#[test]
fn the_parser_in_memory_gives_facts_that_say_nothing_for_a_file_whose_text_is_not_read() {
    let latin_1 = || ParseStatus::Encoded {
        encoding: "latin-1".to_owned(),
    };
    let members: [(&str, &[u8], ParseStatus, ParseStatus); 3] = [
        (
            "not UTF-8",
            b"ab\xff",
            ParseStatus::Valid,
            ParseStatus::NotUtf8 { offset: 2 },
        ),
        (
            "encoded, and not UTF-8",
            b"# coding: latin-1\nx = '\xe9'\n",
            latin_1(),
            latin_1(),
        ),
        (
            "encoded, and UTF-8",
            b"# coding: latin-1\nimport os\n",
            latin_1(),
            latin_1(),
        ),
    ];

    for (name, bytes, given, expected) in members {
        let parser =
            MemoryParser::new(saying(7, ParseStatus::Valid)).with(bytes, saying_something(given));

        let facts = parser.facts(bytes);

        assert_eq!(facts.header.parse, expected, "{name}");
        assert_eq!(facts.header.caps, Vec::new(), "{name}");
        assert_eq!(facts.enclosures, Vec::new(), "{name}");
        assert_eq!(facts.definitions, Vec::new(), "{name}");
        assert_eq!(facts.imports, Vec::new(), "{name}");
        assert_eq!(facts.lazy_modules, Vec::new(), "{name}");
        assert_eq!(facts.all, Vec::new(), "{name}");
        assert!(facts.encode().is_ok(), "{name}");
    }
}

/// The parser in memory reads a file by its bytes where it is given as encoded in an encoding that the bytes do not declare.
///
/// Scenario: the members are five files, for each of which a parser is given facts that say that the file is encoded. `x = 1`, which holds no comment, is given as encoded in `latin-1`. The one byte `0xFF` is given as encoded in an encoding of no name. A file whose first line is the comment `# coding: latin-1` is given as encoded in `cp1252`, a name that it does not write, and as encoded in `latin`, a part of the name that it writes. A file whose first line is the comment `# -*- coding: utf-8 -*-` is given as encoded in `utf-8`. Each file is asked.
///
/// Expected behavior:
/// - the file of the one byte is read as not UTF-8 from offset 0;
/// - each of the four others, whose bytes are UTF-8, is read as valid.
#[test]
fn the_parser_in_memory_reads_a_file_by_its_bytes_where_the_bytes_do_not_declare_the_encoding_given()
 {
    let declares: &[u8] = b"# coding: latin-1\nimport os\n";
    let members: [(&str, &[u8], &str, ParseStatus); 5] = [
        ("no comment", b"x = 1\n", "latin-1", ParseStatus::Valid),
        ("no name", b"\xff", "", ParseStatus::NotUtf8 { offset: 0 }),
        ("another name", declares, "cp1252", ParseStatus::Valid),
        ("a part of the name", declares, "latin", ParseStatus::Valid),
        (
            "UTF-8 declared",
            b"# -*- coding: utf-8 -*-\nimport os\n",
            "utf-8",
            ParseStatus::Valid,
        ),
    ];

    for (name, bytes, encoding, expected) in members {
        let given = saying(
            7,
            ParseStatus::Encoded {
                encoding: encoding.to_owned(),
            },
        );
        let parser = MemoryParser::new(saying(7, ParseStatus::Valid)).with(bytes, given);

        let facts = parser.facts(bytes);

        assert_eq!(facts.header.parse, expected, "{name}");
    }
}

/// The parser in memory gives what a file says as it was given, where the file's text is read.
///
/// Scenario: a parser is given, for the bytes `import os`, facts that say that the file is valid and that hold one of each thing that a file says; those bytes are asked.
///
/// Expected behavior:
/// - the facts are the ones given, under the content id of the bytes asked.
#[test]
fn the_parser_in_memory_gives_what_a_file_says_as_it_was_given_where_its_text_is_read() {
    let given = saying_something(ParseStatus::Valid);
    let parser =
        MemoryParser::new(saying(7, ParseStatus::Valid)).with(b"import os\n", given.clone());

    let facts = parser.facts(b"import os\n");

    let mut expected = given;
    expected.header.content = ContentId::of(b"import os\n");
    assert_eq!(facts, expected);
}
