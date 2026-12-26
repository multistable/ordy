// SPDX-License-Identifier: MIT OR Apache-2.0
//! The codec's fuzz target, seeded: every facts that the writer accepts
//! reads back as written, the writer refuses the rest, and no bytes make
//! the reader panic. The seeds are fixed, so a failure repeats, and `cargo
//! xtask verify` runs it as it runs every test. Each test also counts what
//! it drew, so that a generator that stops drawing a shape, a mutation
//! that never reaches the facts, or byte strings of which none reads as
//! facts, is red; damaged bytes are sealed again in half the cases, so
//! that the reader's checks after the seal are reached.

mod astray;
mod census;
mod folded;
mod random;

use super::super::seal::seal;
use crate::{DecodeError, EncodeError, Facts};
use astray::says_what_cannot_be;
use census::census;
use random::{LOW, Random};

/// How many facts the round trip draws.
const FACTS: u64 = 2_000;

/// How many byte strings the reader is given.
const BYTES: u64 = 20_000;

/// How many damaged encodings the reader is given.
const DAMAGED: u64 = 5_000;

/// How many encodings the reader is given cut at each of their lengths.
const CUT: u64 = 50;

/// Every word that the census gives the drawn facts: each alternative of
/// each sum, each guard both in a list of bodies and guards and in a name
/// list, each list holding an item, each width of UTF-8, the empty and
/// the long text, a wide column, a file whose text was not read saying
/// nothing and saying something, an enclosure at the top and inside
/// another, an index past the enclosures, an anchor past the imports, known
/// strings out of order, a clause said to catch that is no `try` clause
/// held, a place of a pragma astray, and each number of
/// [`random::NUMBERS`] and [`random::OFFSETS`], in the order of their bytes.
const DRAWN: [&str; 153] = [
    "a call that ends before it starts",
    "a call that names nothing",
    "a call that names what it calls",
    "a character of width 1",
    "a character of width 2",
    "a character of width 3",
    "a character of width 4",
    "a clause said to catch that is no try clause held",
    "a clause that catches ImportError",
    "a clause that catches ModuleNotFoundError",
    "a column of more than 127",
    "a defaulted parameter",
    "a file of another encoding that says nothing",
    "a file of another encoding that says something",
    "a file that installs names",
    "a file that is not UTF-8 and says nothing",
    "a file that is not UTF-8 and says something",
    "a fixture's decorator",
    "a parameter with no default",
    "a place of a pragma astray",
    "a relative origin with a module",
    "a relative origin with no module",
    "a text of more than 127 bytes",
    "a text with no character",
    "an alias",
    "an anchor past the imports",
    "an enclosure at the top",
    "an enclosure inside another",
    "an index past the enclosures",
    "autouse Absent",
    "autouse Computed",
    "autouse False",
    "autouse True",
    "body Class",
    "body Function",
    "body Method",
    "callee FindSpec",
    "callee Import",
    "callee ImportModule",
    "callee ImportOrSkip",
    "callee IterModules",
    "callee Patch",
    "callee Program",
    "callee Pytest",
    "callee ResolveName",
    "callee WalkPackages",
    "cap Depth",
    "change Deletes",
    "change Extends",
    "change Removes",
    "change Sets",
    "clause Else with a finally",
    "clause Else with no finally",
    "clause Except with a finally",
    "clause Except with no finally",
    "clause Finally",
    "clause Try with a finally",
    "clause Try with no finally",
    "defined Assignment",
    "defined Class",
    "defined Function",
    "extent Partial",
    "extent Whole",
    "fixture name Computed",
    "fixture name Function",
    "fixture name Given",
    "guard For",
    "guard If",
    "guard Match",
    "guard Try",
    "guard TypeChecking",
    "guard While",
    "guard With",
    "imported Module",
    "imported Name",
    "imported Star",
    "known strings out of order",
    "lazy",
    "name list guard For",
    "name list guard If",
    "name list guard Match",
    "name list guard Try",
    "name list guard TypeChecking",
    "name list guard While",
    "name list guard With",
    "no alias",
    "no fixture's decorator",
    "not lazy",
    "not used while loading",
    "number 0",
    "number 1",
    "number 127",
    "number 128",
    "number 16383",
    "number 16384",
    "number 4294967295",
    "offset 0",
    "offset 1",
    "offset 127",
    "offset 128",
    "offset 18446744073709551615",
    "origin Absolute",
    "origin Relative",
    "parse Encoded",
    "parse Invalid",
    "parse NotUtf8",
    "parse Valid",
    "requested Parameter",
    "requested UseFixtures",
    "requested Value Computed",
    "requested Value Named",
    "some arguments of a pragma",
    "some calls",
    "some caps",
    "some chains",
    "some clauses that catch",
    "some definitions",
    "some enclosures",
    "some fixtures",
    "some folded strings",
    "some guards of a name list",
    "some imports",
    "some known strings of a folded string",
    "some lazy modules",
    "some main guards",
    "some named guards",
    "some names of a name list",
    "some names of a usefixtures",
    "some places of pragmas",
    "some places refused",
    "some plugin lists",
    "some pragmas",
    "some public names",
    "some requests",
    "some strings",
    "stands at the top",
    "stands in an enclosure",
    "start Imported",
    "start Module",
    "start None",
    "start Package",
    "used while loading",
    "values Known",
    "values Open",
    "within Body",
    "within Guard",
    "within guard For",
    "within guard If",
    "within guard Match",
    "within guard Try",
    "within guard TypeChecking",
    "within guard While",
    "within guard With",
];

/// Returns what the reader makes of the bytes of `read`'s facts, encoded
/// again; none where `read` is a refusal.
fn again(read: &Result<Facts, DecodeError>) -> Option<Result<Facts, DecodeError>> {
    let facts = read.as_ref().ok()?;
    Some(Facts::decode(&facts.encode().unwrap()))
}

/// Returns whether `read` got past the version and the seal to the facts.
const fn reached(read: &Result<Facts, DecodeError>) -> bool {
    !matches!(
        read,
        Err(DecodeError::Unversioned | DecodeError::UnknownMajor { .. } | DecodeError::Corrupt)
    )
}

/// Seals `bytes` again as the codec seals them, where they hold a version
/// of two bytes and a place for the seal, so that the reader's checks after
/// the seal are reached.
fn resealed(bytes: &mut [u8]) {
    if bytes.len() >= 10 {
        let fresh = seal(&[&bytes[..2], &bytes[10..]]);
        bytes[2..10].copy_from_slice(&fresh);
    }
}

/// Returns a byte string of up to 127 bytes, of one of three kinds, each a
/// third of the draws: bytes of any value; such bytes opened with major 2
/// and a minor of 0 to 7 and sealed, so that they reach the facts; and
/// bytes opened with major 2 and minor 8, a later minor whose bytes past
/// those of minor 7 are read past, and sealed so, whose extractor and
/// whose every byte after the content id, from offset 43 on, are of
/// [`LOW`], so that many read as facts.
fn byte_string(random: &mut Random) -> Vec<u8> {
    let length = random.below(128);
    let kind = random.below(3);
    let mut bytes: Vec<u8> = (0..length)
        .map(|at| {
            if kind == 2 && (at == 10 || at >= 43) {
                random.pick(&LOW)
            } else {
                random.byte()
            }
        })
        .collect();
    if kind > 0 && bytes.len() >= 2 {
        bytes[0] = 2;
        bytes[1] = if kind == 1 {
            u8::try_from(random.below(8)).unwrap()
        } else {
            8
        };
        resealed(&mut bytes);
    }
    bytes
}

/// Facts are pure: every drawn facts that the writer accepts reads back as written, and the writer refuses the rest.
///
/// Scenario: 2,000 facts are drawn from seeds 0 to 1,999, each holding up to three of every list, of every alternative of every sum, with texts of each UTF-8 width and numbers at each end of a varint's widths; of the facts of a file whose text was not read, half hold nothing but their header and half whatever was drawn; one in eight of the others names an enclosure past those that it holds, some of the rest a folded string that starts with an import past those held or lists its known strings in the other order, some of the rest say that an enclosure past those held catches, some of the rest have a call that ends before it starts, and some of the rest give one place more than they hold pragmas. Each is encoded twice, and what is written is read back.
///
/// Expected behavior:
/// - the census of what was drawn is exactly `DRAWN`: every alternative of every sum, each list holding an item, a lazy import, a name used while loading, each width of UTF-8, each number, a wide column, a file whose text was not read both saying nothing and saying something, an index past the enclosures, an anchor past the imports, known strings out of order, a clause said to catch that is no try clause held, a call that ends before it starts and a place of a pragma astray;
/// - each facts' two encodings are one, written or refused;
/// - each facts of a file whose text was not read that say something, each that name an enclosure that they do not hold, each whose folded string names an import that they do not hold or lists its known strings out of order, each that say a clause catches that is no `try` clause that they hold, each whose call ends before it starts, and each that give more places than pragmas, are refused by the writer as `Incoherent`;
/// - every other facts is written, and its encoding reads back as the facts that wrote it.
#[test]
fn facts_are_pure_every_drawn_facts_that_the_writer_accepts_reads_back_as_written() {
    let drawn: Vec<Facts> = (0..FACTS).map(|seed| Random::new(seed).facts()).collect();

    let encoded: Vec<[Result<Vec<u8>, EncodeError>; 2]> = drawn
        .iter()
        .map(|facts| [facts.encode(), facts.encode()])
        .collect();

    assert_eq!(census(&drawn), DRAWN);
    for (facts, [once, twice]) in drawn.iter().zip(&encoded) {
        assert_eq!(once, twice, "{facts:?}");
        if says_what_cannot_be(facts) {
            assert!(matches!(once, Err(EncodeError::Incoherent(_))), "{facts:?}");
        } else {
            let read = once.as_ref().map(|bytes| Facts::decode(bytes));
            assert_eq!(read.as_ref(), Ok(&Ok(facts.clone())), "{facts:?}");
        }
    }
}

/// Facts are pure: facts cut short are refused, at every length.
///
/// Scenario: the encodings of 50 facts that hold together, drawn from seeds 0 to 49, are each read cut at every length shorter than their own.
///
/// Expected behavior:
/// - the drawn encodings are each longer than their version and seal, 10 bytes;
/// - each proper prefix of each is refused.
#[test]
fn facts_are_pure_facts_cut_short_are_refused() {
    let encoded: Vec<Vec<u8>> = (0..CUT)
        .map(|seed| Random::new(seed).holding_together().encode().unwrap())
        .collect();

    let read: Vec<(usize, bool)> = encoded
        .iter()
        .flat_map(|once| (0..once.len()).map(|end| (end, Facts::decode(&once[..end]).is_err())))
        .collect();

    assert!(encoded.iter().all(|once| once.len() > 10));
    for (end, refused) in read {
        assert!(refused, "cut at {end}");
    }
}

/// Facts are pure: no bytes make the reader panic, and what it reads reads back the same.
///
/// Scenario: the reader is given 20,000 byte strings of up to 127 bytes drawn from a seed, where the smallest facts are 50 bytes, of three kinds, each a third of them: bytes of any value; such bytes opened with major 2 and a minor of 0 to 7 and sealed, so that they reach the facts; and bytes opened with major 2 and the later minor 7 and sealed so, whose bytes after the content id are small, so that many read as facts.
///
/// Expected behavior:
/// - the reader returns for every input, and every facts that it reads is read back the same once encoded again;
/// - a hundred or more of them read as facts, so that the reading back is made;
/// - some are refused before the seal, some at the seal, as `Corrupt`, and some after it, as `Malformed`;
/// - a third of them or more reach the facts.
#[test]
fn facts_are_pure_no_bytes_make_the_reader_panic() {
    let mut random = Random::new(u64::MAX);
    let (mut read_as_facts, mut read_back) = (0_u64, 0_u64);
    let (mut before, mut corrupt, mut malformed, mut reaching) = (0_u64, 0_u64, 0_u64, 0_u64);

    for _ in 0..BYTES {
        let bytes = byte_string(&mut random);
        let read = Facts::decode(&bytes);
        if let Some(again) = again(&read) {
            assert_eq!(again, read, "{bytes:?}");
            read_back += 1;
        }
        read_as_facts += u64::from(read.is_ok());
        reaching += u64::from(reached(&read));
        match read {
            Err(DecodeError::Unversioned | DecodeError::UnknownMajor { .. }) => before += 1,
            Err(DecodeError::Corrupt) => corrupt += 1,
            Err(DecodeError::Malformed(_)) => malformed += 1,
            Ok(_) | Err(DecodeError::Trailing { .. } | DecodeError::Incoherent(_)) => {}
        }
    }

    assert_eq!(read_back, read_as_facts);
    assert!(read_as_facts >= 100, "{read_as_facts}");
    assert!(
        before > 0 && corrupt > 0 && malformed > 0,
        "{before} {corrupt} {malformed}"
    );
    assert!(reaching * 3 >= BYTES, "{reaching}");
}

/// Facts are pure: no damaged facts make the reader panic, and damage that keeps no seal is refused.
///
/// Scenario: 5,000 encodings of facts that hold together, drawn from seeds 0 to 4,999, each with one byte set to a drawn value, one byte inserted, or a drawn byte appended; half of them are then sealed again, so that they reach the facts.
///
/// Expected behavior:
/// - the reader returns for every input, and every facts that it reads is read back the same once encoded again;
/// - each of the three mutations is made;
/// - of the damaged bytes left unsealed, none that differ from what was written reads as facts, and nearly all are refused as `Corrupt`;
/// - of those sealed again, nine in ten or more reach the facts, and some read as facts and some are refused.
#[test]
fn facts_are_pure_no_damaged_facts_make_the_reader_panic() {
    let mut random = Random::new(u64::MAX - 1);
    let (mut read_as_facts, mut read_back) = (0_u64, 0_u64);
    let (mut kinds, mut unsealed, mut unsealed_read, mut unsealed_corrupt) =
        ([0_u64; 3], 0_u64, 0_u64, 0_u64);
    let (mut sealed, mut sealed_reaching, mut sealed_read) = (0_u64, 0_u64, 0_u64);

    for seed in 0..DAMAGED {
        let written = Random::new(seed).holding_together().encode().unwrap();
        let mut bytes = written.clone();
        let at = random.below(bytes.len());
        let value = random.byte();
        let kind = random.below(3);
        match kind {
            0 => bytes[at] = value,
            1 => bytes.insert(at, value),
            _ => bytes.push(value),
        }
        kinds[kind] += 1;
        let seal_again = random.below(2) == 0;
        if seal_again {
            resealed(&mut bytes);
        }
        let read = Facts::decode(&bytes);
        if let Some(again) = again(&read) {
            assert_eq!(again, read, "{bytes:?}");
            read_back += 1;
        }
        read_as_facts += u64::from(read.is_ok());
        if seal_again {
            sealed += 1;
            sealed_reaching += u64::from(reached(&read));
            sealed_read += u64::from(read.is_ok());
        } else if bytes != written {
            unsealed += 1;
            unsealed_read += u64::from(read.is_ok());
            unsealed_corrupt += u64::from(read == Err(DecodeError::Corrupt));
        }
    }

    assert_eq!(read_back, read_as_facts);
    assert!(kinds.iter().all(|made| *made > 0), "{kinds:?}");
    assert_eq!(unsealed_read, 0);
    assert!(
        unsealed_corrupt * 10 >= unsealed * 9,
        "{unsealed_corrupt} of {unsealed}"
    );
    assert!(
        sealed_reaching * 10 >= sealed * 9,
        "{sealed_reaching} of {sealed}"
    );
    assert!(
        sealed_read > 0 && sealed_read < sealed,
        "{sealed_read} of {sealed}"
    );
}
