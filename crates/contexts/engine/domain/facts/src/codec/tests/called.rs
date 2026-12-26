// SPDX-License-Identifier: MIT OR Apache-2.0
//! What minor 5 appends: the calls that import, list or run modules by
//! their names, their bytes written out by hand from postcard's wire
//! format, after the whole of minor 4's list and before the empty list of
//! minors 6 and 7; minor 4's bytes of the same
//! file read with the list of minor 5 empty; and the one check of coherence
//! over what a call holds. The seal is the first 8 bytes of the SHA-256 of
//! the version and of every byte after the seal, as Python's `hashlib`
//! gives it for the bytes written out here, and the content id the SHA-256
//! of the module's bytes.

use std::num::NonZeroU32;

use super::plugin::{at, hex, latin, sealed};
use crate::{
    Anchor, Body, Call, Callee, ContentId, DecodeError, Enclosure, EncodeError, Extractor, Facts,
    Header, Import, Imported, Literal, ParseStatus, Values, Within,
};

/// A module that imports a module by its name.
const CALLING: &str = "import importlib\n\nimportlib.import_module(\"pkg.plugins\")\n";

/// The SHA-256 of [`CALLING`]'s 57 bytes.
const CALLING_ID: &str = "460b90a71f07f99e756fe5ac2a36eb1cc1d3860ba170ba9603f1ec87028760cf";

/// The seal of [`CALLING`]'s facts under version 2.7.
const CALLING_SEAL: &str = "4f4561d53dee82a4";

/// What the writer and the reader say of facts of a file whose text was not
/// read that say anything.
const SAYS_NOTHING: &str = "a file whose text was not read says nothing, and these facts hold an enclosure, a definition, an import, a name list, a cap, a string, a chain, a fixture, a request, a pragma, a folded string, a clause that catches, names installed at load, a main guard or a call";

/// What the writer and the reader say of facts that name an enclosure that
/// they do not hold.
const STANDS_NOWHERE: &str = "a definition, an import, a string, a chain, a fixture, a request, a folded string, a call or an enclosure stands in an enclosure that the facts do not hold before it, or a fixture's body is none of them";

/// What the writer and the reader say of a value that names an import that
/// the facts do not hold, or whose known strings are not each once in order.
const MISREAD: &str = "a folded string or a call starts with an import that the facts do not hold, or its known strings are not each once and in order";

/// What the writer and the reader say of a call that ends before it starts,
/// or of calls out of the order of where they start.
const NO_CALL: &str = "a call ends on a line before the one that it starts on, or the calls are not in the order of where they start";

/// Returns the line `line`, which is not 0.
fn line(line: u32) -> NonZeroU32 {
    NonZeroU32::new(line).unwrap()
}

/// Returns the call of [`CALLING`]: `import_module`, as written, of the
/// one known string `pkg.plugins`, on line 3.
fn importing() -> Call {
    Call {
        callee: Callee::ImportModule,
        called: Some("importlib.import_module".to_owned()),
        start: None,
        value: Values::Known(vec!["pkg.plugins".to_owned()]),
        place: at(3, 1),
        last: line(3),
        within: None,
    }
}

/// Returns [`CALLING`]'s facts, under extractor 7: its import, its dotted
/// string and its one call.
fn calling() -> Facts {
    Facts {
        header: Header {
            extractor: Extractor::new(7),
            content: ContentId::of(CALLING.as_bytes()),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        enclosures: Vec::new(),
        definitions: Vec::new(),
        imports: vec![Import {
            imported: Imported::Module {
                module: "importlib".to_owned(),
                alias: None,
            },
            place: at(1, 1),
            within: None,
            lazy: false,
            used_while_loading: None,
        }],
        lazy_modules: Vec::new(),
        all: Vec::new(),
        strings: vec![Literal {
            text: "pkg.plugins".to_owned(),
            place: at(3, 25),
            within: None,
        }],
        chains: Vec::new(),
        fixtures: Vec::new(),
        requests: Vec::new(),
        pytest_plugins: Vec::new(),
        pragmas: Vec::new(),
        folded: Vec::new(),
        catching: Vec::new(),
        installs: false,
        main_guards: Vec::new(),
        calls: vec![importing()],
        pragmas_within: Vec::new(),
        named_guards: Vec::new(),
    }
}

/// Returns the bytes of [`CALLING`]'s fields through minor 4: what minor 4
/// writes after its version and its seal.
fn through_minor_4() -> Vec<u8> {
    [
        &[0x07][..], // extractor 7
        &hex(CALLING_ID),
        &[0x00, 0x00], // Valid, no cap
        &[0x00, 0x00], // no enclosure, no definition
        &[0x01, 0x00], // one import: Module
        &[0x09],       // a text of nine bytes
        b"importlib",
        &[0x00, 0x01, 0x01], // no alias, line 1, column 1
        &[0x00, 0x00, 0x00], // in no enclosure, not lazy, unused
        &[0x00, 0x00],       // no lazy module, no public name
        &[0x01, 0x0b],       // one string, of eleven bytes
        b"pkg.plugins",
        &[0x03, 0x19, 0x00], // line 3, column 25, in no enclosure
        &[0x00; 5],          // the other five empty lists of minor 1
        &[0x00],             // the empty list of minor 2
        &[0x00, 0x00],       // minor 3: no clause that catches; installs nothing
        &[0x00],             // no main guard
    ]
    .concat()
}

/// Minor 5 appends the calls after the whole of minor 4's list, each as its callee's index, what is called, its anchor, its value, its place, its last line and its enclosure.
///
/// Scenario: the facts of a module of 57 bytes, `import importlib` and `importlib.import_module("pkg.plugins")` two lines below it, are built by hand, with the call `import_module`, its value the one known string, and encoded; the bytes expected are written out from the wire format, field by field.
///
/// Expected behavior:
/// - the module holds 57 bytes;
/// - the bytes are exactly the version 2.7, the seal, minor 4's fields, then one call: `ImportModule`, index 2; the text `importlib.import_module`; no anchor; `Known`, index 0, with one text; line 3, column 1; last line 3; in no enclosure; then the empty lists of minor 6 and minor 7: 140 bytes;
/// - they read back as the facts that wrote them.
#[test]
fn minor_5_appends_the_calls_after_the_whole_of_minor_4_s_list() {
    let facts = calling();
    let expected = [
        &[0x02, 0x07][..],
        &hex(CALLING_SEAL),
        &through_minor_4(),
        &[0x01, 0x02], // one call: ImportModule
        &[0x01, 0x17], // called, a text of 23 bytes
        b"importlib.import_module",
        &[0x00],             // no anchor
        &[0x00, 0x01, 0x0b], // Known, one text of eleven bytes
        b"pkg.plugins",
        &[0x03, 0x01, 0x03, 0x00], // line 3, column 1, last line 3, in no enclosure
        &[0x00, 0x00],             // no place of a pragma, no named guard
    ]
    .concat();

    let encoded = facts.encode().unwrap();

    assert_eq!(CALLING.len(), 57);
    assert_eq!(encoded, expected);
    assert_eq!(encoded.len(), 140);
    assert_eq!(Facts::decode(&encoded), Ok(facts));
}

/// A reader of minor 5 reads the bytes of minor 4 with the list that minor 5 appends empty.
///
/// Scenario: the fields of a module's facts through minor 4 are sealed under version 2.4 and read; then the same bytes with the call after them, sealed under version 2.4.
///
/// Expected behavior:
/// - the first, 92 bytes, reads as the facts with no call;
/// - the second is refused as `Trailing`, minor 4, 48 bytes: minor 4 writes no list of a later minor, so a reader never takes one from its bytes.
#[test]
fn a_reader_of_minor_5_reads_minor_4_s_bytes_with_the_calls_empty() {
    let earlier = sealed(&[0x02, 0x04], &through_minor_4());
    let with_call = calling().encode().unwrap();
    let mislabelled = sealed(
        &[0x02, 0x04],
        &[&through_minor_4()[..], with_call.get(92..).unwrap()].concat(),
    );

    let read = [&earlier, &mislabelled].map(|bytes| Facts::decode(bytes));

    assert_eq!(earlier.len(), 92);
    let bare = Facts {
        calls: Vec::new(),
        ..calling()
    };
    assert_eq!(read[0], Ok(bare));
    assert_eq!(
        read[1],
        Err(DecodeError::Trailing {
            minor: 4,
            bytes: 48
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
/// the words that they refuse it in: facts of a file that is not UTF-8
/// that hold a call; a call in an enclosure that the facts do not hold;
/// one anchored at an import that they do not hold; one whose known
/// strings are out of order; one that ends on a line before its first; and
/// two calls out of the order of where they start.
fn refused() -> [(Facts, &'static str); 6] {
    let with = |calls: Vec<Call>| Facts { calls, ..calling() };
    let not_utf_8 = Facts {
        calls: vec![importing()],
        ..latin()
    };
    let nowhere = Call {
        within: Some(0),
        ..importing()
    };
    let unimported = Call {
        start: Some(Anchor::Imported(1)),
        ..importing()
    };
    let unordered = Call {
        value: Values::Known(vec!["pkg.b".to_owned(), "pkg.a".to_owned()]),
        ..importing()
    };
    let backwards = Call {
        last: line(2),
        ..importing()
    };
    let later = Call {
        place: at(3, 5),
        ..importing()
    };
    [
        (not_utf_8, SAYS_NOTHING),
        (with(vec![nowhere]), STANDS_NOWHERE),
        (with(vec![unimported]), MISREAD),
        (with(vec![unordered]), MISREAD),
        (with(vec![backwards]), NO_CALL),
        (with(vec![later, importing()]), NO_CALL),
    ]
}

/// A call that the facts cannot hold is refused by the writer and the reader alike, in the words of the one check that they share.
///
/// Scenario: each member of [`refused`] is encoded, and its bytes, written with no check and sealed under version 2.7, are read; then the facts with a call in a function's body that they hold, anchored at their one import, ending two lines after it starts, and two calls that start at one place, are encoded and read back.
///
/// Expected behavior:
/// - the writer refuses each member as `Incoherent`, in its words;
/// - the reader refuses each member's bytes as `Incoherent`, in the same words;
/// - the facts that hold together are written and read back as they are.
#[test]
fn a_call_that_the_facts_cannot_hold_is_refused() {
    let members = refused();
    let function = Within::Body(Body::Function {
        name: "load".to_owned(),
    });
    let held = Call {
        start: Some(Anchor::Imported(0)),
        value: Values::Known(vec![String::new(), ".plugins".to_owned()]),
        last: line(5),
        within: Some(0),
        ..importing()
    };
    let holding = Facts {
        enclosures: vec![Enclosure {
            within: function,
            inside: None,
        }],
        calls: vec![held.clone(), held],
        ..calling()
    };

    let written = members.each_ref().map(|(facts, _)| facts.encode());
    let read = members
        .each_ref()
        .map(|(facts, _)| Facts::decode(&unchecked(facts)));
    let kept = holding.encode().map(|bytes| Facts::decode(&bytes));

    for ((said, wrote), read) in members
        .iter()
        .map(|(_, said)| said)
        .zip(&written)
        .zip(&read)
    {
        assert_eq!(wrote, &Err(EncodeError::Incoherent(said)), "{said}");
        assert_eq!(read, &Err(DecodeError::Incoherent(said)), "{said}");
    }
    assert_eq!(kept, Ok(Ok(holding)));
}
