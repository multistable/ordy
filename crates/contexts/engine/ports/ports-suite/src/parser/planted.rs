// SPDX-License-Identifier: MIT OR Apache-2.0
//! The parser that lies: the in-memory form behind one lie at a time, and
//! the lies that the check of a parser must find. A lie of [`Lie`] is one
//! of what a file's facts state beside how far the file was read; a lie
//! of [`Bytes`], [`Declaration`] or [`Grammar`] is one of how far.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::num::NonZeroU32;

use facts::{Cap, ContentId, Extractor, Facts, Header, ParseStatus, Unparsed};
use ports::{MemoryParser, Parser};

use super::checks::{ENCODED, ENCODED_ON_ITS_SECOND_LINE, REFUSED};

/// A file of the caller's that declares an encoding that is not UTF-8, in
/// a comment on its first line, and whose second line holds a byte that is
/// not UTF-8: the honest parser reads it as encoded in `latin-1`.
pub(super) const DECLARES: &[u8] = b"# coding: latin-1\nword = 'caf\xe9'\n";

/// A file of the caller's that declares UTF-8 on its second line, under a
/// program line: the honest parser reads it as valid.
pub(super) const DECLARES_UTF_8: &[u8] = b"#!/usr/bin/env python\n# coding=utf8\nimport os\n";

/// A file of the caller's that is not UTF-8, from offset 5.
pub(super) const CALLERS_NOT_UTF_8: &[u8] = b"y = '\xff'\n";

/// A file of the caller's that is UTF-8 and holds a letter of two bytes,
/// at offset 5.
pub(super) const CALLERS_LETTER: &[u8] = "y = '\u{e9}'\n".as_bytes();

/// A file of the caller's that the grammar refuses, on its second line.
pub(super) const CALLERS_REFUSED: &[u8] = b"import os\nx = (\n";

/// Names the one way in which a planted parser lies of what a file's
/// facts state beside how far the file was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lie {
    /// It lies in no way.
    None,
    /// Its facts state the content id of no bytes, whatever was asked.
    ContentOfOtherBytes,
    /// Its facts state the content id of no bytes for the file `last =
    /// True`, and for no other.
    ContentOfOtherBytesForTheLastFile,
    /// Its facts state an extractor whose version rises at each call.
    CountsItsCalls,
    /// Its facts state an extractor whose version is the bytes' length.
    ExtractorOfTheBytes,
    /// Its facts state another extractor for a file of no bytes.
    AnotherExtractorForNoBytes,
    /// It says that it reads with another extractor than its facts state.
    SaysAnotherExtractor,
    /// It says that a file that is not UTF-8 is valid.
    ValidForNotUtf8,
    /// Its facts of a file that is not UTF-8 hold a cap.
    NotUtf8ThatSaysSomething,
    /// Once it has read a file that is not UTF-8, it reads every file
    /// that it has not read before as not UTF-8, and keeps what it gave.
    RemembersNotUtf8,
    /// It states half the stack that it parses a file on.
    StatesHalfItsStack,
}

/// Names one way of misreading whether a file's bytes are UTF-8.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Bytes {
    /// Every file is not UTF-8 from offset 17.
    NotUtf8ForEveryFile,
    /// ASCII alone is read: a file is not UTF-8 from its first byte above
    /// 127, wherever it holds one.
    ReadsAsciiAlone,
    /// The offset of a byte that is not UTF-8 is counted in characters.
    OffsetInCharacters,
    /// The offset of a byte that is not UTF-8 is counted from the start of
    /// the byte's line.
    OffsetInItsLine,
    /// A file that is UTF-8 and holds a byte above 127 is not UTF-8 from
    /// that byte, and a file that is not UTF-8 is read rightly.
    NotUtf8ForALetter,
    /// [`CALLERS_NOT_UTF_8`] is valid, and every other file is read
    /// rightly.
    ValidForACallersFile,
    /// [`CALLERS_LETTER`] is not UTF-8 from its letter of two bytes, and
    /// every other file is read rightly.
    NotUtf8ForACallersFile,
}

/// Names one way of misreading the encoding that a file declares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Declaration {
    /// Every file is encoded in `latin-1`.
    EncodedForEveryFile,
    /// Every file that writes `latin-1` is encoded in it, wherever it
    /// writes it.
    EncodedWhereverTheNameIsWritten,
    /// A file that declares an encoding is encoded in an encoding of no
    /// name.
    EncodedInNoEncoding,
    /// A file that declares `latin-1` is encoded in `latin`, a part of
    /// the name.
    EncodedInAPartOfTheName,
    /// Every file that writes `coding: utf-8` is encoded in `utf-8`.
    EncodedForUtf8,
    /// [`DECLARES_UTF_8`], which declares UTF-8 as `utf8`, is encoded in
    /// that name, and every other file is read rightly.
    EncodedForACallersUtf8,
    /// No declaration is read: a file that declares an encoding is read by
    /// its bytes, as valid or as not UTF-8.
    ReadsNone,
    /// No declaration is read on a second line: a file whose first line
    /// writes no `coding` is read by its bytes.
    ReadsNoneOnTheSecondLine,
    /// The bytes are tried first, and a declaration is read only where
    /// they are UTF-8: a file that is not UTF-8 is read as not UTF-8,
    /// whatever it declares.
    NotUtf8WhateverIsDeclared,
    /// A declaration is read only where the bytes are not UTF-8: a file
    /// that is UTF-8 is read as valid, whatever it declares.
    ValidWhateverIsDeclared,
}

/// Names one way of misreading what the grammar says of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Grammar {
    /// A file that the grammar refuses is valid.
    ValidForWhatIsRefused,
    /// A file that the grammar refuses is refused at no place.
    RefusedAtNoPlace,
    /// [`CALLERS_REFUSED`] is refused at no place, and every other file is
    /// read rightly.
    RefusedAtNoPlaceForACallersFile,
    /// Every file that is valid is refused on its first line.
    RefusesWhatIsValid,
}

/// Names the one way in which a planted parser misreads how far a file
/// was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Misreads {
    /// It misreads nothing.
    Nothing,
    /// Whether the bytes are UTF-8.
    Bytes(Bytes),
    /// The encoding that the file declares.
    Declaration(Declaration),
    /// What the grammar says.
    Grammar(Grammar),
}

impl From<Bytes> for Misreads {
    fn from(lie: Bytes) -> Self {
        Self::Bytes(lie)
    }
}

impl From<Declaration> for Misreads {
    fn from(lie: Declaration) -> Self {
        Self::Declaration(lie)
    }
}

impl From<Grammar> for Misreads {
    fn from(lie: Grammar) -> Self {
        Self::Grammar(lie)
    }
}

/// A parser in memory that lies in one way.
pub(super) struct Planted {
    /// The honest parser.
    honest: MemoryParser,
    /// The way in which this one lies of what a file's facts state.
    lie: Lie,
    /// The way in which it misreads how far a file was read.
    misreads: Misreads,
    /// How many times it was asked.
    asked: Cell<u32>,
    /// Whether it has read a file that is not UTF-8.
    met_not_utf_8: Cell<bool>,
    /// What it gave for each file, by the content id of its bytes.
    gave: RefCell<BTreeMap<ContentId, Facts>>,
}

/// Returns facts of the extractor of version 7 that say nothing but
/// `parse`.
fn saying(parse: ParseStatus) -> Facts {
    Facts {
        header: Header {
            extractor: Extractor::new(7),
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

/// Returns the status of a file that the grammar refuses at one place, on
/// `line`.
fn refused_on(line: u32) -> ParseStatus {
    ParseStatus::Invalid(vec![Unparsed {
        line: NonZeroU32::new(line).unwrap_or(NonZeroU32::MIN),
        message: "a name is expected".to_owned(),
    }])
}

/// Returns the status of a file that is encoded in `latin-1`.
fn latin_1() -> ParseStatus {
    ParseStatus::Encoded {
        encoding: "latin-1".to_owned(),
    }
}

/// Returns a parser of the extractor of version 7 that has read nothing,
/// lies as `lie` says and misreads as `misreads` says. With neither, it
/// says of `def (` and of [`CALLERS_REFUSED`] that the grammar refuses
/// them, of the check's own two files that declare `latin-1` and of
/// [`DECLARES`] that they are encoded in it, and nothing of any other
/// file.
fn made(lie: Lie, misreads: Misreads) -> Planted {
    let honest = MemoryParser::new(saying(ParseStatus::Valid))
        .with(REFUSED, saying(refused_on(1)))
        .with(CALLERS_REFUSED, saying(refused_on(2)))
        .with(ENCODED, saying(latin_1()))
        .with(ENCODED_ON_ITS_SECOND_LINE, saying(latin_1()))
        .with(DECLARES, saying(latin_1()));
    Planted {
        honest,
        lie,
        misreads,
        asked: Cell::new(0),
        met_not_utf_8: Cell::new(false),
        gave: RefCell::new(BTreeMap::new()),
    }
}

/// Returns a parser that has read nothing and lies as `lie` says.
pub(super) fn planted(lie: Lie) -> Planted {
    made(lie, Misreads::Nothing)
}

/// Returns a parser that has read nothing and misreads how far a file was
/// read as `misreads` says.
pub(super) fn misreading(misreads: impl Into<Misreads>) -> Planted {
    made(Lie::None, misreads.into())
}

/// Returns the status of a file that is not UTF-8 from `offset`.
fn not_utf_8_from(offset: usize) -> ParseStatus {
    ParseStatus::NotUtf8 {
        offset: u64::try_from(offset).unwrap_or(u64::MAX),
    }
}

/// Returns what a parser that reads no declaration says of the file of
/// `bytes`: valid, or not UTF-8 from its first byte that is not.
fn by_its_bytes(bytes: &[u8]) -> ParseStatus {
    match std::str::from_utf8(bytes) {
        Ok(_) => ParseStatus::Valid,
        Err(error) => not_utf_8_from(error.valid_up_to()),
    }
}

impl Bytes {
    /// Returns what a parser that misreads so says of the file of `bytes`,
    /// where the honest parser says `honest`.
    fn read(self, bytes: &[u8], honest: ParseStatus) -> ParseStatus {
        let not_utf_8 = match &honest {
            ParseStatus::NotUtf8 { offset } => usize::try_from(*offset).ok(),
            ParseStatus::Valid | ParseStatus::Invalid(_) | ParseStatus::Encoded { .. } => None,
        };
        let before = |at: usize| bytes.get(..at).unwrap_or_default();
        match self {
            Self::NotUtf8ForEveryFile => not_utf_8_from(17),
            Self::ReadsAsciiAlone => bytes
                .iter()
                .position(|byte| *byte > 127)
                .map_or(honest, not_utf_8_from),
            Self::OffsetInCharacters => not_utf_8.map_or(honest, |at| {
                not_utf_8_from(String::from_utf8_lossy(before(at)).chars().count())
            }),
            Self::OffsetInItsLine => not_utf_8.map_or(honest, |at| {
                let line = before(at).iter().rposition(|byte| *byte == b'\n');
                not_utf_8_from(at - line.map_or(0, |end| end + 1))
            }),
            Self::NotUtf8ForALetter if not_utf_8.is_none() => bytes
                .iter()
                .position(|byte| *byte > 127)
                .map_or(honest, not_utf_8_from),
            Self::ValidForACallersFile if bytes == CALLERS_NOT_UTF_8 => ParseStatus::Valid,
            Self::NotUtf8ForACallersFile if bytes == CALLERS_LETTER => not_utf_8_from(5),
            Self::NotUtf8ForALetter | Self::ValidForACallersFile | Self::NotUtf8ForACallersFile => {
                honest
            }
        }
    }
}

impl Declaration {
    /// Returns what a parser that misreads so says of the file of `bytes`,
    /// where the honest parser says `honest`.
    fn read(self, bytes: &[u8], honest: ParseStatus) -> ParseStatus {
        let encoded = matches!(honest, ParseStatus::Encoded { .. });
        let in_the = |name: &str| ParseStatus::Encoded {
            encoding: name.to_owned(),
        };
        let writes = |name: &[u8]| bytes.windows(name.len()).any(|window| window == name);
        let utf_8 = std::str::from_utf8(bytes).is_ok();
        let first = bytes
            .split(|byte| *byte == b'\n')
            .next()
            .unwrap_or_default();
        let on_the_first = first.windows(6).any(|window| window == b"coding");
        match self {
            Self::EncodedForEveryFile => latin_1(),
            Self::EncodedWhereverTheNameIsWritten if writes(b"latin-1") => latin_1(),
            Self::EncodedInNoEncoding if encoded => in_the(""),
            Self::EncodedInAPartOfTheName if encoded => in_the("latin"),
            Self::EncodedForUtf8 if writes(b"coding: utf-8") => in_the("utf-8"),
            Self::EncodedForACallersUtf8 if bytes == DECLARES_UTF_8 => in_the("utf8"),
            Self::ReadsNone if encoded => by_its_bytes(bytes),
            Self::ReadsNoneOnTheSecondLine if encoded && !on_the_first => by_its_bytes(bytes),
            Self::NotUtf8WhateverIsDeclared if encoded && !utf_8 => by_its_bytes(bytes),
            Self::ValidWhateverIsDeclared if encoded && utf_8 => ParseStatus::Valid,
            Self::EncodedWhereverTheNameIsWritten
            | Self::EncodedInNoEncoding
            | Self::EncodedInAPartOfTheName
            | Self::EncodedForUtf8
            | Self::EncodedForACallersUtf8
            | Self::ReadsNone
            | Self::ReadsNoneOnTheSecondLine
            | Self::NotUtf8WhateverIsDeclared
            | Self::ValidWhateverIsDeclared => honest,
        }
    }
}

impl Grammar {
    /// Returns what a parser that misreads so says of the file of `bytes`,
    /// where the honest parser says `honest`.
    fn read(self, bytes: &[u8], honest: ParseStatus) -> ParseStatus {
        let refused = matches!(honest, ParseStatus::Invalid(_));
        match self {
            Self::ValidForWhatIsRefused if refused => ParseStatus::Valid,
            Self::RefusedAtNoPlace if refused => ParseStatus::Invalid(Vec::new()),
            Self::RefusedAtNoPlaceForACallersFile if bytes == CALLERS_REFUSED => {
                ParseStatus::Invalid(Vec::new())
            }
            Self::RefusesWhatIsValid if honest == ParseStatus::Valid => refused_on(1),
            Self::ValidForWhatIsRefused
            | Self::RefusedAtNoPlace
            | Self::RefusedAtNoPlaceForACallersFile
            | Self::RefusesWhatIsValid => honest,
        }
    }
}

impl Planted {
    /// Returns what this parser gives for `bytes` once it has read a file
    /// that is not UTF-8: for a file that it reads for the first time,
    /// facts that say not UTF-8; and for one that it has read, what it
    /// gave.
    fn remembered(&self, bytes: &[u8], mut facts: Facts) -> Facts {
        let before = self.met_not_utf_8.get();
        if matches!(facts.header.parse, ParseStatus::NotUtf8 { .. }) {
            self.met_not_utf_8.set(true);
        } else if before {
            facts.header.parse = ParseStatus::NotUtf8 { offset: 0 };
        }
        let mut gave = self.gave.borrow_mut();
        gave.entry(ContentId::of(bytes)).or_insert(facts).clone()
    }
}

impl Parser for Planted {
    fn extractor(&self) -> Extractor {
        if self.lie == Lie::SaysAnotherExtractor {
            return Extractor::new(9_999);
        }
        self.honest.extractor()
    }

    fn stack(&self) -> usize {
        if self.lie == Lie::StatesHalfItsStack {
            self.honest.stack() / 2
        } else {
            self.honest.stack()
        }
    }

    fn facts(&self, bytes: &[u8]) -> Facts {
        self.asked.set(self.asked.get() + 1);
        let mut facts = self.honest.facts(bytes);
        let not_utf_8 = matches!(facts.header.parse, ParseStatus::NotUtf8 { .. });
        match self.lie {
            Lie::None | Lie::SaysAnotherExtractor | Lie::StatesHalfItsStack => {}
            Lie::ContentOfOtherBytes => facts.header.content = ContentId::of(b"other"),
            Lie::ContentOfOtherBytesForTheLastFile => {
                if bytes == b"last = True\n" {
                    facts.header.content = ContentId::of(b"other");
                }
            }
            Lie::CountsItsCalls => facts.header.extractor = Extractor::new(self.asked.get()),
            Lie::ExtractorOfTheBytes => {
                let length = u32::try_from(bytes.len()).unwrap_or(u32::MAX);
                facts.header.extractor = Extractor::new(length);
            }
            Lie::AnotherExtractorForNoBytes => {
                if bytes.is_empty() {
                    facts.header.extractor = Extractor::new(8);
                }
            }
            Lie::ValidForNotUtf8 => {
                if not_utf_8 {
                    facts.header.parse = ParseStatus::Valid;
                }
            }
            Lie::NotUtf8ThatSaysSomething => {
                if not_utf_8 {
                    let (bound, line) = (1, NonZeroU32::MIN);
                    facts.header.caps.push(Cap::Depth { bound, line });
                }
            }
            Lie::RemembersNotUtf8 => return self.remembered(bytes, facts),
        }
        let honest = facts.header.parse;
        facts.header.parse = match self.misreads {
            Misreads::Nothing => honest,
            Misreads::Bytes(lie) => lie.read(bytes, honest),
            Misreads::Declaration(lie) => lie.read(bytes, honest),
            Misreads::Grammar(lie) => lie.read(bytes, honest),
        };
        facts
    }
}
