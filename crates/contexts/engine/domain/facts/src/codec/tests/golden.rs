// SPDX-License-Identifier: MIT OR Apache-2.0
//! The bytes of facts, each written out by hand from postcard's wire format
//! (its specification, version 1): a varint of seven bits to a byte, the
//! low bits first; a text as the varint of its length and its UTF-8; a list
//! as the varint of its length and its items; an option as `0`, or `1` and
//! its value; a `bool` as `0` or `1`; an alternative as the varint of its
//! index, in the order that its type declares, then its fields; a struct
//! as its fields in order; the content id as its 32 bytes. Each seal is
//! the first 8 bytes of the SHA-256 of the version and of every byte after
//! the seal, as Python's `hashlib` gives it for the bytes written out here.
//! These are the bytes that minor 0 wrote, kept as its golden: the reader
//! reads them, and the writer writes the same fields under minor 6, then
//! the six lists that minor 1 appends, which `appended.rs` writes out, the
//! list that minor 2 appends, which `folded.rs` writes out, the list and
//! the flag that minor 3 appends, which `catching.rs` writes out, the list
//! that minor 4 appends, which `guarded.rs` writes out, the list that
//! minor 5 appends, which `called.rs` writes out, and the list that minor 6
//! appends, which `placed.rs` writes out.

use super::plugin::{
    DECLARED, DECLARED_ID, LATIN, LATIN_ID, NESTED, NESTED_ID, OPEN, OPEN_ID, PLUGIN, PLUGIN_ID,
    declared, hex, latin, nested, open, plugin, sealed,
};

/// The seal of [`PLUGIN`]'s facts.
const PLUGIN_SEAL: &str = "b8ee33bba3ac0a7a";

/// The seal of [`LATIN`]'s facts.
const LATIN_SEAL: &str = "754fb44411db3a18";

/// The seal of [`OPEN`]'s facts.
const OPEN_SEAL: &str = "fd6355d387e83991";

/// The seal of [`NESTED`]'s facts.
const NESTED_SEAL: &str = "59b15ef30c26e5fb";

/// The seal of [`DECLARED`]'s facts.
const DECLARED_SEAL: &str = "1323dc226928232a";
use crate::Facts;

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

/// Returns the bytes of [`PLUGIN`]'s thirteen enclosures: each its body or
/// its guard, `Within`'s index and then its own, then the enclosure that it
/// stands in, `0` for none, or `1` and its index.
fn enclosures() -> Vec<u8> {
    joined(&[
        &[0x0d],       // thirteen enclosures
        &[0x00, 0x00], // Body, Class
        &text("Plugin"),
        &[0x00],       // inside nothing
        &[0x00, 0x02], // Body, Method
        &text("load"),
        &[0x01, 0x00],                   // inside enclosure 0
        &[0x01, 0x00, 0x00],             // Guard, TypeChecking, inside nothing
        &[0x01, 0x01, 0x00, 0x01, 0x00], // Guard, Try, Try, with a finally, inside nothing
        &[0x01, 0x01, 0x01, 0x01, 0x00], // Guard, Try, Except, with a finally, inside nothing
        &[0x01, 0x01, 0x02, 0x01, 0x00], // Guard, Try, Else, with a finally, inside nothing
        &[0x01, 0x03, 0x01, 0x05],       // Guard, With, inside enclosure 5
        &[0x01, 0x04, 0x01, 0x06],       // Guard, For, inside enclosure 6
        &[0x01, 0x05, 0x01, 0x07],       // Guard, While, inside enclosure 7
        &[0x01, 0x06, 0x01, 0x08],       // Guard, Match, inside enclosure 8
        &[0x01, 0x02, 0x01, 0x09],       // Guard, If, inside enclosure 9
        &[0x00, 0x01],                   // Body, Function
        &text("check"),
        &[0x01, 0x0a],             // inside enclosure 10
        &[0x01, 0x01, 0x03, 0x00], // Guard, Try, Finally, inside nothing
    ])
}

/// Returns the bytes of [`PLUGIN`]'s definitions.
fn definitions() -> Vec<u8> {
    joined(&[
        &[0x07], // seven definitions
        &[0x02], // Assignment
        &text("SEP"),
        &[0x07, 0x01, 0x00], // line 7, column 1, in no enclosure
        &[0x00],             // Class
        &text("Plugin"),
        &[0x09, 0x07, 0x00], // line 9, column 7, in no enclosure
        &[0x01],             // Function
        &text("load"),
        &[0x0a, 0x09, 0x01, 0x00], // line 10, column 9, in enclosure 0
        &[0x01],                   // Function
        &text("check"),
        &[0x1b, 0x21, 0x01, 0x0a], // line 27, column 33, in enclosure 10
        &[0x02],                   // Assignment
        &text("__all__"),
        &[0x1e, 0x05, 0x01, 0x0c], // line 30, column 5, in enclosure 12
        &[0x02],                   // Assignment
        &text("__all__"),
        &[0x1f, 0x01, 0x00], // line 31, column 1, in no enclosure
        &[0x02],             // Assignment
        &text("__lazy_modules__"),
        &[0x20, 0x01, 0x00], // line 32, column 1, in no enclosure
    ])
}

/// Returns the bytes of [`PLUGIN`]'s first five imports.
fn imports_to_pickle() -> Vec<u8> {
    joined(&[
        &[0x09], // nine imports
        &[0x00], // Module
        &text("os.path"),
        &[0x01], // an alias
        &text("p"),
        &[0x02, 0x01, 0x00, 0x00], // line 2, column 1, in no enclosure, not lazy
        &[0x01, 0x07, 0x07],       // used while loading at line 7, column 7
        &[0x01, 0x01, 0x02, 0x00], // Name, Relative, level 2, no module
        &text("sibling"),
        &[0x00],                   // no alias
        &[0x03, 0x01, 0x00, 0x00], // line 3, column 1, in no enclosure, not lazy
        &[0x01, 0x1e, 0x1b],       // used while loading at line 30, column 27
        &[0x02, 0x01, 0x01, 0x01], // Star, Relative, level 1, a module
        &text("pkg"),
        &[0x04, 0x01, 0x00, 0x00, 0x00], // line 4, column 1, in no enclosure, not lazy, unused
        &[0x01, 0x00],                   // Name, Absolute
        &text("json"),
        &text("loads"),
        &[0x00],                         // no alias
        &[0x05, 0x01, 0x00, 0x01, 0x00], // line 5, column 1, in no enclosure, lazy, unused
        &[0x00],                         // Module
        &text("pickle"),
        &[0x00, 0x0b, 0x09], // no alias, line 11, column 9
        &[0x01, 0x01],       // in enclosure 1
        &[0x00, 0x00],       // not lazy, unused
    ])
}

/// Returns the bytes of [`PLUGIN`]'s last four imports.
fn imports_from_typing() -> Vec<u8> {
    joined(&[
        &[0x01, 0x00], // Name, Absolute
        &text("typing"),
        &text("Any"),
        &[0x00, 0x0e, 0x05], // no alias, line 14, column 5
        &[0x01, 0x02],       // in enclosure 2
        &[0x00, 0x00],       // not lazy, unused
        &[0x00],             // Module
        &text("tomllib"),
        &[0x00, 0x11, 0x05], // no alias, line 17, column 5
        &[0x01, 0x03],       // in enclosure 3
        &[0x00, 0x00],       // not lazy, unused
        &[0x00],             // Module
        &text("tomli"),
        &[0x01], // an alias
        &text("tomllib"),
        &[0x13, 0x05], // line 19, column 5
        &[0x01, 0x04], // in enclosure 4
        &[0x00, 0x00], // not lazy, unused
        &[0x00],       // Module
        &text("re"),
        &[0x00, 0x1c, 0x21], // no alias, line 28, column 33
        &[0x01, 0x0b],       // in enclosure 11
        &[0x00, 0x00],       // not lazy, unused
    ])
}

/// Returns the bytes that minor 6 writes of facts whose bytes under minor 0
/// are `minor_0`: the same fields under version 2.6, then six empty lists of
/// minor 1, the empty list of minor 2, the empty list of minor 3 and minor
/// 3's false for a file that installs nothing, the empty list of minor 4
/// the empty list of minor 5 and the empty list of minor 6, sealed as the
/// codec seals them.
fn under_minor_6(minor_0: &[u8]) -> Vec<u8> {
    sealed(
        &[0x02, 0x06],
        &joined(&[minor_0.get(10..).unwrap(), &[0x00; 12]]),
    )
}

/// Returns the bytes of [`PLUGIN`]'s facts, as minor 0 wrote them.
pub(super) fn plugin_bytes() -> Vec<u8> {
    joined(&[
        &[0x02, 0x00], // version 2.0
        &hex(PLUGIN_SEAL),
        &[0x07], // extractor 7
        &hex(PLUGIN_ID),
        &[0x00, 0x00], // Valid, no cap
        &enclosures(),
        &definitions(),
        &imports_to_pickle(),
        &imports_from_typing(),
        &[0x01, 0x20, 0x01, 0x00, 0x00], // one: line 32, column 1, no guard, Sets
        &[0x01],                         // one name
        &text("json"),
        &[0x00],                   // Whole
        &[0x02, 0x1e, 0x05],       // two: line 30, column 5
        &[0x01, 0x01, 0x03, 0x00], // one guard: Try, Finally; Sets
        &[0x01],                   // one name
        &text("Plugin"),
        &[0x01],                   // Partial
        &[0x1f, 0x01, 0x00, 0x01], // line 31, column 1, no guard, Extends
        &[0x01],                   // one name
        &text("SEP"),
        &[0x00], // Whole
    ])
}

/// Facts are written as the version, the seal, then each field in the order of its type, in postcard's wire format, and minor 0's bytes are read as they were written.
///
/// Scenario: the facts of a module of 663 bytes that writes each form of import, each body, each guard, each clause of a `try` statement that has a `finally`, each kind of definition, the three assignments to its lists of names among them, and two changes of a list of names are built by hand, with no list of minor 1; the bytes that minor 0 wrote of them are written out from the wire format, field by field, and read; then the facts are encoded.
///
/// Expected behavior:
/// - the module holds 663 bytes;
/// - minor 0's bytes, 398 of them, the seal among them, read as the facts, each list of minor 1, minor 2, minor 3, minor 4, minor 5 and minor 6 empty;
/// - the facts are written as the same fields under version 2.6, then twelve bytes, one for each empty list of minor 1, of minor 2, of minor 3, of minor 4, of minor 5 and of minor 6 and one for a file that installs nothing, sealed: 410 bytes;
/// - they read back as the facts that wrote them.
#[test]
fn facts_are_written_as_the_version_the_seal_then_each_field_in_the_order_of_its_type() {
    let facts = plugin();
    let minor_0 = plugin_bytes();

    let encoded = facts.encode().unwrap();

    assert_eq!(PLUGIN.len(), 663);
    assert_eq!(minor_0.len(), 398);
    assert_eq!(Facts::decode(&minor_0), Ok(facts.clone()));
    assert_eq!(encoded, under_minor_6(&minor_0));
    assert_eq!(encoded.len(), 410);
    assert_eq!(Facts::decode(&encoded), Ok(facts));
}

/// Each parse status and a cap are written as their index and their fields.
///
/// Scenario: the facts of four files are built by hand, their bytes under minor 0 written out and read, and the facts encoded: one that is not UTF-8 from its eleventh byte, one that the grammar refuses on its first line, one whose import an extractor bounded at one guard did not read, with a cap on line 3, and one that declares the encoding Latin-1.
///
/// Expected behavior:
/// - the first is `NotUtf8`, index 1, with offset 10, and holds nothing else;
/// - the second is `Invalid`, index 2, with one place, line 1 and the parser's words;
/// - the third is `Valid` with one cap, `Depth`, index 0, bound 1 and line 3;
/// - the fourth is `Encoded`, index 3, with the encoding's name as written, and holds nothing else;
/// - under minor 0 each is 51, 75, 53 and 58 bytes, its seal among them, and reads as the facts;
/// - each is written as those fields under version 2.6, then eight empty lists, a false and three empty lists, sealed: 63, 87, 65 and 70 bytes;
/// - each reads back as the facts that wrote it.
#[test]
fn each_parse_status_and_a_cap_are_written_as_their_index_and_their_fields() {
    let nothing: &[u8] = &[0x00, 0x00, 0x00, 0x00, 0x00];
    let latin_bytes = joined(&[
        &[0x02, 0x00],
        &hex(LATIN_SEAL),
        &[0x07],
        &hex(LATIN_ID),
        &[0x01, 0x0a, 0x00], // NotUtf8 at 10, no cap
        nothing,
    ]);
    let open_bytes = joined(&[
        &[0x02, 0x00],
        &hex(OPEN_SEAL),
        &[0x07],
        &hex(OPEN_ID),
        &[0x02, 0x01, 0x01], // Invalid, one place, line 1
        &text("Expected a module name"),
        &[0x00], // no cap
        nothing,
    ]);
    let nested_bytes = joined(&[
        &[0x02, 0x00],
        &hex(NESTED_SEAL),
        &[0x07],
        &hex(NESTED_ID),
        &[0x00, 0x01, 0x00, 0x01, 0x03], // Valid, one cap: Depth, bound 1, line 3
        nothing,
    ]);
    let declared_bytes = joined(&[
        &[0x02, 0x00],
        &hex(DECLARED_SEAL),
        &[0x07],
        &hex(DECLARED_ID),
        &[0x03], // Encoded
        &text("latin-1"),
        &[0x00], // no cap
        nothing,
    ]);

    let encoded = [latin(), open(), nested(), declared()].map(|facts| facts.encode().unwrap());

    assert_eq!(
        (LATIN.len(), OPEN.len(), NESTED.len(), DECLARED.len()),
        (12, 9, 33, 30)
    );
    let minor_0 = [latin_bytes, open_bytes, nested_bytes, declared_bytes];
    assert_eq!(minor_0.each_ref().map(Vec::len), [51, 75, 53, 58]);
    let read_0 = minor_0.each_ref().map(|bytes| Facts::decode(bytes));
    assert_eq!(
        read_0,
        [Ok(latin()), Ok(open()), Ok(nested()), Ok(declared())]
    );
    assert_eq!(encoded[0], under_minor_6(&minor_0[0]));
    assert_eq!(encoded[1], under_minor_6(&minor_0[1]));
    assert_eq!(encoded[2], under_minor_6(&minor_0[2]));
    assert_eq!(encoded[3], under_minor_6(&minor_0[3]));
    assert_eq!(encoded.each_ref().map(Vec::len), [63, 87, 65, 70]);
    assert_eq!(Facts::decode(&encoded[0]), Ok(latin()));
    assert_eq!(Facts::decode(&encoded[1]), Ok(open()));
    assert_eq!(Facts::decode(&encoded[2]), Ok(nested()));
    assert_eq!(Facts::decode(&encoded[3]), Ok(declared()));
}
