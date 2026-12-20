// SPDX-License-Identifier: MIT OR Apache-2.0
//! The codec's versions and its seal: a reader judges the major as soon as
//! it reads it, reads its own major alone, refuses bytes that do not hold
//! their seal, ignores what a later minor appends, and refuses facts that do
//! not hold together, which the writer refuses too. The facts after the
//! seal are those of [`super::plugin::latin`]'s, which hold nothing but
//! their header, each sealed as the codec seals it unless the test damages
//! it.

use std::num::NonZeroU32;

use super::super::encode::refused;
use super::plugin::{at, declared, hex, latin, sealed};
use crate::{
    Cap, Change, DecodeError, Defined, Definition, Enclosure, EncodeError, Extent, Facts, Guard,
    Import, Imported, Names, VERSION, Version, Within, seal,
};

/// What the writer and the reader say of facts of a file whose text was not
/// read that say anything.
const SAYS_NOTHING: &str = "a file whose text was not read says nothing, and these facts hold an enclosure, a definition, an import, a name list, a cap, a string, a chain, a fixture, a request, a pragma, a folded string, a clause that catches, names installed at load, a main guard or a call";

/// What the writer and the reader say of facts that name an enclosure that
/// they do not hold.
const STANDS_NOWHERE: &str = "a definition, an import, a string, a chain, a fixture, a request, a folded string, a call or an enclosure stands in an enclosure that the facts do not hold before it, or a fixture's body is none of them";

/// Returns the bytes of [`latin`]'s facts after their version and their
/// seal, as minor 6 writes them: minor 0's, then eight empty lists, six of
/// minor 1, one of minor 2 and one of minor 3, minor 3's false for a file
/// that installs nothing, and the empty lists of minor 4, minor 5 and minor
/// 6.
fn body() -> Vec<u8> {
    latin().encode().unwrap().split_off(10)
}

/// Returns the bytes of [`latin`]'s facts as minor 0 wrote them: those of
/// minor 6 without the twelve bytes that minors 1 to 6 append.
fn body_of_minor_0() -> Vec<u8> {
    let mut body = body();
    body.truncate(body.len() - 12);
    body
}

/// A reader refuses a major other than its own as soon as it reads it.
///
/// Scenario: the facts of a file are given under major 1 and under major 3, just below and just above the reader's, each with minor 0 and its seal; then `03` alone, which states no minor; then `03` and a minor that never ends; then `3.0` and bytes that are no facts of any version.
///
/// Expected behavior:
/// - the version that the crate writes is 2.6;
/// - each of the five is refused as `UnknownMajor` with the major that it states, 1 or 3, and never as unversioned, corrupt or malformed.
#[test]
fn a_reader_refuses_a_major_other_than_its_own_as_soon_as_it_reads_it() {
    let body = body();
    let below = sealed(&[0x01, 0x00], &body);
    let above = sealed(&[0x03, 0x00], &body);
    let alone = vec![0x03];
    let unending = vec![0x03, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00];
    let junk = [&[0x03, 0x00][..], &[0xff; 5]].concat();

    let read = [below, above, alone, unending, junk].map(|bytes| Facts::decode(&bytes));

    assert_eq!(VERSION, Version { major: 2, minor: 6 });
    assert_eq!(read[0], Err(DecodeError::UnknownMajor { major: 1 }));
    for (at, read) in read.iter().enumerate().skip(1) {
        assert_eq!(read, &Err(DecodeError::UnknownMajor { major: 3 }), "{at}");
    }
}

/// A reader reads a later minor of its major, and ignores what that minor appends.
///
/// Scenario: the bytes of a file's facts under version 2.7, then under 2.128, whose minor is a varint of two bytes, each with three bytes appended after the facts of minor 6 and sealed with them, and under 2.7 with nothing appended.
///
/// Expected behavior:
/// - each reads as the facts that the bytes hold, the appended bytes ignored.
#[test]
fn a_reader_reads_a_later_minor_and_ignores_what_it_appends() {
    let body = body();
    let appended = [&body[..], &[0x01, 0x02, 0x03]].concat();
    let one = sealed(&[0x02, 0x07], &appended);
    let wide = sealed(&[0x02, 0x80, 0x01], &appended);
    let bare = sealed(&[0x02, 0x07], &body);

    let read = [one, wide, bare].map(|bytes| Facts::decode(&bytes));

    assert_eq!(read, [Ok(latin()), Ok(latin()), Ok(latin())]);
}

/// A reader refuses bytes after the facts of its own minor, and of an earlier one.
///
/// Scenario: the bytes of a file's facts under version 2.6 with one byte appended, then with four; then the bytes that minor 0 writes of the same facts under version 2.0 with one byte appended, then with six, as many as the lists of minor 1 take when they are empty; each sealed with what is appended.
///
/// Expected behavior:
/// - the first is refused as `Trailing`, minor 6, 1 byte;
/// - the second as `Trailing`, minor 6, 4 bytes;
/// - the third as `Trailing`, minor 0, 1 byte;
/// - the fourth as `Trailing`, minor 0, 6 bytes: minor 0 writes no list of minor 1, so a reader takes none from its bytes.
#[test]
fn a_reader_refuses_bytes_after_the_facts_of_its_own_minor() {
    let body = body();
    let earlier = body_of_minor_0();
    let one = sealed(&[0x02, 0x06], &[&body[..], &[0x00]].concat());
    let four = sealed(&[0x02, 0x06], &[&body[..], &[0x00; 4]].concat());
    let early_one = sealed(&[0x02, 0x00], &[&earlier[..], &[0x00]].concat());
    let early_six = sealed(&[0x02, 0x00], &[&earlier[..], &[0x00; 6]].concat());

    let read = [one, four, early_one, early_six].map(|bytes| Facts::decode(&bytes));

    assert_eq!(read[0], Err(DecodeError::Trailing { minor: 6, bytes: 1 }));
    assert_eq!(read[1], Err(DecodeError::Trailing { minor: 6, bytes: 4 }));
    assert_eq!(read[2], Err(DecodeError::Trailing { minor: 0, bytes: 1 }));
    assert_eq!(read[3], Err(DecodeError::Trailing { minor: 0, bytes: 6 }));
}

/// Bytes that state no version are refused as unversioned.
///
/// Scenario: no bytes; major 2 and no minor; a major that never ends; a major of six bytes, past the five that a varint of 32 bits holds.
///
/// Expected behavior:
/// - each of the four is refused as `Unversioned`.
#[test]
fn bytes_that_state_no_version_are_refused_as_unversioned() {
    let given: [&[u8]; 4] = [
        &[],
        &[0x02],
        &[0x80, 0x80],
        &[0x81, 0x80, 0x80, 0x80, 0x80, 0x00, 0x00],
    ];

    let read = given.map(Facts::decode);

    assert_eq!(read, [const { Err(DecodeError::Unversioned) }; 4]);
}

/// A seal is the first 8 bytes of the SHA-256 of its runs of bytes, one after the other.
///
/// Scenario: the members are the three messages of FIPS 180-2's examples for SHA-256, each given as runs of bytes: no bytes, as no run and as one empty run; `abc`, whole, as `a` and `bc`, and as `ab`, an empty run and `c`; and the message of 56 bytes from `abcdbcde` to `nopq`, whole and cut after its first 8 bytes. Then `bc` and `a`, the runs of `abc` in the other order.
///
/// Expected behavior:
/// - each way of giving a message has the first 8 bytes of the digest that the standard gives the message: `e3b0c44298fc1c14`, `ba7816bf8f01cfea` and `248d6a61d20638b8`;
/// - the runs of `abc` in the other order have another seal.
#[test]
fn a_seal_is_the_first_8_bytes_of_the_sha_256_of_its_runs_one_after_the_other() {
    let long = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
    let given: [(&[&[u8]], &str); 7] = [
        (&[], "e3b0c44298fc1c14"),
        (&[b""], "e3b0c44298fc1c14"),
        (&[b"abc"], "ba7816bf8f01cfea"),
        (&[b"a", b"bc"], "ba7816bf8f01cfea"),
        (&[b"ab", b"", b"c"], "ba7816bf8f01cfea"),
        (&[long], "248d6a61d20638b8"),
        (&[&long[..8], &long[8..]], "248d6a61d20638b8"),
    ];

    let seals = given.map(|(parts, _)| seal(parts).to_vec());
    let reversed = seal(&[b"bc", b"a"]).to_vec();

    for ((_, digest), sealed) in given.iter().zip(&seals) {
        assert_eq!(sealed, &hex(digest), "{digest}");
    }
    assert_ne!(reversed, hex("ba7816bf8f01cfea"));
}

/// Bytes that do not hold their seal are refused as corrupt, wherever they were damaged.
///
/// Scenario: the bytes of a file's facts as the crate writes them, damaged four ways: one byte of the facts changed; one byte of the seal changed; the minor lowered from 2 to 0, which the seal covers; and cut inside the seal.
///
/// Expected behavior:
/// - the bytes as written read as the facts;
/// - each of the four damaged is refused as `Corrupt`.
#[test]
fn bytes_that_do_not_hold_their_seal_are_refused_as_corrupt() {
    let written = latin().encode().unwrap();
    let mut fact = written.clone();
    fact[20] ^= 0x01;
    let mut seal = written.clone();
    seal[2] ^= 0x01;
    let mut minor = written.clone();
    minor[1] = 0x00;
    let cut = written[..6].to_vec();

    let read = [fact, seal, minor, cut].map(|bytes| Facts::decode(&bytes));

    assert_eq!(Facts::decode(&written), Ok(latin()));
    assert_eq!(read, [const { Err(DecodeError::Corrupt) }; 4]);
}

/// Sealed bytes after a known version that are no facts are refused as malformed, in the codec's own words.
///
/// Scenario: under version 2.6, the bytes of a file's facts cut before their last byte and sealed again; then the facts with the byte of their parse status, `NotUtf8`, set to 4, which no status is, sealed again.
///
/// Expected behavior:
/// - the first is refused as `Malformed`, with postcard's words for bytes that end too soon;
/// - the second as `Malformed`, with postcard's words for a value that serde refuses.
#[test]
fn sealed_bytes_that_are_no_facts_are_refused_as_malformed() {
    let mut cut = body();
    cut.pop();
    let mut status = body();
    status[33] = 0x04;

    let read = [cut, status].map(|body| Facts::decode(&sealed(&[0x02, 0x06], &body)));

    assert_eq!(
        read[0],
        Err(DecodeError::Malformed(
            "Hit the end of buffer, expected more data".to_owned()
        ))
    );
    assert_eq!(
        read[1],
        Err(DecodeError::Malformed(
            "Serde Deserialization Error".to_owned()
        ))
    );
}

/// Returns one statement that sets a list of names to no name, at the top
/// of its file.
fn names() -> Names {
    Names {
        place: at(1, 1),
        guards: Vec::new(),
        change: Change::Sets,
        names: Vec::new(),
        extent: Extent::Whole,
    }
}

/// Returns a definition of `x` by an assignment, whose innermost enclosure
/// is `within`.
fn definition(within: Option<u32>) -> Definition {
    Definition {
        defined: Defined::Assignment,
        name: "x".to_owned(),
        place: at(1, 1),
        within,
    }
}

/// Returns an import of `json`, whose innermost enclosure is `within`.
fn import(within: Option<u32>) -> Import {
    Import {
        imported: Imported::Module {
            module: "json".to_owned(),
            alias: None,
        },
        place: at(1, 1),
        within,
        lazy: false,
        used_while_loading: None,
    }
}

/// Returns an `if` that stands in the enclosure `inside`.
fn branch(inside: Option<u32>) -> Enclosure {
    Enclosure {
        within: Within::Guard(Guard::If),
        inside,
    }
}

/// Returns `silent`, the facts of a file whose text was not read, six
/// times, each given one thing alone that such facts cannot hold: an
/// enclosure, a definition, an import, a statement of `__lazy_modules__`, a
/// statement of `__all__`, and a cap.
fn saying_one_thing_each(silent: &Facts) -> [Facts; 6] {
    let mut saying = [(); 6].map(|()| silent.clone());
    saying[0].enclosures.push(branch(None));
    saying[1].definitions.push(definition(None));
    saying[2].imports.push(import(None));
    saying[3].lazy_modules.push(names());
    saying[4].all.push(names());
    saying[5].header.caps.push(Cap::Depth {
        bound: 1,
        line: NonZeroU32::MIN,
    });
    saying
}

/// Returns the twelve facts of the two files whose text was not read, one
/// that is not UTF-8 and one that declares another encoding, each given one
/// thing alone.
fn not_read_and_saying() -> Vec<Facts> {
    let mut saying = saying_one_thing_each(&latin()).to_vec();
    saying.extend(saying_one_thing_each(&declared()));
    saying
}

/// Returns the facts of a valid file five times, each naming an enclosure
/// that it does not hold before the place that names it: a definition and
/// an import in enclosure 0 of none; a definition in enclosure 1 of one; an
/// enclosure inside itself; and an enclosure inside the one after it.
fn standing_nowhere() -> [Facts; 5] {
    let mut valid = latin();
    valid.header.parse = crate::ParseStatus::Valid;
    let mut standing = [(); 5].map(|()| valid.clone());
    standing[0].definitions.push(definition(Some(0)));
    standing[1].imports.push(import(Some(0)));
    standing[2].enclosures.push(branch(None));
    standing[2].definitions.push(definition(Some(1)));
    standing[3].enclosures.push(branch(Some(0)));
    standing[4]
        .enclosures
        .extend([branch(Some(1)), branch(None)]);
    standing
}

/// Returns the bytes of `facts` in the wire format, sealed, with no check:
/// what the crate's own writer writes of no facts that do not hold
/// together.
fn unchecked(facts: &Facts) -> Vec<u8> {
    sealed(&[0x02, 0x06], &postcard::to_allocvec(facts).unwrap())
}

/// Facts of a file whose text was not read and that say something are refused as incoherent.
///
/// Scenario: the members are the facts of a file that is not UTF-8 and of a file that declares another encoding, each given one thing alone: an enclosure, a definition, an import, a statement of `__lazy_modules__`, a statement of `__all__`, and a cap; each is written in postcard's wire format with no check and sealed, as the crate's own writer writes none of them, and read. The facts of both files with nothing added are read beside them.
///
/// Expected behavior:
/// - each of the twelve is refused as `Incoherent`, saying that a file whose text was not read says nothing;
/// - the facts of each file with nothing added are read.
#[test]
fn facts_of_a_file_that_is_not_utf_8_and_say_something_are_refused_as_incoherent() {
    let saying: Vec<Vec<u8>> = not_read_and_saying().iter().map(unchecked).collect();
    let silent = [unchecked(&latin()), unchecked(&declared())];

    let read: Vec<_> = saying.iter().map(|bytes| Facts::decode(bytes)).collect();

    assert_eq!(read.len(), 12);
    for (member, read) in read.iter().enumerate() {
        assert_eq!(
            read,
            &Err(DecodeError::Incoherent(SAYS_NOTHING)),
            "member {member}"
        );
    }
    assert_eq!(Facts::decode(&silent[0]), Ok(latin()));
    assert_eq!(Facts::decode(&silent[1]), Ok(declared()));
}

/// The writer refuses facts of a file whose text was not read that say something, as the reader would.
///
/// Scenario: the members are the facts of a file that is not UTF-8 and of a file that declares another encoding, each given one thing alone: an enclosure, a definition, an import, a statement of `__lazy_modules__`, a statement of `__all__`, and a cap; each is encoded. The facts of both files with nothing added are encoded beside them.
///
/// Expected behavior:
/// - each of the twelve is refused as `Incoherent`, in the words that the reader's refusal of the same facts carries;
/// - the facts of each file with nothing added are written, and read back.
#[test]
fn the_writer_refuses_facts_of_a_file_that_is_not_utf_8_and_say_something() {
    let saying = not_read_and_saying();

    let written: Vec<_> = saying.iter().map(Facts::encode).collect();
    let silent = [latin(), declared()].map(|facts| facts.encode());

    assert_eq!(written.len(), 12);
    for (member, written) in written.iter().enumerate() {
        assert_eq!(
            written,
            &Err(EncodeError::Incoherent(SAYS_NOTHING)),
            "member {member}"
        );
    }
    let [not_utf_8, encoded] = silent.map(|bytes| bytes.map(|bytes| Facts::decode(&bytes)));
    assert_eq!(not_utf_8, Ok(Ok(latin())));
    assert_eq!(encoded, Ok(Ok(declared())));
}

/// Facts that name an enclosure that they do not hold are refused by the writer and by the reader alike.
///
/// Scenario: the members are the facts of a valid file, each naming an enclosure that it does not hold before the place that names it: a definition in enclosure 0 of none; an import in enclosure 0 of none; a definition in enclosure 1 of one; an enclosure inside itself; and an enclosure inside the one after it. Each is encoded, and each is read from bytes written in the wire format with no check. Beside them, facts whose definition and import stand in the second of two enclosures, the second inside the first, are encoded and read back.
///
/// Expected behavior:
/// - the writer refuses each of the five as `Incoherent`, saying that something stands in an enclosure that the facts do not hold before it;
/// - the reader refuses each of the five in the same words;
/// - the facts whose every index names an enclosure before it are written and read back, and their definition stands in the two enclosures, from the outside in.
#[test]
fn facts_that_name_an_enclosure_that_they_do_not_hold_are_refused() {
    let standing = standing_nowhere();
    let mut held = standing[2].clone();
    held.enclosures.push(branch(Some(0)));
    held.imports.push(import(Some(1)));

    let written = standing.each_ref().map(Facts::encode);
    let read = standing
        .each_ref()
        .map(|facts| Facts::decode(&unchecked(facts)));
    let kept = held.encode().map(|bytes| Facts::decode(&bytes));

    for member in 0..5 {
        assert_eq!(
            written[member],
            Err(EncodeError::Incoherent(STANDS_NOWHERE)),
            "member {member}"
        );
        assert_eq!(
            read[member],
            Err(DecodeError::Incoherent(STANDS_NOWHERE)),
            "member {member}"
        );
    }
    assert_eq!(kept, Ok(Ok(held.clone())));
    let guard = Within::Guard(Guard::If);
    assert_eq!(held.within(held.definitions[0].within), [&guard, &guard]);
}

/// Facts are the whole of what an extractor reads only where it read them, the grammar admits the file and no cap was hit.
///
/// Scenario: the members are five facts read by extractor 7: of a valid file with no cap; of the same file with a cap; of a file that the grammar refuses; of a file that is not UTF-8; and of a file that declares another encoding. Each is asked whether it is the whole of what extractor 7 reads, and the first whether it is the whole of what extractor 8 reads.
///
/// Expected behavior:
/// - the valid facts with no cap are whole for extractor 7, and not for extractor 8;
/// - the four others are not whole.
#[test]
fn facts_are_whole_only_where_valid_uncapped_and_of_the_extractor_asked() {
    let mut valid = latin();
    valid.header.parse = crate::ParseStatus::Valid;
    let mut capped = valid.clone();
    capped.header.caps.push(Cap::Depth {
        bound: 1,
        line: NonZeroU32::MIN,
    });
    let mut refused = valid.clone();
    refused.header.parse = crate::ParseStatus::Invalid(Vec::new());
    let seven = crate::Extractor::new(7);

    let whole = [&valid, &capped, &refused, &latin(), &declared()].map(|facts| facts.whole(seven));
    let another = valid.whole(crate::Extractor::new(8));

    assert_eq!(whole, [true, false, false, false, false]);
    assert!(!another);
}

/// Each refusal says what happened and what to do, in two sentences.
///
/// Scenario: each of the six ways that bytes are not read as facts is written as text; then the two refusals of the writer: the one made from postcard's error for a sequence whose length it is not told, and the one for facts that do not hold together.
///
/// Expected behavior:
/// - each of the reader's texts is exactly the one below, the last sentence of each saying to read the facts from the file's bytes again;
/// - each of the writer's texts is exactly the one below, the first with postcard's words in it, the last sentence of each saying to keep no facts for the file.
#[test]
fn each_refusal_says_what_happened_and_what_to_do() {
    let refusals = [
        DecodeError::Unversioned,
        DecodeError::UnknownMajor { major: 3 },
        DecodeError::Corrupt,
        DecodeError::Malformed("Hit the end of buffer, expected more data".to_owned()),
        DecodeError::Trailing { minor: 0, bytes: 4 },
        DecodeError::Incoherent("a file that is not UTF-8 says nothing"),
    ];
    let writers = [
        refused(&postcard::Error::SerializeSeqLengthUnknown),
        EncodeError::Incoherent("a file that is not UTF-8 says nothing"),
    ];

    let texts = refusals.map(|refusal| refusal.to_string());
    let written = writers.map(|refusal| refusal.to_string());

    assert_eq!(
        texts,
        [
            "The bytes end before they state the codec's version, so they hold no facts. Read the file's facts from its bytes again.",
            "The facts are written in major 3 of the codec, and this reader reads major 2 alone. Read the file's facts from its bytes again.",
            "The bytes do not hold their seal, so they were damaged. Read the file's facts from its bytes again.",
            "The bytes after the seal are not facts of major 2: Hit the end of buffer, expected more data. Read the file's facts from its bytes again.",
            "The facts are written in version 2.0 of the codec, and 4 bytes follow them that the minor does not write. Read the file's facts from its bytes again.",
            "The facts do not hold together: a file that is not UTF-8 says nothing. Read the file's facts from its bytes again.",
        ]
    );
    assert_eq!(
        written,
        [
            "The codec could not write the facts: The length of a sequence must be known. Keep no facts for the file, and read them from its bytes when they are asked.",
            "The facts do not hold together: a file that is not UTF-8 says nothing. Keep no facts for the file, and read them from its bytes when they are asked.",
        ]
    );
}
