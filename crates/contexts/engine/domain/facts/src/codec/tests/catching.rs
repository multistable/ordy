// SPDX-License-Identifier: MIT OR Apache-2.0
//! What minor 3 appends: the `try` clauses that catch an import's failure,
//! their bytes written out by hand from postcard's wire format, after
//! minor 0's bytes of the same file as `golden.rs` writes them out, and
//! before the empty lists of minor 4, minor 5 and minor 6; minor 2's bytes of the same file read
//! with the list of minor 3 empty; and the
//! one check of coherence over what the list holds. The seal is the first 8
//! bytes of the SHA-256 of the version and of every byte after the seal, as
//! Python's `hashlib` gives it for the bytes written out here.

use super::golden::plugin_bytes;
use super::plugin::{PLUGIN, hex, latin, plugin, sealed};
use crate::{Catches, Catching, Clause, DecodeError, Enclosure, EncodeError, Facts, Guard, Within};

/// The seal of [`PLUGIN`]'s facts under version 2.6, where its `try` clause
/// catches.
const CATCHING_SEAL: &str = "12f91077ebd328e0";

/// What the writer and the reader say of facts of a file whose text was not
/// read that say anything.
const SAYS_NOTHING: &str = "a file whose text was not read says nothing, and these facts hold an enclosure, a definition, an import, a name list, a cap, a string, a chain, a fixture, a request, a pragma, a folded string, a clause that catches, names installed at load, a main guard or a call";

/// What the writer and the reader say of a clause said to catch that is no
/// `try` clause that the facts hold, or of clauses not each once and in
/// order.
const NO_CLAUSE: &str = "a clause said to catch an import's failure is not a `try` clause that the facts hold, or the clauses are not each once and in order";

/// Returns [`PLUGIN`]'s facts, whose `try` clause, enclosure 3, catches an
/// import's failure: its statement's handler names `ImportError`; and which
/// are said to install names at load.
fn catching() -> Facts {
    Facts {
        catching: vec![clause(3)],
        installs: true,
        ..plugin()
    }
}

/// Returns the clause at `index` said to catch every failure.
const fn clause(index: u32) -> Catching {
    Catching {
        clause: index,
        catches: Catches::ImportError,
    }
}

/// Returns the bytes of [`PLUGIN`]'s fields of minor 0 and of the six empty
/// lists of minor 1 and the empty list of minor 2: what minor 2 writes after
/// its version and its seal.
fn through_minor_2() -> Vec<u8> {
    [plugin_bytes().get(10..).unwrap(), &[0x00; 7]].concat()
}

/// Minor 3 appends the clauses that catch after the whole of minor 2's list, each as its index among the enclosures and which failures it catches, and then whether the file installs names at load.
///
/// Scenario: the facts of a module of 663 bytes whose `try` statement's handler names `ImportError` are built by hand, the statement's `try` clause, its fourth enclosure, said to catch, and encoded; the bytes expected are minor 0's fields as `golden.rs` writes them out, then the empty lists of minor 1 and minor 2, then the list of minor 3.
///
/// Expected behavior:
/// - the module holds 663 bytes;
/// - the bytes are exactly the version 2.6, the seal, minor 0's fields, seven empty lists, then one clause, enclosure 3, catching every failure, then true, then the empty lists of minor 4, minor 5 and minor 6: 412 bytes;
/// - they read back as the facts that wrote them.
#[test]
fn minor_3_appends_the_clauses_that_catch_after_the_whole_of_minor_2_s_list() {
    let facts = catching();
    let expected = [
        &[0x02, 0x06][..],
        &hex(CATCHING_SEAL),
        &through_minor_2(),
        &[0x01, 0x03, 0x00], // one clause: enclosure 3, catching every failure
        &[0x01],             // the file installs names at load
        &[0x00],             // no main guard
        &[0x00],             // no call
        &[0x00],             // no place of a pragma
    ]
    .concat();

    let encoded = facts.encode().unwrap();

    assert_eq!(PLUGIN.len(), 663);
    assert_eq!(encoded, expected);
    assert_eq!(encoded.len(), 412);
    assert_eq!(Facts::decode(&encoded), Ok(facts));
}

/// A reader of minor 3 reads the bytes of minor 2 with the list that minor 3 appends empty.
///
/// Scenario: minor 0's fields and the empty lists of minor 1 and minor 2 of a module's facts are sealed under version 2.2 and read; then the same bytes with the clause that catches after them, sealed under version 2.2.
///
/// Expected behavior:
/// - the first, 405 bytes, reads as the facts with no clause that catches;
/// - the second is refused as `Trailing`, minor 2, 4 bytes: minor 2 writes no list of minor 3, so a reader never takes one from its bytes.
#[test]
fn a_reader_of_minor_3_reads_minor_2_s_bytes_with_the_clauses_empty() {
    let earlier = sealed(&[0x02, 0x02], &through_minor_2());
    let mislabelled = sealed(
        &[0x02, 0x02],
        &[&through_minor_2()[..], &[0x01, 0x03, 0x00, 0x01]].concat(),
    );

    let read = [&earlier, &mislabelled].map(|bytes| Facts::decode(bytes));

    assert_eq!(earlier.len(), 405);
    assert_eq!(read[0], Ok(plugin()));
    assert_eq!(read[1], Err(DecodeError::Trailing { minor: 2, bytes: 4 }));
}

/// Returns the bytes of `facts` in the wire format, sealed under version
/// 2.6, with no check: what the crate's own writer writes of no facts that
/// do not hold together.
fn unchecked(facts: &Facts) -> Vec<u8> {
    sealed(&[0x02, 0x06], &postcard::to_allocvec(facts).unwrap())
}

/// Returns the members that the writer and the reader refuse, each with
/// the words that they refuse it in: facts of a file that is not UTF-8 that
/// say a clause catches, and of one that says it installs names; and facts
/// that say a clause catches of their `except` clause, of their `finally`
/// clause, of an enclosure past those that they hold, and of their `try`
/// clause twice.
fn refused() -> [(Facts, &'static str); 6] {
    let mut not_utf_8 = latin();
    not_utf_8.catching.push(clause(0));
    let installing = Facts {
        installs: true,
        ..latin()
    };
    let astray = |indices: Vec<u32>| Facts {
        catching: indices.into_iter().map(clause).collect(),
        ..plugin()
    };
    [
        (not_utf_8, SAYS_NOTHING),
        (installing, SAYS_NOTHING),
        (astray(vec![4]), NO_CLAUSE),
        (astray(vec![12]), NO_CLAUSE),
        (astray(vec![13]), NO_CLAUSE),
        (astray(vec![3, 3]), NO_CLAUSE),
    ]
}

/// A clause that the facts cannot hold as catching is refused by the writer and the reader alike.
///
/// Scenario: the members are six facts, each saying what they cannot: a clause that catches in the facts of a file that is not UTF-8; that such a file installs names; a clause that catches in their `except` clause, enclosure 4; their `finally` clause, enclosure 12; enclosure 13, past the thirteen that they hold; and their `try` clause twice. Each is encoded, and each is read from bytes written in the wire format with no check. Beside them, the facts whose `try` clause alone catches are encoded and read back.
///
/// Expected behavior:
/// - the writer refuses each of the six as `Incoherent`: the first two saying that a file whose text was not read says nothing, the other four that a clause said to catch is no `try` clause that the facts hold, or the clauses are not each once and in order;
/// - the reader refuses each of the six in the same words;
/// - the facts whose `try` clause alone catches are written and read back.
#[test]
fn a_clause_that_the_facts_cannot_hold_as_catching_is_refused() {
    let members = refused();

    let written = members.each_ref().map(|(facts, _)| facts.encode());
    let read = members
        .each_ref()
        .map(|(facts, _)| Facts::decode(&unchecked(facts)));
    let kept = catching().encode().map(|bytes| Facts::decode(&bytes));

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
    assert_eq!(kept, Ok(Ok(catching())));
}

/// Returns whether `enclosure` is a `try` clause, which alone may catch.
pub(super) fn is_try(enclosure: &Enclosure) -> bool {
    matches!(
        enclosure.within,
        Within::Guard(Guard::Try(Clause::Try { .. }))
    )
}

/// Returns whether a clause that `facts` say catches is no `try` clause
/// that they hold, or whether the clauses are not each once and in order.
pub(super) fn catches_astray(facts: &Facts) -> bool {
    let astray = |catching: &Catching| {
        let held = usize::try_from(catching.clause)
            .ok()
            .and_then(|index| facts.enclosures.get(index));
        !held.is_some_and(is_try)
    };
    let disordered = facts
        .catching
        .windows(2)
        .any(|pair| pair[0].clause >= pair[1].clause);
    facts.catching.iter().any(astray) || disordered
}
