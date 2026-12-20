// SPDX-License-Identifier: MIT OR Apache-2.0
//! What minor 6 appends: where each pragma stands, its bytes written out by
//! hand from postcard's wire format, after the whole of minor 5's list;
//! minor 5's bytes of the same file read with every pragma at the top
//! level; and the one check of coherence over what the list holds. The
//! seal is the first 8 bytes of the SHA-256 of the version and of every
//! byte after the seal, as Python's `hashlib` gives it for the bytes
//! written out here, and the content id the SHA-256 of the module's bytes.

use super::plugin::{at, hex, latin, sealed};
use crate::{
    Body, ContentId, DecodeError, Enclosure, EncodeError, Extractor, Facts, Header, ParseStatus,
    Pragma, Within,
};

/// A module whose one declaration stands on a line of a statement in a
/// function's body.
const PLACED: &str = "def load():\n    run()  # ordy: loads(a.b)\n";

/// The SHA-256 of [`PLACED`]'s 42 bytes.
const PLACED_ID: &str = "08fc645cdbefc8f57aead52f5f129b523f99b47b02e22cfb114abfb164c9707a";

/// The seal of [`PLACED`]'s facts under version 2.6.
const PLACED_SEAL: &str = "865e2baf853c4a6a";

/// What the writer and the reader say of facts of a file whose text was not
/// read that say anything.
const SAYS_NOTHING: &str = "a file whose text was not read says nothing, and these facts hold an enclosure, a definition, an import, a name list, a cap, a string, a chain, a fixture, a request, a pragma, a folded string, a clause that catches, names installed at load, a main guard or a call";

/// What the writer and the reader say of a pragma given a place in an
/// enclosure that the facts do not hold, or of more places than pragmas.
const NO_PLACE: &str = "a pragma stands in an enclosure that the facts do not hold, or a place is given to a pragma that the facts do not hold";

/// Returns [`PLACED`]'s declaration: the tool `ordy`, the verb `loads` and
/// the one argument `a.b`, at line 2, column 12.
fn declaring() -> Pragma {
    Pragma {
        tool: "ordy".to_owned(),
        verb: "loads".to_owned(),
        arguments: vec!["a.b".to_owned()],
        place: at(2, 12),
    }
}

/// Returns [`PLACED`]'s facts, under extractor 7: the body of `def load`,
/// and the declaration, which stands in it.
fn placed() -> Facts {
    Facts {
        header: Header {
            extractor: Extractor::new(7),
            content: ContentId::of(PLACED.as_bytes()),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        enclosures: vec![Enclosure {
            within: Within::Body(Body::Function {
                name: "load".to_owned(),
            }),
            inside: None,
        }],
        definitions: Vec::new(),
        imports: Vec::new(),
        lazy_modules: Vec::new(),
        all: Vec::new(),
        strings: Vec::new(),
        chains: Vec::new(),
        fixtures: Vec::new(),
        requests: Vec::new(),
        pytest_plugins: Vec::new(),
        pragmas: vec![declaring()],
        folded: Vec::new(),
        catching: Vec::new(),
        installs: false,
        main_guards: Vec::new(),
        calls: Vec::new(),
        pragmas_within: vec![Some(0)],
    }
}

/// Returns the bytes of [`PLACED`]'s fields through minor 5: what minor 5
/// writes after its version and its seal.
fn through_minor_5() -> Vec<u8> {
    [
        &[0x07][..], // extractor 7
        &hex(PLACED_ID),
        &[0x00, 0x00],       // Valid, no cap
        &[0x01, 0x00, 0x01], // one enclosure: Body, Function
        &[0x04],             // a text of four bytes
        b"load",
        &[0x00],       // inside nothing
        &[0x00; 4],    // no definition, import, lazy module or public name
        &[0x00; 5],    // no string, chain, fixture, request or plugin list
        &[0x01, 0x04], // one pragma: a tool of four bytes
        b"ordy",
        &[0x05], // a verb of five bytes
        b"loads",
        &[0x01, 0x03], // one argument, of three bytes
        b"a.b",
        &[0x02, 0x0c], // line 2, column 12
        &[0x00],       // the empty list of minor 2
        &[0x00, 0x00], // minor 3: no clause that catches; installs nothing
        &[0x00],       // no main guard
        &[0x00],       // no call
    ]
    .concat()
}

/// Minor 6 appends where each pragma stands after the whole of minor 5's list, each as an option of its enclosure's index.
///
/// Scenario: the facts of a module of 42 bytes, `def load():` and `run()  # ordy: loads(a.b)` in its body, are built by hand, the declaration standing in the function's body, enclosure 0, and encoded; the bytes expected are written out from the wire format, field by field.
///
/// Expected behavior:
/// - the module holds 42 bytes;
/// - the bytes are exactly the version 2.6, the seal, minor 5's fields, then one place: `Some`, enclosure 0: 90 bytes;
/// - they read back as the facts that wrote them, whose one pragma stands in enclosure 0.
#[test]
fn minor_6_appends_where_each_pragma_stands_after_the_whole_of_minor_5_s_list() {
    let facts = placed();
    let expected = [
        &[0x02, 0x06][..],
        &hex(PLACED_SEAL),
        &through_minor_5(),
        &[0x01, 0x01, 0x00], // one place: in enclosure 0
    ]
    .concat();

    let encoded = facts.encode().unwrap();
    let read = Facts::decode(&encoded);

    assert_eq!(PLACED.len(), 42);
    assert_eq!(encoded, expected);
    assert_eq!(encoded.len(), 90);
    assert_eq!(read.as_ref().map(|read| read.pragma_within(0)), Ok(Some(0)));
    assert_eq!(read, Ok(facts));
}

/// A reader of minor 6 reads the bytes of minor 5 with the list that minor 6 appends empty, so that every pragma stands at the top level.
///
/// Scenario: the fields of a module's facts through minor 5 are sealed under version 2.5 and read; then the same bytes with the place after them, sealed under version 2.5.
///
/// Expected behavior:
/// - the first, 87 bytes, reads as the facts with no place, whose one pragma stands at the top level;
/// - the second is refused as `Trailing`, minor 5, 3 bytes: minor 5 writes no list of minor 6, so a reader never takes one from its bytes.
#[test]
fn a_reader_of_minor_6_reads_minor_5_s_bytes_with_every_pragma_at_the_top_level() {
    let earlier = sealed(&[0x02, 0x05], &through_minor_5());
    let mislabelled = sealed(
        &[0x02, 0x05],
        &[&through_minor_5()[..], &[0x01, 0x01, 0x00]].concat(),
    );

    let read = [&earlier, &mislabelled].map(|bytes| Facts::decode(bytes));

    assert_eq!(earlier.len(), 87);
    let bare = Facts {
        pragmas_within: Vec::new(),
        ..placed()
    };
    assert_eq!(read[0].as_ref().map(|read| read.pragma_within(0)), Ok(None));
    assert_eq!(read[0], Ok(bare));
    assert_eq!(
        read[1],
        Err(DecodeError::Trailing { minor: 5, bytes: 3 })
    );
}

/// Returns the bytes of `facts` in the wire format, sealed under version
/// 2.6, with no check: what the crate's own writer writes of no facts that
/// do not hold together.
fn unchecked(facts: &Facts) -> Vec<u8> {
    sealed(&[0x02, 0x06], &postcard::to_allocvec(facts).unwrap())
}

/// Returns the members that the writer and the reader refuse, each with
/// the words that they refuse it in: facts of a file that is not UTF-8
/// that give a place; a pragma in an enclosure that the facts do not hold;
/// and more places than pragmas.
fn refused() -> [(Facts, &'static str); 3] {
    let not_utf_8 = Facts {
        pragmas_within: vec![None],
        ..latin()
    };
    let nowhere = Facts {
        pragmas_within: vec![Some(1)],
        ..placed()
    };
    let more = Facts {
        pragmas_within: vec![Some(0), None],
        ..placed()
    };
    [
        (not_utf_8, SAYS_NOTHING),
        (nowhere, NO_PLACE),
        (more, NO_PLACE),
    ]
}

/// A place that the facts cannot hold is refused by the writer and the reader alike, in the words of the one check that they share.
///
/// Scenario: each member of [`refused`] is encoded, and its bytes, written with no check and sealed under version 2.6, are read; then the facts with two pragmas and one place, which the second does not reach, are encoded and read back.
///
/// Expected behavior:
/// - the writer refuses each member as `Incoherent`, in its words;
/// - the reader refuses each member's bytes as `Incoherent`, in the same words;
/// - the facts that hold together are written and read back as they are, their first pragma in enclosure 0 and their second at the top level.
#[test]
fn a_place_that_the_facts_cannot_hold_is_refused() {
    let members = refused();
    let holding = Facts {
        pragmas: vec![declaring(), declaring()],
        ..placed()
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
    assert_eq!(
        [holding.pragma_within(0), holding.pragma_within(1)],
        [Some(0), None]
    );
    assert_eq!(kept, Ok(Ok(holding)));
}

/// Returns whether a place of a pragma of `facts` is in an enclosure that
/// they do not hold, or they give more places than pragmas: the tests' own
/// reading, which calls nothing of the codec.
pub(super) fn places_astray(facts: &Facts) -> bool {
    let all = facts.enclosures.len();
    let past = |within: &Option<u32>| {
        within.is_some_and(|index| usize::try_from(index).map_or(true, |index| index >= all))
    };
    facts.pragmas_within.len() > facts.pragmas.len() || facts.pragmas_within.iter().any(past)
}
