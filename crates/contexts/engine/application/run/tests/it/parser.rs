// SPDX-License-Identifier: MIT OR Apache-2.0
//! Ruff's parser, as the engine asks for a parser, held to the suite of a parser: it reads each file by its content alone.

use parse_ruff::{EXTRACTOR, Ruff, extract};
use ports::Parser;
use ports_suite::parser::assert_reads_by_content;

/// Returns the files that the suite is given beside its own: a module that the grammar admits; one that it refuses on its second line; one that declares an encoding that is not read; one that is not UTF-8 at its first byte; one that opens with a byte order mark and ends its lines with a carriage return; and one whose one statement nests past the bound.
fn files() -> Vec<Vec<u8>> {
    vec![
        b"import billing.ledger\n\n\ndef total():\n    import billing.invoice\n    return billing.invoice\n"
            .to_vec(),
        b"import os\nx = (\n".to_vec(),
        b"# coding: latin-1\nname = '\xe9'\n".to_vec(),
        b"\xff\xfeimport os\n".to_vec(),
        b"\xef\xbb\xbfimport os\rimport sys\r".to_vec(),
        format!("x = {}0{}\n", "(".repeat(1_025), ")".repeat(1_025)).into_bytes(),
    ]
}

/// Ruff's parser, as the engine asks for a parser, reads each file by its content alone.
///
/// Scenario: `Ruff` is held to the suite of a parser with six files beside the suite's own three: a module that the grammar admits, one that it refuses, one that declares an encoding that is not read, one that is not UTF-8, one with a byte order mark and lines ended by a carriage return, and one that nests past the bound. Each file is then read through the trait and by `extract`.
///
/// Expected behavior:
/// - two files or more of different bytes are given;
/// - the header of each file's facts states the content id of its bytes;
/// - each file's facts hold together, and are written as bytes;
/// - each file asked twice gives the same facts, and a parser that has read nothing gives the same;
/// - each file that is read as encoded, the one given and two of the suite's own, declares `latin-1` by the form that Python publishes, and no other file is read so;
/// - each file that is not UTF-8 and declares nothing, the suite's own from offset 17 and the one given from its first byte, is read as not UTF-8 from the offset, in bytes, of its first byte that is not;
/// - no file that is UTF-8 is read as not UTF-8, the one that opens with a byte order mark among them;
/// - each file that is read as invalid is refused at one place or more;
/// - the suite's own `def (` is read as invalid, its file that declares UTF-8 and holds a letter of two bytes as valid, and each of its two that declare `latin-1`, on a first line and on a second, as encoded in it, the one whose bytes are not UTF-8 too;
/// - every file's facts state one extractor, the one that the parser says that it reads with;
/// - that extractor is `parse-ruff`'s, and the facts that the trait gives for each file are those that `extract` gives.
#[test]
fn ruff_reads_each_file_by_its_content_alone() {
    let files = files();
    let given: Vec<&[u8]> = files.iter().map(Vec::as_slice).collect();

    assert_reads_by_content(|| Ruff, &given);

    for bytes in given {
        let facts = Ruff.facts(bytes);
        assert_eq!(facts.header.extractor, EXTRACTOR);
        assert_eq!(facts, extract(bytes));
    }
}
