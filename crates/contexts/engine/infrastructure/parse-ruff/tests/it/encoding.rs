// SPDX-License-Identifier: MIT OR Apache-2.0
//! The encoding that a file declares: a file that declares one other than
//! UTF-8 is not read. Where a declaration is read is Python's own rule: a
//! comment on the first line, or on the second where the first holds a
//! comment or nothing, in which `coding` is followed by `:` or `=`, spaces
//! or tabs, and the name.

use facts::{Facts, ParseStatus};

use crate::given::extracted;

/// Returns the status that says that a file declares `encoding`.
fn encoded(encoding: &str) -> ParseStatus {
    ParseStatus::Encoded {
        encoding: encoding.to_owned(),
    }
}

/// Returns whether `facts` hold nothing but their header.
fn silent(facts: &Facts) -> bool {
    facts.enclosures.is_empty()
        && facts.definitions.is_empty()
        && facts.imports.is_empty()
        && facts.lazy_modules.is_empty()
        && facts.all.is_empty()
        && facts.header.caps.is_empty()
}

/// A file that declares an encoding other than UTF-8 is not read, and its status names the encoding as written.
///
/// Scenario: the members are nine files that each hold an import: one that declares `latin-1` on its first line, in Emacs' form; one that declares `iso-8859-15` on its second line, under a line that starts a program; one that declares `utf-7` with `=`, in Vim's form; one that declares `ascii`; one that declares a name that is no encoding, `uft-8`; one that declares `Latin-1` after a byte order mark; one that declares `cp1252` after spaces and a form feed; one whose bytes are Latin-1 and not UTF-8, declared so; and one that declares `latin-1` on its second line, under a line of nothing.
///
/// Expected behavior:
/// - each file's status is `Encoded`, with the name as the file writes it;
/// - none of them holds an import, a definition or anything else.
#[test]
fn a_file_that_declares_another_encoding_is_not_read() {
    let members: [(&[u8], &str); 9] = [
        (b"# -*- coding: latin-1 -*-\nimport a\n", "latin-1"),
        (
            b"#!/usr/bin/python\n# coding: iso-8859-15\nimport a\n",
            "iso-8859-15",
        ),
        (b"# vim: set fileencoding=utf-7 :\nimport a\n", "utf-7"),
        (b"# coding: ascii\nimport a\n", "ascii"),
        (b"# coding: uft-8\nimport a\n", "uft-8"),
        (b"\xef\xbb\xbf# coding: Latin-1\nimport a\n", "Latin-1"),
        (b" \x0c # coding:cp1252\nimport a\n", "cp1252"),
        (b"# coding: latin-1\nimport caf\xe9\n", "latin-1"),
        (b"\n# coding: latin-1\nimport a\n", "latin-1"),
    ];

    for (file, encoding) in members {
        let facts = extracted(file);
        assert_eq!(facts.header.parse, encoded(encoding), "{file:?}");
        assert!(silent(&facts), "{file:?}");
    }
}

/// A file that declares UTF-8 under any of its names, or declares nothing where Python reads a declaration, is read.
///
/// Scenario: the members are seventeen files that each hold one import: one that declares `utf-8`; `UTF-8`; `utf8`; `utf_8`; `utf-8-sig`; `u8`; `utf`; `csutf8`; `cp65001`; `utf8_ucs2`; `utf8-ucs4`; `utf8_sig`; `utf-8-unix`, a name that opens with `utf-8-`; one whose third line names `latin-1`, past where a declaration is read; one whose first line is a statement and whose second names `latin-1`, which Python does not read after code; one whose comment says `coding` with no `:` or `=` after it; and one whose first line is blank and whose second declares `utf-8`.
///
/// Expected behavior:
/// - each file is valid;
/// - each holds its one import.
#[test]
fn a_file_that_declares_utf_8_or_nothing_is_read() {
    let members: [&[u8]; 17] = [
        b"# coding: utf-8\nimport a\n",
        b"# -*- coding: UTF-8 -*-\nimport a\n",
        b"# coding=utf8\nimport a\n",
        b"# coding: utf_8\nimport a\n",
        b"# coding: utf-8-sig\nimport a\n",
        b"# coding: u8\nimport a\n",
        b"# coding: utf\nimport a\n",
        b"# coding: csutf8\nimport a\n",
        b"# coding: cp65001\nimport a\n",
        b"# coding: utf8_ucs2\nimport a\n",
        b"# coding: utf8-ucs4\nimport a\n",
        b"# coding: utf8_sig\nimport a\n",
        b"# coding: utf-8-unix\nimport a\n",
        b"#\n#\n# coding: latin-1\nimport a\n",
        b"import a\n# coding: latin-1\n",
        b"# the coding of this file is latin-1\nimport a\n",
        b"\n# coding: utf-8\nimport a\n",
    ];

    for file in members {
        let facts = extracted(file);
        assert_eq!(facts.header.parse, ParseStatus::Valid, "{file:?}");
        assert_eq!(facts.imports.len(), 1, "{file:?}");
    }
}

/// The first two lines, where a declaration is read, end at a carriage return and a line feed, at a bare carriage return and at a line feed, as Python's own lines do.
///
/// Scenario: the members are eight files that each hold an import, with `latin-1` declared on one line. Four declare it on their second line: under an empty first line ended by a bare carriage return; under a comment ended so; under a comment ended by a carriage return and a line feed, read as one line end; and under a comment ended by a bare carriage return, with a line feed after the declaration. Four declare it on their third line, where it is not read: under two comments ended by bare carriage returns; under one ended by a carriage return and a line feed and one by a bare carriage return; under one ended by a bare carriage return and one by a line feed; and under an empty line ended by a bare carriage return and a comment ended by a line feed.
///
/// Expected behavior:
/// - each of the first four is `Encoded`, naming `latin-1`, and holds nothing else;
/// - each of the last four is valid, and holds its one import.
#[test]
fn the_first_two_lines_end_at_each_of_python_s_three_line_ends() {
    let second: [&[u8]; 4] = [
        b"\r# coding: latin-1\rimport a\r",
        b"#\r# coding: latin-1\rimport a\r",
        b"#\r\n# coding: latin-1\r\nimport a\r\n",
        b"#\r# coding: latin-1\nimport a\n",
    ];
    let third: [&[u8]; 4] = [
        b"#\r#\r# coding: latin-1\rimport a\r",
        b"#\r\n#\r# coding: latin-1\nimport a\n",
        b"#\r#\n# coding: latin-1\nimport a\n",
        b"\r#\n# coding: latin-1\nimport a\n",
    ];

    for file in second {
        let facts = extracted(file);
        assert_eq!(facts.header.parse, encoded("latin-1"), "{file:?}");
        assert!(silent(&facts), "{file:?}");
    }
    for file in third {
        let facts = extracted(file);
        assert_eq!(facts.header.parse, ParseStatus::Valid, "{file:?}");
        assert_eq!(facts.imports.len(), 1, "{file:?}");
    }
}
