// SPDX-License-Identifier: MIT OR Apache-2.0
//! What minor 4 appends, the main guards, and minor 7, the named guards: their bytes written out by hand
//! from postcard's wire format, after the whole of minor 3's fields and
//! before the lists of minors 5 to 7; minor
//! 3's bytes of the same file read with the list of minor 4 empty; and the
//! one check of coherence over what the list holds. The seal is the first
//! 8 bytes of the SHA-256 of the version and of every byte after the seal,
//! as Python's `hashlib` gives it for the bytes written out here, and the
//! content id the SHA-256 of the module's bytes.

use std::num::NonZeroU32;

use super::plugin::{hex, latin, sealed};
use crate::{
    Body, ContentId, DecodeError, Enclosure, EncodeError, Extractor, Facts, Guard, Header, Import,
    Imported, ParseStatus, Place, Within,
};

/// A module whose one import stands in a main guard's body.
const GUARDED: &str = "if __name__ == \"__main__\":\n    import cli\n";

/// The SHA-256 of [`GUARDED`]'s 42 bytes.
const GUARDED_ID: &str = "677e1a9c116fbc6106f93ed0bb6de1b76542537a18a4a5fb070b8e45bcad8fd3";

/// The seal of [`GUARDED`]'s facts under version 2.7.
const GUARDED_SEAL: &str = "b0cc74f2b4e7dd42";

/// What the writer and the reader say of facts of a file whose text was not
/// read that say anything.
const SAYS_NOTHING: &str = "a file whose text was not read says nothing, and these facts hold an enclosure, a definition, an import, a name list, a cap, a string, a chain, a fixture, a request, a pragma, a folded string, a clause that catches, names installed at load, a main guard or a call";

/// What the writer and the reader say of a main guard that is no branch of
/// a top-level `if` that the facts hold, of a named guard that is no branch of any, or of either not each once
/// and in order.
const NO_MAIN: &str = "a main guard is not a branch of an `if` at the module's top level that the facts hold, a named guard is not one at any depth, or either are not each once and in order";

/// Returns [`GUARDED`]'s facts, under extractor 7: one `if` at the top
/// level, whose body is a main guard, and `import cli` in it.
fn guarded() -> Facts {
    Facts {
        header: Header {
            extractor: Extractor::new(7),
            content: ContentId::of(GUARDED.as_bytes()),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        enclosures: vec![Enclosure {
            within: Within::Guard(Guard::If),
            inside: None,
        }],
        definitions: Vec::new(),
        imports: vec![Import {
            imported: Imported::Module {
                module: "cli".to_owned(),
                alias: None,
            },
            place: Place {
                line: NonZeroU32::new(2).unwrap(),
                column: NonZeroU32::new(5).unwrap(),
            },
            within: Some(0),
            lazy: false,
            used_while_loading: None,
        }],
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
        main_guards: vec![0],
        calls: Vec::new(),
        pragmas_within: Vec::new(),
        named_guards: Vec::new(),
    }
}

/// Returns the bytes of [`GUARDED`]'s fields through minor 3: what minor 3
/// writes after its version and its seal.
fn through_minor_3() -> Vec<u8> {
    [
        &[0x07][..], // extractor 7
        &hex(GUARDED_ID),
        &[0x00, 0x00],             // Valid, no cap
        &[0x01, 0x01, 0x02, 0x00], // one enclosure: Guard, If, inside nothing
        &[0x00],                   // no definition
        &[0x01, 0x00],             // one import: Module
        &[0x03],                   // a text of three bytes
        b"cli",
        &[0x00, 0x02, 0x05], // no alias, line 2, column 5
        &[0x01, 0x00],       // in enclosure 0
        &[0x00, 0x00],       // not lazy, unused
        &[0x00, 0x00],       // no lazy module, no public name
        &[0x00; 6],          // the six empty lists of minor 1
        &[0x00],             // the empty list of minor 2
        &[0x00, 0x00],       // minor 3: no clause that catches; installs nothing
    ]
    .concat()
}

/// Minor 4 appends the main guards after the whole of minor 3's fields, each as its index among the enclosures.
///
/// Scenario: the facts of a module of 42 bytes, `if __name__ == "__main__":` and `import cli` in its body, are built by hand, the `if`'s body, enclosure 0, a main guard, and encoded; the bytes expected are written out from the wire format, field by field.
///
/// Expected behavior:
/// - the module holds 42 bytes;
/// - the bytes are exactly the version 2.7, the seal, minor 3's fields, then one main guard, enclosure 0, then the empty lists of minors 5 to 7: 79 bytes;
/// - they read back as the facts that wrote them.
#[test]
fn minor_4_appends_the_main_guards_after_the_whole_of_minor_3_s_fields() {
    let facts = guarded();
    let expected = [
        &[0x02, 0x07][..],
        &hex(GUARDED_SEAL),
        &through_minor_3(),
        &[0x01, 0x00], // one main guard: enclosure 0
        &[0x00],       // no call
        &[0x00, 0x00], // no place of a pragma, no named guard
    ]
    .concat();

    let encoded = facts.encode().unwrap();

    assert_eq!(GUARDED.len(), 42);
    assert_eq!(encoded, expected);
    assert_eq!(encoded.len(), 79);
    assert_eq!(Facts::decode(&encoded), Ok(facts));
}

/// A reader of minor 4 reads the bytes of minor 3 with the list that minor 4 appends empty.
///
/// Scenario: the fields of a module's facts through minor 3 are sealed under version 2.3 and read; then the same bytes with the main guard after them, sealed under version 2.3.
///
/// Expected behavior:
/// - the first, 74 bytes, reads as the facts with no main guard;
/// - the second is refused as `Trailing`, minor 3, 2 bytes: minor 3 writes no list of minor 4, so a reader never takes one from its bytes.
#[test]
fn a_reader_of_minor_4_reads_minor_3_s_bytes_with_the_main_guards_empty() {
    let earlier = sealed(&[0x02, 0x03], &through_minor_3());
    let mislabelled = sealed(
        &[0x02, 0x03],
        &[&through_minor_3()[..], &[0x01, 0x00]].concat(),
    );

    let read = [&earlier, &mislabelled].map(|bytes| Facts::decode(bytes));

    assert_eq!(earlier.len(), 74);
    let unguarded = Facts {
        main_guards: Vec::new(),
        ..guarded()
    };
    assert_eq!(read[0], Ok(unguarded));
    assert_eq!(read[1], Err(DecodeError::Trailing { minor: 3, bytes: 2 }));
}

/// Minor 7 appends the named guards after the whole of minor 6's list, each as its index among the enclosures, and a reader takes none from minor 6's bytes.
///
/// Scenario: a module's facts are encoded whose one `if` is a named guard and no main guard, the bytes expected written out from the wire format after minor 3's; then the bytes through minor 6 are sealed under version 2.6 and read, alone and with the named guard after them.
///
/// Expected behavior:
/// - the bytes are the version 2.7, the seal, minor 3's fields, the empty lists of minors 4 to 6, then one named guard, enclosure 0: 79 bytes; and they read back as the facts;
/// - minor 6's alone read as the facts with no named guard, and with one after them are refused as `Trailing`, minor 6, 2 bytes.
#[test]
fn minor_7_appends_the_named_guards_after_the_whole_of_minor_6_s_list() {
    let mut facts = guarded();
    facts.named_guards = std::mem::take(&mut facts.main_guards);
    let through_minor_6 = [&through_minor_3()[..], &[0x00; 3]].concat();
    let with_one = [&through_minor_6[..], &[0x01, 0x00]].concat();

    let encoded = facts.encode().unwrap();
    let earlier = |body: &[u8]| Facts::decode(&sealed(&[0x02, 0x06], body));
    let read = [earlier(&through_minor_6), earlier(&with_one)];

    assert_eq!(encoded, sealed(&[0x02, 0x07], &with_one));
    assert_eq!(encoded.len(), 79);
    assert_eq!(Facts::decode(&encoded), Ok(facts.clone()));
    facts.named_guards.clear();
    let refused = DecodeError::Trailing { minor: 6, bytes: 2 };
    assert_eq!(read, [Ok(facts), Err(refused)]);
}

/// Returns the bytes of `facts` in the wire format, sealed under version
/// 2.7, with no check: what the crate's own writer writes of no facts that
/// do not hold together.
fn unchecked(facts: &Facts) -> Vec<u8> {
    sealed(&[0x02, 0x07], &postcard::to_allocvec(facts).unwrap())
}

/// Returns the members that the writer and the reader refuse, each with
/// the words that they refuse it in: facts of a file that is not UTF-8
/// that hold a main guard; and facts whose main guard is an `if` inside
/// another enclosure, an `if TYPE_CHECKING:`, a function's body, an
/// enclosure past those that they hold, and their one `if` twice.
fn refused() -> [(Facts, &'static str); 6] {
    let not_utf_8 = Facts {
        main_guards: vec![0],
        ..latin()
    };
    let astray = |enclosures: Vec<Enclosure>, main_guards: Vec<u32>| Facts {
        enclosures,
        main_guards,
        ..guarded()
    };
    let top = |within| Enclosure {
        within,
        inside: None,
    };
    let nested = vec![
        top(Within::Guard(Guard::If)),
        Enclosure {
            within: Within::Guard(Guard::If),
            inside: Some(0),
        },
    ];
    let function = Within::Body(Body::Function {
        name: "run".to_owned(),
    });
    let held = || vec![top(Within::Guard(Guard::If))];
    [
        (not_utf_8, SAYS_NOTHING),
        (astray(nested, vec![1]), NO_MAIN),
        (
            astray(vec![top(Within::Guard(Guard::TypeChecking))], vec![0]),
            NO_MAIN,
        ),
        (astray(vec![top(function)], vec![0]), NO_MAIN),
        (astray(held(), vec![1]), NO_MAIN),
        (astray(held(), vec![0, 0]), NO_MAIN),
    ]
}

/// A main guard that the facts cannot hold is refused by the writer and the reader alike.
///
/// Scenario: the members are six facts, each saying what they cannot: a main guard in the facts of a file that is not UTF-8; one that is an `if` inside another `if`; one that is a top-level `if TYPE_CHECKING:`; one that is a function's body at the top level; enclosure 1, past the one that they hold; and their one `if` twice. Each is encoded, and each is read from bytes written in the wire format with no check. Beside them, the facts whose top-level `if` alone is a main guard are encoded and read back.
///
/// Expected behavior:
/// - the writer refuses each of the six as `Incoherent`: the first saying that a file whose text was not read says nothing, the other five that a main guard is no branch of an `if` at the module's top level that the facts hold, or the main guards are not each once and in order;
/// - the reader refuses each of the six in the same words;
/// - the facts whose top-level `if` alone is a main guard are written and read back.
#[test]
fn a_main_guard_that_the_facts_cannot_hold_is_refused() {
    let members = refused();

    let written = members.each_ref().map(|(facts, _)| facts.encode());
    let read = members
        .each_ref()
        .map(|(facts, _)| Facts::decode(&unchecked(facts)));
    let kept = guarded().encode().map(|bytes| Facts::decode(&bytes));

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
    assert_eq!(kept, Ok(Ok(guarded())));
}

/// A named guard that the facts cannot hold is refused by the writer and the reader alike, and one inside another enclosure is held.
///
/// Scenario: the guard of each of [`refused`]'s facts is made a named one: in a file that is not UTF-8; an `if` inside another; an `if TYPE_CHECKING:`; a function's body; past the enclosure held; and one `if` twice. Each is encoded, and read from bytes written with no check.
///
/// Expected behavior:
/// - the first is refused as a file whose text was not read, which says nothing, the `if` inside another by neither, and the last four in the words of `NO_MAIN`, each by both.
#[test]
fn a_named_guard_that_the_facts_cannot_hold_is_refused() {
    let members = refused().map(|(mut facts, _)| {
        facts.named_guards = std::mem::take(&mut facts.main_guards);
        facts
    });

    let written = members.each_ref().map(|facts| facts.encode().err());
    let read = members.map(|facts| Facts::decode(&unchecked(&facts)).err());

    let mut said = [Some(NO_MAIN); 6];
    said[0] = Some(SAYS_NOTHING);
    said[1] = None;
    assert_eq!(written, said.map(|said| said.map(EncodeError::Incoherent)));
    assert_eq!(read, said.map(|said| said.map(DecodeError::Incoherent)));
}

/// Returns whether a main guard that `facts` hold is no branch of an `if`
/// at their top level, or a named guard no branch of any, or whether either are not each once and in
/// order.
pub(super) fn guards_astray(facts: &Facts) -> bool {
    listed_astray(facts, &facts.main_guards, is_main_branch)
        || listed_astray(facts, &facts.named_guards, is_branch)
}

/// Returns whether one of `guards` is no enclosure of `facts` that `may` admits, or whether they are not each once and in order.
fn listed_astray(facts: &Facts, guards: &[u32], may: fn(&Enclosure) -> bool) -> bool {
    let astray = |index: &u32| {
        let held = usize::try_from(*index)
            .ok()
            .and_then(|index| facts.enclosures.get(index));
        !held.is_some_and(may)
    };
    let disordered = guards.windows(2).any(|pair| pair[0] >= pair[1]);
    guards.iter().any(astray) || disordered
}

/// Returns whether `enclosure` is a branch of an `if` at the module's top
/// level, which alone may be a main guard.
pub(super) fn is_main_branch(enclosure: &Enclosure) -> bool {
    enclosure.inside.is_none() && is_branch(enclosure)
}

/// Returns whether `enclosure` is a branch of an `if`, which alone may be a named guard.
pub(super) fn is_branch(enclosure: &Enclosure) -> bool {
    enclosure.within == Within::Guard(Guard::If)
}
