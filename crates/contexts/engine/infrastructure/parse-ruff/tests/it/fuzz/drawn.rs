// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the fuzz draws and how it reads each input: the sources, the pieces
//! and the mutations, the census of what the answers were read as, and the
//! inputs of each seed, drawn whole and in their order, so that a test of a
//! part of a seed's inputs reads them as the whole seed draws them.

use std::ops::Range;

use facts::{Facts, ParseStatus};
use ordy_parse_ruff::extract;

use crate::given::on_the_parser_s_stack;

/// The sources that the mutations start from: the public sample of the
/// benchmark, and the three sources of the goldens.
pub(super) const SOURCES: [&str; 4] = [
    include_str!("../../../benches/sample/grammar.py"),
    include_str!("../goldens/plugin.py"),
    include_str!("../goldens/settings.py"),
    include_str!("../goldens/package.py"),
];

/// Pieces of Python that a drawn text is made of: keywords, names,
/// brackets, operators, strings, line ends and indentation.
pub(super) const PIECES: [&str; 64] = [
    "import ",
    "from ",
    "as ",
    "lazy ",
    "a",
    "b.c",
    ".",
    "..",
    "*",
    "(",
    ")",
    "[",
    "]",
    "{",
    "}",
    ":",
    ",",
    ";",
    "=",
    "+=",
    "-=",
    ":=",
    "->",
    "@",
    "\n",
    "\n    ",
    "\n        ",
    "\r\n",
    "\r",
    "\t",
    " ",
    "\\\n",
    "#c\n",
    "if ",
    "elif ",
    "else",
    "try",
    "except ",
    "finally",
    "class ",
    "def ",
    "lambda ",
    "yield ",
    "for ",
    "in ",
    "while ",
    "with ",
    "match ",
    "case ",
    "not ",
    "del ",
    "type ",
    "async ",
    "await ",
    "TYPE_CHECKING",
    "__all__",
    "__lazy_modules__",
    "\"s\"",
    "f\"{",
    "}\"",
    "t\"{",
    "é",
    "\u{feff}",
    "pass",
];

/// What a set of answers held, counted.
#[derive(Default)]
pub(super) struct Census {
    /// The answers whose file is valid.
    pub(super) valid: usize,
    /// The answers whose file the grammar refuses somewhere.
    pub(super) invalid: usize,
    /// The answers whose file is not UTF-8, or declares another encoding.
    pub(super) not_read: usize,
    /// The imports of all the answers.
    pub(super) imports: usize,
    /// The definitions of all the answers.
    pub(super) definitions: usize,
}

impl Census {
    /// Counts `facts`.
    pub(super) fn count(&mut self, facts: &Facts) {
        match facts.header.parse {
            ParseStatus::Valid => self.valid += 1,
            ParseStatus::Invalid(_) => self.invalid += 1,
            ParseStatus::NotUtf8 { .. } | ParseStatus::Encoded { .. } => self.not_read += 1,
        }
        self.imports += facts.imports.len();
        self.definitions += facts.definitions.len();
    }
}

/// Returns the facts of `bytes`, after asserting that a second reading of
/// the same bytes gives the same facts, and that the facts encode and read
/// back as written; both readings on the parser's stack.
pub(super) fn assert_answered(bytes: &[u8]) -> Facts {
    let (facts, again) = on_the_parser_s_stack(|| (extract(bytes), extract(bytes)));
    assert_eq!(again, facts, "{bytes:?}");
    let encoded = facts.encode();
    let read = encoded.as_deref().map(Facts::decode);
    assert_eq!(read, Ok(Ok(facts.clone())), "{bytes:?}");
    facts
}

/// Returns `source` after one drawn mutation: a run of bytes removed, a
/// line written twice, two lines exchanged, a piece of [`PIECES`] put in,
/// one byte set to a drawn value, or the text cut short.
pub(super) fn mutated(source: &str, random: &mut fastrand::Rng) -> Vec<u8> {
    let mut bytes = source.as_bytes().to_vec();
    let at = random.usize(..bytes.len().max(1));
    match random.u8(..6) {
        0 => {
            let end = (at + random.usize(..40)).min(bytes.len());
            bytes.drain(at.min(end)..end);
        }
        1 => {
            let lines: Vec<&str> = source.split_inclusive('\n').collect();
            let twice = random.usize(..lines.len());
            let mut text = String::new();
            for (line, written) in lines.iter().enumerate() {
                text.push_str(written);
                if line == twice {
                    text.push_str(written);
                }
            }
            bytes = text.into_bytes();
        }
        2 => {
            let mut lines: Vec<&str> = source.split_inclusive('\n').collect();
            let (one, two) = (random.usize(..lines.len()), random.usize(..lines.len()));
            lines.swap(one, two);
            bytes = lines.concat().into_bytes();
        }
        3 => {
            let piece = random.choice(PIECES).unwrap_or_default();
            for (offset, byte) in piece.bytes().enumerate() {
                bytes.insert((at + offset).min(bytes.len()), byte);
            }
        }
        4 => {
            if let Some(byte) = bytes.get_mut(at) {
                *byte = random.u8(..);
            }
        }
        _ => bytes.truncate(at),
    }
    bytes
}

/// The pieces that a text which is not well formed is made of: openings
/// that nothing closes, closings of another kind, fields left open, a
/// `lambda` with no colon, a word written against a number, and lines made
/// deeper in each way.
pub(super) const BROKEN: [&str; 26] = [
    "[),",
    "{),",
    "f(],",
    "[},",
    "[)\n",
    "(lambda ) : ",
    "[lambda ] : ",
    "lambda\n: (",
    "x = f'''{a'''\n",
    "x = t\"\"\"{a!r\"\"\"\n",
    "f\"{",
    "(",
    "[",
    "{0: ",
    "-",
    "not ",
    "lambda: ",
    "a + ",
    ".b",
    "async ",
    "yield a, ",
    "x = f(\n",
    ")\n",
    "'''",
    "0if 0else ",
    "1e5if 1jelse ",
];

/// Returns the 1,500 texts drawn from seed 2, each made of up to 40 pieces
/// of [`PIECES`] in a drawn order.
pub(super) fn pieces_of_python() -> Vec<String> {
    let mut random = fastrand::Rng::with_seed(2);
    (0..1_500)
        .map(|_| {
            let pieces = random.usize(..41);
            (0..pieces)
                .map(|_| {
                    PIECES
                        .get(random.usize(..PIECES.len()))
                        .copied()
                        .unwrap_or_default()
                })
                .collect()
        })
        .collect()
}

/// Returns the mutations that seed 3 draws, 100 of each of [`SOURCES`] in
/// their order, by source.
pub(super) fn mutations() -> Vec<Vec<Vec<u8>>> {
    let mut random = fastrand::Rng::with_seed(3);
    SOURCES
        .iter()
        .map(|source| (0..100).map(|_| mutated(source, &mut random)).collect())
        .collect()
}

/// One run of a text that is not well formed: its piece, how its
/// repetitions are made deeper, and how many there are.
pub(super) type Run = (&'static str, u8, usize);

/// Returns the runs of each of the 40 texts that seed 4 draws, one to four
/// runs each, in their order.
pub(super) fn broken_runs() -> Vec<Vec<Run>> {
    let mut random = fastrand::Rng::with_seed(4);
    (0..40)
        .map(|_| {
            (0..random.usize(1..5))
                .map(|_| {
                    let piece = random.choice(BROKEN).unwrap_or_default();
                    let deeper = random.u8(..9);
                    (piece, deeper, random.usize(..3_000))
                })
                .collect()
        })
        .collect()
}

/// Returns the text of `runs`: each piece repeated, each repetition of a
/// third of the runs ended with a line end and one space more of
/// indentation, after a form feed, after a backslash or after neither.
pub(super) fn broken(runs: &[Run]) -> String {
    let mut text = String::new();
    for (piece, deeper, repetitions) in runs {
        for level in 0..*repetitions {
            text.push_str(piece);
            let spaces = " ".repeat(level + 1);
            let before = match deeper {
                0 => "\n",
                1 => "\n\x0c",
                2 => "\n\\\n",
                _ => continue,
            };
            text.push_str(before);
            text.push_str(&spaces);
        }
    }
    text
}

/// Returns whether `parts` cover the places of `length` inputs, each once,
/// in their order.
pub(super) fn covers(parts: &[Range<usize>], length: usize) -> bool {
    let mut next = 0;
    for part in parts {
        if part.start != next || part.end <= part.start {
            return false;
        }
        next = part.end;
    }
    next == length
}
