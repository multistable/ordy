// SPDX-License-Identifier: MIT OR Apache-2.0
//! What minor 2 appends: the folded strings, their bytes written out by hand
//! from postcard's wire format, as `golden.rs` and `appended.rs` write those
//! of minor 0 and minor 1; minor 1's bytes of the same file read with the
//! list of minor 2 empty; minor 2's bytes, kept as its golden, read with the
//! lists of minor 3, minor 4 and minor 5 empty; and the one check of coherence over what a folded
//! string holds. Each seal is the first 8 bytes of the SHA-256 of the
//! version and of every byte after the seal, as Python's `hashlib` gives it
//! for the bytes written out here, and the content id is the SHA-256 that
//! `shasum -a 256` gives the module's bytes.

use super::plugin::{at, declared, hex, latin, sealed};
use crate::{
    Anchor, Body, Chain, ContentId, DecodeError, Defined, Definition, Enclosure, EncodeError,
    Extractor, Facts, Folded, Header, Import, Imported, ParseStatus, Values, Within,
};

/// A module that folds a string under a constant, after `__name__` and
/// after an imported module's name.
const FOLDING: &str = r#"import plugins

KIND = "csv"
NAME = f"plugins.{KIND}"
LOADER = "%s.load" % __name__


def find():
    return f"{plugins.__name__}.{KIND}"
"#;

/// The SHA-256 of [`FOLDING`]'s 138 bytes.
const FOLDING_ID: &str = "14c76bcd8337f67df6fed1936258c4469d31f06931d53933e1a8ca864af2c994";

/// The seal of [`FOLDING`]'s facts under version 2.2.
const FOLDING_SEAL: &str = "26706dd778421b77";

/// The seal of [`FOLDING`]'s facts under version 2.1, which holds no list of
/// minor 2.
const FOLDING_SEAL_1: &str = "6661c3ecc900c1a5";

/// What the writer and the reader say of facts of a file whose text was not
/// read that say anything.
const SAYS_NOTHING: &str = "a file whose text was not read says nothing, and these facts hold an enclosure, a definition, an import, a name list, a cap, a string, a chain, a fixture, a request, a pragma, a folded string, a clause that catches, names installed at load, a main guard or a call";

/// What the writer and the reader say of facts that name an enclosure that
/// they do not hold.
const STANDS_NOWHERE: &str = "a definition, an import, a string, a chain, a fixture, a request, a folded string, a call or an enclosure stands in an enclosure that the facts do not hold before it, or a fixture's body is none of them";

/// What the writer and the reader say of a folded string that names an
/// import that the facts do not hold, or whose known strings are not each
/// once and in order.
const MISREAD: &str = "a folded string or a call starts with an import that the facts do not hold, or its known strings are not each once and in order";

/// Returns a text of `text`.
fn owned(text: &str) -> String {
    text.to_owned()
}

/// Returns known strings of `texts`, in the order given.
fn known(texts: &[&str]) -> Values {
    Values::Known(texts.iter().map(|text| owned(text)).collect())
}

/// Returns [`FOLDING`]'s facts, without the folded strings that minor 2
/// appends.
fn unfolded() -> Facts {
    Facts {
        header: Header {
            extractor: Extractor::new(7),
            content: ContentId::of(FOLDING.as_bytes()),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        enclosures: vec![Enclosure {
            within: Within::Body(Body::Function {
                name: owned("find"),
            }),
            inside: None,
        }],
        definitions: [
            (Defined::Assignment, "KIND", 3, 1),
            (Defined::Assignment, "NAME", 4, 1),
            (Defined::Assignment, "LOADER", 5, 1),
            (Defined::Function, "find", 8, 5),
        ]
        .map(|(defined, name, line, column)| Definition {
            defined,
            name: owned(name),
            place: at(line, column),
            within: None,
        })
        .into(),
        imports: vec![Import {
            imported: Imported::Module {
                module: owned("plugins"),
                alias: None,
            },
            place: at(1, 1),
            within: None,
            lazy: false,
            used_while_loading: None,
        }],
        lazy_modules: Vec::new(),
        all: Vec::new(),
        strings: Vec::new(),
        chains: vec![Chain {
            text: owned("plugins.__name__"),
            place: at(9, 15),
            within: Some(0),
        }],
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

/// Returns [`FOLDING`]'s facts: three folded strings, one with no anchor,
/// one after `__name__` and one after the name of the module that the
/// first import binds.
fn folding() -> Facts {
    Facts {
        folded: vec![
            Folded {
                start: None,
                value: known(&["plugins.csv"]),
                place: at(4, 8),
                within: None,
            },
            Folded {
                start: Some(Anchor::Module),
                value: known(&[".load"]),
                place: at(5, 10),
                within: None,
            },
            Folded {
                start: Some(Anchor::Imported(0)),
                value: known(&[".csv"]),
                place: at(9, 12),
                within: Some(0),
            },
        ],
        ..unfolded()
    }
}

/// Returns the parts, one after the other.
fn joined(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

/// Returns a text's bytes as postcard writes them: the length, under 128 here, then the text.
fn text(text: &str) -> Vec<u8> {
    let mut bytes = vec![u8::try_from(text.len()).unwrap()];
    bytes.extend_from_slice(text.as_bytes());
    bytes
}

/// Returns the bytes of [`FOLDING`]'s facts up to the end of minor 1's
/// lists: the header, one body, four definitions, one import, two empty
/// name lists, then minor 1's lists, of which the chains alone hold one.
fn through_minor_1() -> Vec<u8> {
    joined(&[
        &[0x07], // extractor 7
        &hex(FOLDING_ID),
        &[0x00, 0x00], // Valid, no cap
        &[0x01],       // one enclosure
        &[0x00, 0x01], // Body, Function
        &text("find"),
        &[0x00], // inside nothing
        &[0x04], // four definitions
        &[0x02], // Assignment
        &text("KIND"),
        &[0x03, 0x01, 0x00], // line 3, column 1, in no enclosure
        &[0x02],             // Assignment
        &text("NAME"),
        &[0x04, 0x01, 0x00], // line 4, column 1, in no enclosure
        &[0x02],             // Assignment
        &text("LOADER"),
        &[0x05, 0x01, 0x00], // line 5, column 1, in no enclosure
        &[0x01],             // Function
        &text("find"),
        &[0x08, 0x05, 0x00], // line 8, column 5, in no enclosure
        &[0x01, 0x00],       // one import, Module
        &text("plugins"),
        &[0x00, 0x01, 0x01, 0x00, 0x00, 0x00], // no alias, line 1, column 1, in no enclosure, not lazy, unused
        &[0x00, 0x00],                         // no statement of either name list
        &[0x00, 0x01],                         // no string; one chain
        &text("plugins.__name__"),
        &[0x09, 0x0f, 0x01, 0x00], // line 9, column 15, in enclosure 0
        &[0x00, 0x00, 0x00, 0x00], // no fixture, request, plugin list or pragma
    ])
}

/// Returns the bytes of the folded strings that minor 2 appends of
/// [`FOLDING`]'s facts.
fn folded_strings() -> Vec<u8> {
    joined(&[
        &[0x03],             // three folded strings
        &[0x00, 0x00, 0x01], // no anchor; Known, one string
        &text("plugins.csv"),
        &[0x04, 0x08, 0x00],       // line 4, column 8, in no enclosure
        &[0x01, 0x00, 0x00, 0x01], // an anchor, Module; Known, one string
        &text(".load"),
        &[0x05, 0x0a, 0x00],             // line 5, column 10, in no enclosure
        &[0x01, 0x02, 0x00, 0x00, 0x01], // an anchor, Imported, import 0; Known, one string
        &text(".csv"),
        &[0x09, 0x0c, 0x01, 0x00], // line 9, column 12, in enclosure 0
    ])
}

/// Minor 2 appends the folded strings after the whole of minor 1's lists, each folded string's fields in the order of its type.
///
/// Scenario: the facts of a module of 138 bytes that folds a string under a constant in an f-string, a `%` template after `__name__`, and an f-string in a function after the name of the module that its import binds, are built by hand and encoded; the bytes expected are written out from the wire format, field by field.
///
/// Expected behavior:
/// - the module holds 138 bytes;
/// - minor 2's bytes, the version 2.2, the seal, the fields of minor 0 and the lists of minor 1, then the three folded strings, as written out below, 184 of them, read as the facts, their lists of minor 3, minor 4 and minor 5 empty;
/// - the facts are written as the same fields under version 2.7, then six bytes, for the empty lists of minors 3 to 7 and for a file that installs nothing, sealed: 190 bytes;
/// - they read back as the facts that wrote them.
#[test]
fn minor_2_appends_the_folded_strings_after_the_whole_of_minor_1_s_lists() {
    let facts = folding();
    let lists = joined(&[&through_minor_1(), &folded_strings()]);
    let minor_2 = joined(&[&[0x02, 0x02], &hex(FOLDING_SEAL), &lists]);

    let encoded = facts.encode().unwrap();

    assert_eq!(FOLDING.len(), 138);
    assert_eq!(minor_2.len(), 184);
    assert_eq!(Facts::decode(&minor_2), Ok(facts.clone()));
    assert_eq!(
        encoded,
        sealed(&[0x02, 0x07], &joined(&[&lists, &[0x00; 6]]))
    );
    assert_eq!(encoded.len(), 190);
    assert_eq!(Facts::decode(&encoded), Ok(facts));
}

/// A reader of minor 2 reads the bytes of minor 1 with the list that minor 2 appends empty.
///
/// Scenario: the fields of minor 0 and the lists of minor 1 of a module's facts are written out under version 2.1 with their seal and read; then the same bytes with the folded strings after them, sealed under version 2.1.
///
/// Expected behavior:
/// - the first, 138 bytes, reads as the facts with no folded string;
/// - the second is refused as `Trailing`, minor 1: minor 1 writes no list of minor 2, so a reader never takes one from its bytes.
#[test]
fn a_reader_of_minor_2_reads_minor_1_s_bytes_with_the_folded_strings_empty() {
    let earlier = joined(&[&[0x02, 0x01], &hex(FOLDING_SEAL_1), &through_minor_1()]);
    let folded = folded_strings();
    let mislabelled = sealed(&[0x02, 0x01], &joined(&[&through_minor_1(), &folded]));

    let read = [&earlier, &mislabelled].map(|bytes| Facts::decode(bytes));

    assert_eq!(earlier.len(), 138);
    assert_eq!(read[0], Ok(unfolded()));
    assert_eq!(
        read[1],
        Err(DecodeError::Trailing {
            minor: 1,
            bytes: folded.len()
        })
    );
}

/// Returns the bytes of `facts` in the wire format, sealed under version
/// 2.7, with no check: what the crate's own writer writes of no facts that
/// do not hold together.
fn unchecked(facts: &Facts) -> Vec<u8> {
    sealed(&[0x02, 0x07], &postcard::to_allocvec(facts).unwrap())
}

/// Returns the members that the writer and the reader refuse, each with
/// the words that they refuse it in: facts of a file that is not UTF-8 and
/// of one that declares another encoding, each holding one folded string;
/// a folded string in an enclosure that the facts do not hold; one that
/// starts with the import after the last that they hold; and one whose two
/// known strings stand in the other order, and one that lists a string
/// twice.
fn refused() -> [(Facts, &'static str); 6] {
    let one = folding().folded[0].clone();
    let mut not_utf_8 = latin();
    not_utf_8.folded.push(one.clone());
    let mut declares = declared();
    declares.folded.push(one.clone());
    let mut nowhere = folding();
    nowhere.folded[0].within = Some(1);
    let mut past = folding();
    past.folded[2].start = Some(Anchor::Imported(1));
    let mut reversed = folding();
    reversed.folded[0].value = known(&["plugins.json", "plugins.csv"]);
    let mut twice = folding();
    twice.folded[0].value = known(&["plugins.csv", "plugins.csv"]);
    [
        (not_utf_8, SAYS_NOTHING),
        (declares, SAYS_NOTHING),
        (nowhere, STANDS_NOWHERE),
        (past, MISREAD),
        (reversed, MISREAD),
        (twice, MISREAD),
    ]
}

/// A folded string that the facts cannot hold is refused by the writer and the reader alike.
///
/// Scenario: the members are six facts, each holding a folded string that they cannot: in the facts of a file that is not UTF-8, and of one that declares another encoding; in an enclosure that the facts do not hold; starting with the import after the last that they hold; with two known strings in the other order; and with one known string twice. Each is encoded, and each is read from bytes written in the wire format with no check. Beside them, facts whose folded strings start with the last import that they hold and list two known strings in order are encoded and read back.
///
/// Expected behavior:
/// - the writer refuses each of the six as `Incoherent`: the first two saying that a file whose text was not read says nothing, the third that something stands in an enclosure that the facts do not hold before it, and the last three that a folded string starts with an import that the facts do not hold or lists its known strings otherwise than once and in order;
/// - the reader refuses each of the six in the same words;
/// - the facts whose folded strings hold together are written and read back.
#[test]
fn a_folded_string_that_the_facts_cannot_hold_is_refused() {
    let members = refused();
    let mut held = folding();
    held.folded[0].value = known(&["plugins.csv", "plugins.json"]);

    let written = members.each_ref().map(|(facts, _)| facts.encode());
    let read = members
        .each_ref()
        .map(|(facts, _)| Facts::decode(&unchecked(facts)));
    let kept = held.encode().map(|bytes| Facts::decode(&bytes));

    for (member, (_, said)) in members.iter().enumerate() {
        assert_eq!(
            written[member],
            Err(EncodeError::Incoherent(said)),
            "member {member}"
        );
        assert_eq!(
            read[member],
            Err(DecodeError::Incoherent(said)),
            "member {member}"
        );
    }
    assert_eq!(kept, Ok(Ok(held)));
}
