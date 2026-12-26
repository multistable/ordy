// SPDX-License-Identifier: MIT OR Apache-2.0
//! What minor 1 appends: its bytes written out by hand from postcard's wire
//! format, as `golden.rs` writes minor 0's, kept as minor 1's golden, which
//! the reader reads and the writer writes under minor 7 with the empty lists
//! that minor 2, minor 3, minor 4, minor 5 and minor 7 append and the place of the pragma that minor 6 appends; minor 0's bytes of the same file
//! read with each list of minor 1 empty; and the one check of coherence over
//! what the lists of minor 1 hold. The seal is the first 8 bytes of the
//! SHA-256 of the version and of every byte after the seal, as Python's
//! `hashlib` gives it for the bytes written out here.

use super::conftest::{CONFTEST, CONFTEST_ID, conftest, written};
use super::plugin::{declared, hex, latin, sealed};
use crate::{Chain, DecodeError, EncodeError, Facts, Fixture, Literal, ParseStatus};

/// The seal of [`CONFTEST`]'s facts under version 2.1.
const CONFTEST_SEAL: &str = "caae36a2c14f85da";

/// What the writer and the reader say of facts of a file whose text was not
/// read that say anything.
const SAYS_NOTHING: &str = "a file whose text was not read says nothing, and these facts hold an enclosure, a definition, an import, a name list, a cap, a string, a chain, a fixture, a request, a pragma, a folded string, a clause that catches, names installed at load, a main guard or a call";

/// What the writer and the reader say of facts that name an enclosure that
/// they do not hold.
const STANDS_NOWHERE: &str = "a definition, an import, a string, a chain, a fixture, a request, a folded string, a call or an enclosure stands in an enclosure that the facts do not hold before it, or a fixture's body is none of them";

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

/// Returns the bytes of the fields that minor 0 writes of [`CONFTEST`]'s
/// facts: the header, two bodies, three definitions, two imports and two
/// empty name lists.
pub(super) fn minor_0() -> Vec<u8> {
    joined(&[
        &[0x07], // extractor 7
        &hex(CONFTEST_ID),
        &[0x00, 0x00], // Valid, no cap
        &[0x02],       // two enclosures
        &[0x00, 0x01], // Body, Function
        &text("database"),
        &[0x00],       // inside nothing
        &[0x00, 0x01], // Body, Function
        &text("test_load"),
        &[0x00], // inside nothing
        &[0x03], // three definitions
        &[0x02], // Assignment
        &text("pytest_plugins"),
        &[0x04, 0x01, 0x00], // line 4, column 1, in no enclosure
        &[0x01],             // Function
        &text("database"),
        &[0x08, 0x05, 0x00], // line 8, column 5, in no enclosure
        &[0x01],             // Function
        &text("test_load"),
        &[0x0d, 0x05, 0x00], // line 13, column 5, in no enclosure
        &[0x02],             // two imports
        &[0x00],             // Module
        &text("pytest"),
        &[0x00, 0x01, 0x01, 0x00, 0x00], // no alias, line 1, column 1, in no enclosure, not lazy
        &[0x01, 0x07, 0x02],             // used while loading at line 7, column 2
        &[0x01, 0x00],                   // Name, Absolute
        &text("app"),
        &text("models"),
        &[0x00, 0x02, 0x01, 0x00, 0x00, 0x00], // no alias, line 2, column 1, in no enclosure, not lazy, unused
        &[0x00, 0x00],                         // no statement of either name list
    ])
}

/// Returns the bytes of the strings, the chains and the fixtures that minor 1
/// appends of [`CONFTEST`]'s facts.
pub(super) fn strings_to_fixtures() -> Vec<u8> {
    joined(&[
        &[0x02], // two strings
        &text("app.plugin"),
        &[0x04, 0x12, 0x00], // line 4, column 18, in no enclosure
        &text("app.config"),
        &[0x09, 0x1e, 0x01, 0x00], // line 9, column 30, in enclosure 0
        &[0x03],                   // three chains
        &text("pytest.fixture"),
        &[0x07, 0x02, 0x00], // line 7, column 2, in no enclosure
        &text("models.store.open"),
        &[0x09, 0x0c, 0x01, 0x00], // line 9, column 12, in enclosure 0
        &text("pytest.mark.usefixtures"),
        &[0x0c, 0x02, 0x00], // line 12, column 2, in no enclosure
        &[0x01],             // one fixture
        &text("database"),
        &[0x01], // a decorator
        &text("pytest.fixture"),
        &[0x01], // FixtureName, Given
        &text("db"),
        &[0x02, 0x00, 0x00], // Autouse, True; options Whole; body 0
        &[0x08, 0x05, 0x00], // line 8, column 5, in no enclosure
    ])
}

/// Returns the bytes of the requests, the plugin list and the pragmas that
/// minor 1 appends of [`CONFTEST`]'s facts.
pub(super) fn requests_to_pragmas() -> Vec<u8> {
    joined(&[
        &[0x05], // five requests
        &[0x00], // Parameter
        &text("tmp_path"),
        &[0x00, 0x08, 0x0e, 0x01, 0x00], // no default, line 8, column 14, in enclosure 0
        &[0x01, 0x01],                   // UseFixtures, a called chain
        &text("pytest.mark.usefixtures"),
        &[0x02], // two names
        &text("db"),
        &text("log"),
        &[0x00, 0x0c, 0x02, 0x00], // Whole, line 12, column 2, in no enclosure
        &[0x00],                   // Parameter
        &text("db"),
        &[0x00, 0x0d, 0x0f, 0x01, 0x01], // no default, line 13, column 15, in enclosure 1
        &[0x00],                         // Parameter
        &text("retries"),
        &[0x01, 0x0d, 0x13, 0x01, 0x01], // a default, line 13, column 19, in enclosure 1
        &[0x02, 0x01],                   // Value, a called chain
        &text("request.getfixturevalue"),
        &[0x01, 0x0f, 0x05, 0x01, 0x01], // Computed, line 15, column 5, in enclosure 1
        &[0x01, 0x04, 0x01, 0x00, 0x00], // one plugin list: line 4, column 1, no guard, Sets
        &[0x01],                         // one name
        &text("app.plugin"),
        &[0x00], // Whole
        &[0x01], // one pragma
        &text("tool"),
        &text("loads"),
        &[0x02], // two arguments
        &text("app.config"),
        &text("app.store"),
        &[0x09, 0x2d], // line 9, column 45
    ])
}

/// Minor 1 appends its six lists after the whole of minor 0's fields, each item's fields in the order of its type.
///
/// Scenario: the facts of a module of 335 bytes that writes a dotted string twice in two places, three chains, a fixture with a name and `autouse`, a parameter without a default and one with, a `usefixtures`, a `getfixturevalue` of a computed name, a plugin list and a pragma are built by hand; the bytes that minor 1 wrote of them are written out from the wire format, field by field, and read; then the facts are encoded.
///
/// Expected behavior:
/// - the module holds 335 bytes;
/// - minor 1's bytes, the version 2.1, the seal, minor 0's fields, then the strings, the chains, the fixtures, the requests, the plugin list and the pragmas, as written out below, 452 of them, read as the facts, their lists of minor 2, minor 3, minor 4 and minor 5 empty and their pragma at the top level;
/// - the facts are written as the same fields under version 2.7, then five bytes, for the empty lists of minor 2, minor 3, minor 4 and minor 5 and for a file that installs nothing, and two for the one place, at the top level, that minor 6 appends, then the empty list of minor 7, sealed: 460 bytes;
/// - they read back as the facts that wrote them.
#[test]
fn minor_1_appends_its_six_lists_after_the_whole_of_minor_0_s_fields() {
    let facts = conftest();
    let lists = joined(&[&minor_0(), &strings_to_fixtures(), &requests_to_pragmas()]);
    let minor_1 = joined(&[&[0x02, 0x01], &hex(CONFTEST_SEAL), &lists]);

    let encoded = facts.encode().unwrap();

    assert_eq!(CONFTEST.len(), 335);
    assert_eq!(minor_1.len(), 452);
    assert_eq!(Facts::decode(&minor_1), Ok(facts.clone()));
    assert_eq!(
        encoded,
        sealed(
            &[0x02, 0x07],
            &joined(&[&lists, &[0x00; 5], &[0x01, 0x00, 0x00]])
        )
    );
    assert_eq!(encoded.len(), 460);
    assert_eq!(Facts::decode(&encoded), Ok(facts));
}

/// A reader of minor 1 reads the bytes of minor 0 with each list that minor 1 appends empty.
///
/// Scenario: the fields that minor 0 writes of a module's facts are sealed under version 2.0 and read; then the same bytes with the six lists of minor 1 after them, under version 2.0.
///
/// Expected behavior:
/// - the first reads as the facts of minor 0's fields, each of the six lists empty;
/// - the second is refused as `Trailing`, minor 0: minor 0 writes no list of minor 1, so a reader never takes one from its bytes.
#[test]
fn a_reader_of_minor_1_reads_minor_0_s_bytes_with_each_appended_list_empty() {
    let earlier = sealed(&[0x02, 0x00], &minor_0());
    let lists = joined(&[&strings_to_fixtures(), &requests_to_pragmas()]);
    let mislabelled = sealed(&[0x02, 0x00], &joined(&[&minor_0(), &lists]));

    let read = [earlier, mislabelled].map(|bytes| Facts::decode(&bytes));

    assert_eq!(read[0], Ok(written()));
    assert_eq!(
        read[1],
        Err(DecodeError::Trailing {
            minor: 0,
            bytes: lists.len()
        })
    );
}

/// Returns `silent`, the facts of a file whose text was not read, six times,
/// each given one item of one list of minor 1 alone.
fn saying_one_appended_thing_each(silent: &Facts) -> [Facts; 6] {
    let full = conftest();
    let mut saying = [(); 6].map(|()| silent.clone());
    saying[0].strings.push(Literal {
        within: None,
        ..full.strings[0].clone()
    });
    saying[1].chains.push(Chain {
        within: None,
        ..full.chains[0].clone()
    });
    saying[2].fixtures.extend(full.fixtures);
    saying[3].requests.push(full.requests[1].clone());
    saying[4].pytest_plugins.extend(full.pytest_plugins);
    saying[5].pragmas.extend(full.pragmas);
    saying
}

/// Returns the bytes of `facts` in the wire format, sealed under version
/// 2.7, with no check: what the crate's own writer writes of no facts that
/// do not hold together.
fn unchecked(facts: &Facts) -> Vec<u8> {
    sealed(&[0x02, 0x07], &postcard::to_allocvec(facts).unwrap())
}

/// Facts of a file whose text was not read that hold an item of a list of minor 1 are refused by the writer and the reader alike.
///
/// Scenario: the members are the facts of a file that is not UTF-8 and of a file that declares another encoding, each given one item alone of one list of minor 1: a string, a chain, a fixture, a request, a plugin list and a pragma. Each is encoded, and each is read from bytes written in the wire format with no check.
///
/// Expected behavior:
/// - the writer refuses each of the twelve as `Incoherent`, saying that a file whose text was not read says nothing;
/// - the reader refuses each of the twelve in the same words.
#[test]
fn facts_of_a_file_not_read_that_hold_an_appended_item_are_refused() {
    let mut saying = saying_one_appended_thing_each(&latin()).to_vec();
    saying.extend(saying_one_appended_thing_each(&declared()));

    let written: Vec<_> = saying.iter().map(Facts::encode).collect();
    let read: Vec<_> = saying
        .iter()
        .map(|facts| Facts::decode(&unchecked(facts)))
        .collect();

    assert_eq!(saying.len(), 12);
    for member in 0..12 {
        assert_eq!(
            written[member],
            Err(EncodeError::Incoherent(SAYS_NOTHING)),
            "member {member}"
        );
        assert_eq!(
            read[member],
            Err(DecodeError::Incoherent(SAYS_NOTHING)),
            "member {member}"
        );
    }
}

/// An item of minor 1 that names an enclosure that the facts do not hold is refused by the writer and the reader alike.
///
/// Scenario: the members are a valid file's facts with no enclosure, each given one item that names enclosure 0: a string in it, a chain in it, a fixture in it, a fixture whose body it is, and a request in it. Beside them, the same five items with the facts holding the enclosure are encoded and read back.
///
/// Expected behavior:
/// - the writer refuses each of the five as `Incoherent`, saying that something stands in an enclosure that the facts do not hold before it;
/// - the reader refuses each of the five in the same words;
/// - with the enclosure held, the facts are written and read back.
#[test]
fn an_appended_item_that_names_an_enclosure_not_held_is_refused() {
    let full = conftest();
    let mut valid = latin();
    valid.header.parse = ParseStatus::Valid;
    let fixture = Fixture {
        within: None,
        body: 0,
        ..full.fixtures[0].clone()
    };
    let mut standing = [(); 5].map(|()| valid.clone());
    standing[0].strings.push(full.strings[1].clone());
    standing[1].chains.push(full.chains[1].clone());
    standing[2].fixtures.push(Fixture {
        within: Some(0),
        ..fixture.clone()
    });
    standing[3].fixtures.push(fixture);
    standing[4].requests.push(full.requests[0].clone());
    let mut held = standing[2].clone();
    held.enclosures.push(full.enclosures[0].clone());
    held.strings.push(full.strings[1].clone());
    held.chains.push(full.chains[1].clone());
    held.requests.push(full.requests[0].clone());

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
    assert_eq!(kept, Ok(Ok(held)));
}
