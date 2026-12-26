// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check that every parser passes. It panics where the parser fails
//! it, and its doc lists what it checks, which a test that calls it lists
//! as its outcomes.

use facts::{ContentId, Facts, ParseStatus};
use ports::{Parser, declared_encoding};

/// The file that the check reads of its own to learn what a parser says of
/// bytes that are not UTF-8: an import on its first line, and on its second
/// a string that holds `é`, a letter of two bytes, and then a byte that is
/// no UTF-8, at offset 17. A count of characters gives that byte 16, a
/// count from the start of its line 7, and a reading of ASCII alone stops
/// at 15, so each is told from the offset in bytes.
const NOT_UTF_8: &[u8] = b"import os\nx = '\xc3\xa9\xff'\n";

/// The file that the check reads of its own that the grammar refuses.
pub(super) const REFUSED: &[u8] = b"def (\n";

/// The file that the check reads of its own that is valid: it declares
/// UTF-8 on its first line, in the commonest form of a declaration, and
/// holds `é`, a letter of two bytes.
const VALID: &[u8] = "# -*- coding: utf-8 -*-\nx = '\u{e9}'\n".as_bytes();

/// The file that the check reads of its own that declares an encoding
/// other than UTF-8 on its first line, and whose bytes are UTF-8, a letter
/// of two bytes among them.
pub(super) const ENCODED: &[u8] = "# coding: latin-1\nx = '\u{e9}'\n".as_bytes();

/// The file that the check reads of its own that declares an encoding
/// other than UTF-8 on its second line, under a program line, and holds a
/// byte that is not UTF-8.
pub(super) const ENCODED_ON_ITS_SECOND_LINE: &[u8] =
    b"#!/usr/bin/env python\n# -*- coding: latin-1 -*-\nword = 'caf\xe9'\n";

/// The files that the check reads of its own beside the caller's, each
/// with the one answer that it has.
const OWN: [&[u8]; 6] = [
    b"",
    NOT_UTF_8,
    REFUSED,
    VALID,
    ENCODED,
    ENCODED_ON_ITS_SECOND_LINE,
];

/// Asserts that a parser reads each file by its content alone. `fresh`
/// makes a parser that has read nothing, and `files` are the bytes of a
/// file each, which the check reads after six files of its own: one of no
/// bytes; `import os`, and on a second line a string that holds `é` and
/// then, at offset 17, a byte that is not UTF-8; `def (`; a file that
/// declares `utf-8` between `-*-` and holds `é`; a file that declares
/// `latin-1` on its first line and holds `é`; and one that declares `latin-1` on its
/// second, under a program line, and holds a byte that is not UTF-8. It
/// checks that:
///
/// - the caller gives two files or more, of different bytes;
/// - the header of each file's facts states the content id of that file's
///   bytes;
/// - each file's facts hold together, so that they are written as bytes;
/// - a file asked twice of one parser gives the same facts;
/// - a parser that has read nothing gives each file the facts that the
///   parser that read every file before it gave;
/// - a file is read as encoded only where it declares an encoding other
///   than UTF-8, as `declared_encoding` of `ports` reads a declaration by
///   the form that Python publishes, and under the name that it declares,
///   whole;
/// - each file that is not UTF-8, and is not read as encoded, is read as
///   not UTF-8 from the offset, in bytes, of its first byte that is not:
///   the check's own from offset 17;
/// - no file that is UTF-8 is read as not UTF-8;
/// - a file that is read as invalid is refused at one place or more;
/// - `def (`, which the grammar refuses, is read as invalid;
/// - the check's own file that declares UTF-8 and holds a letter of two
///   bytes is read as valid;
/// - each of the check's own two files that declare `latin-1`, the one on
///   its first line and the one on its second, is read as encoded in
///   `latin-1`, the one whose bytes are not UTF-8 too;
/// - the header of every file's facts states one extractor, the one that
///   the parser says that it reads with.
///
/// What it does not hold, of a file of the caller's: that a file which
/// declares an encoding is read as encoded. A parser that reads such a
/// file's text passes where the bytes are UTF-8, since Python reads UTF-8
/// under more names than `declared_encoding` holds, and a file of ASCII
/// alone as the same text in many encodings; and where the bytes
/// are not, both answers pass, encoded and not UTF-8 from the offset.
/// `parse-ruff`, the engine's parser, reads the declaration first, and
/// answers encoded.
///
/// # Panics
///
/// Where the parser fails one of these.
pub fn assert_reads_by_content<P: Parser>(fresh: impl Fn() -> P, files: &[&[u8]]) {
    assert!(
        files
            .windows(2)
            .any(|pair| matches!(pair, [one, other] if one != other)),
        "two files or more are given, of different bytes"
    );
    let all: Vec<&[u8]> = OWN.iter().chain(files).copied().collect();
    let seasoned = fresh();
    let read: Vec<Facts> = all.iter().map(|bytes| seasoned.facts(bytes)).collect();
    for (bytes, facts) in all.iter().zip(&read) {
        assert_eq!(
            facts.header.content,
            ContentId::of(bytes),
            "the header states the content id of the bytes"
        );
        assert!(
            facts.encode().is_ok(),
            "the facts hold together, and are written as bytes"
        );
        assert_eq!(
            &seasoned.facts(bytes),
            facts,
            "a file asked twice gives the same facts"
        );
        assert_eq!(
            &fresh().facts(bytes),
            facts,
            "a parser that has read nothing gives the same facts"
        );
        assert_agrees_with_the_bytes(bytes, &facts.header.parse);
    }
    assert_answers_its_own(&fresh());
    assert!(
        read.windows(2).all(
            |pair| matches!(pair, [one, other] if one.header.extractor == other.header.extractor)
        ),
        "every file's facts state one extractor"
    );
    assert!(
        read.iter()
            .all(|facts| facts.header.extractor == seasoned.extractor()),
        "every file's facts state the extractor that the parser says"
    );
}

/// Asserts that `parse`, what a parser says of how far it read the file of
/// `bytes`, agrees with what the bytes are: a file is read as encoded only
/// where it declares that encoding, which is not UTF-8; any other file
/// that is not UTF-8 is read as not UTF-8 from the offset of its first
/// such byte; no file that is UTF-8 is read as not UTF-8; and a file that
/// is read as invalid is refused at one place or more.
fn assert_agrees_with_the_bytes(bytes: &[u8], parse: &ParseStatus) {
    let encoded = match parse {
        ParseStatus::Encoded { encoding } => {
            assert_eq!(
                declared_encoding(bytes),
                Some(encoding.as_str()),
                "a file is read as encoded only where it declares that encoding, which is not UTF-8"
            );
            true
        }
        ParseStatus::Invalid(places) => {
            assert!(
                !places.is_empty(),
                "a file that is read as invalid is refused at one place or more"
            );
            false
        }
        ParseStatus::Valid | ParseStatus::NotUtf8 { .. } => false,
    };
    match std::str::from_utf8(bytes) {
        Err(error) if !encoded => {
            let offset = u64::try_from(error.valid_up_to()).unwrap_or(u64::MAX);
            assert_eq!(
                parse,
                &ParseStatus::NotUtf8 { offset },
                "a file that is not UTF-8 is read as not UTF-8 from its offset"
            );
        }
        Err(_) => {}
        Ok(_) => assert!(
            !matches!(parse, ParseStatus::NotUtf8 { .. }),
            "a file that is UTF-8 is not read as not UTF-8"
        ),
    }
}

/// Asserts that `parser` gives the one right answer for each of the
/// check's own files whose bytes agree with more than one: `def (` is
/// invalid, the file that declares UTF-8 is valid, and each of the two
/// that declare `latin-1` is encoded in it.
fn assert_answers_its_own<P: Parser>(parser: &P) {
    assert!(
        matches!(parser.facts(REFUSED).header.parse, ParseStatus::Invalid(_)),
        "a file that the grammar refuses is read as invalid"
    );
    assert_eq!(
        parser.facts(VALID).header.parse,
        ParseStatus::Valid,
        "a file that declares UTF-8 and holds a letter of two bytes is read as valid"
    );
    for declares in [ENCODED, ENCODED_ON_ITS_SECOND_LINE] {
        assert_eq!(
            parser.facts(declares).header.parse,
            ParseStatus::Encoded {
                encoding: "latin-1".to_owned()
            },
            "a file that declares an encoding other than UTF-8 is read as encoded in it, on its first line or its second, whether its bytes are UTF-8 or not"
        );
    }
}
