// SPDX-License-Identifier: MIT OR Apache-2.0
//! The extractor as the engine asks for a parser: `Ruff`, under the trait
//! of `ports`, gives what `extract` gives.

use ordy_parse_ruff::{EXTRACTOR, Ruff};
use ports::Parser;

use crate::given::{extracted, on_the_parser_s_stack};

/// Returns the files that the test reads: a module that the grammar
/// admits; one that it refuses on its second line; one that declares an
/// encoding that is not read; one that is not UTF-8 at its first byte; one
/// that opens with a byte order mark and ends its lines with a carriage
/// return; and one whose one statement nests past the bound.
fn files() -> Vec<Vec<u8>> {
    vec![
        include_bytes!("goldens/plugin.py").to_vec(),
        b"import os\nx = (\n".to_vec(),
        b"# coding: latin-1\nname = '\xe9'\n".to_vec(),
        b"\xff\xfeimport os\n".to_vec(),
        b"\xef\xbb\xbfimport os\rimport sys\r".to_vec(),
        format!("x = {}0{}\n", "(".repeat(1_025), ")".repeat(1_025)).into_bytes(),
    ]
}

/// Ruff's parser, as the engine asks for a parser, gives each file what `extract` gives it, and keeps nothing from one file to the next.
///
/// Scenario: six files, a module that the grammar admits, one that it refuses, one that declares an encoding that is not read, one that is not UTF-8, one with a byte order mark and lines ended by a carriage return, and one that nests past the bound, are each read through the trait by one value of `Ruff`, in that order, and again by a value that has read nothing.
///
/// Expected behavior:
/// - the facts of each file state this crate's extractor;
/// - they are the facts that `extract` gives for the same bytes;
/// - a value that has read nothing gives each file the same facts.
#[test]
fn ruff_gives_each_file_what_extract_gives() {
    let files = files();
    let seasoned = Ruff;

    let read: Vec<_> =
        on_the_parser_s_stack(|| files.iter().map(|bytes| seasoned.facts(bytes)).collect());

    for (bytes, facts) in files.iter().zip(&read) {
        assert_eq!(facts.header.extractor, EXTRACTOR);
        assert_eq!(facts, &extracted(bytes));
        assert_eq!(facts, &on_the_parser_s_stack(|| Ruff.facts(bytes)));
    }
}
