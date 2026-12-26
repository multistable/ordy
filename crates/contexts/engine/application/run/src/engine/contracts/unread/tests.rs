// SPDX-License-Identifier: MIT OR Apache-2.0
//! The words of a file that was not read whole, by its cause (5.5 of `docs/spec/compat.md`).

use std::num::NonZeroU32;

use facts::{Cap, ContentId, Extractor, Header, ParseStatus, Unparsed};

use super::why;

/// The words of a file that was not read whole are import-linter's where Python's grammar refuses it, and else say what ordy could not read.
///
/// Scenario: the file `app/cache.py`, of the lines `x = 1`, `y = 2`, `  def f(:`, an empty one and one of 129 letters, the second ended by a bare `\r` and each other but the last by `\r\n`, is given as not admitted at lines 4 and 3, then at line 4 alone, then at line 5; as not UTF-8 at its byte 19; as one that declares `latin-1`; as capped at line 2; and as read whole.
///
/// Expected behavior:
/// - the first is a syntax error of line 3 with the line's text, less the spaces around it, the second one of line 4 with none, and the third one of line 5 with its first 128 letters and `…`;
/// - each other says that ordy could not read the file, and why, and none says that it holds a syntax error;
/// - the file read whole meanwhile is said to be one that was not, with no cause.
#[test]
fn each_cause_of_a_file_not_read_whole_has_words_that_are_true_of_it() {
    let line = |line| NonZeroU32::new(line).unwrap();
    let invalid = |lines: &[u32]| {
        let unparsed = lines.iter().map(|at| Unparsed {
            line: line(*at),
            message: "Expected a parameter".to_owned(),
        });
        ParseStatus::Invalid(unparsed.collect())
    };
    let latin = ParseStatus::Encoded {
        encoding: "latin-1".to_owned(),
    };
    let deep = Cap::Depth {
        bound: 200,
        line: line(2),
    };
    let causes = [
        (invalid(&[4, 3]), vec![]),
        (invalid(&[4]), vec![]),
        (invalid(&[5]), vec![]),
        (ParseStatus::NotUtf8 { offset: 19 }, vec![]),
        (latin, vec![]),
        (ParseStatus::Valid, vec![deep]),
        (ParseStatus::Valid, vec![]),
    ];

    let text = format!("x = 1\r\ny = 2\r  def f(:\r\n\r\n{}", "a".repeat(129));

    let said = causes.map(|(parse, caps)| {
        let header = Header {
            extractor: Extractor::new(1),
            content: ContentId::of(b""),
            parse,
            caps,
        };
        why("app/cache.py", text.as_bytes(), &header)
    });

    let cut = format!("Syntax error in app/cache.py, line 5: {}…", "a".repeat(128));
    assert_eq!(
        said,
        [
            "Syntax error in app/cache.py, line 3: def f(:",
            "Syntax error in app/cache.py, line 4",
            &cut,
            "ordy could not read app/cache.py: it is not UTF-8 at its byte 19, counted from 0.",
            "ordy could not read app/cache.py: it declares the encoding latin-1, and ordy reads UTF-8 alone.",
            "ordy could not read app/cache.py whole: the statement at its line 2 nests deeper than ordy reads.",
            "ordy could not read app/cache.py whole.",
        ]
    );
}
