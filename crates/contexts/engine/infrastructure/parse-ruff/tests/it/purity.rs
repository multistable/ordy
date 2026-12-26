// SPDX-License-Identifier: MIT OR Apache-2.0
//! The law that facts are pure, through the extractor: the same bytes give
//! the same facts on every run and in any order of files, and nothing but
//! the bytes is given. An expected digest is the one that `shasum -a 256`
//! gives the same bytes.

use facts::{ContentId, Extractor, Facts};
use ordy_parse_ruff::EXTRACTOR;

use crate::given::extracted;

/// The files that the readings read: one that imports, one that the grammar
/// refuses, one that is not UTF-8, and one that says nothing.
const FILES: [&[u8]; 4] = [b"import json\n", b"import (\n", b"import caf\xe9\n", b""];

/// Returns the facts of each of [`FILES`] that `order` names, read afresh.
fn read_in(order: &[usize]) -> Vec<(usize, Facts)> {
    order
        .iter()
        .filter_map(|&at| Some((at, extracted(FILES.get(at)?))))
        .collect()
}

/// Facts are pure: the same bytes give the same facts on every reading, in any order of files.
///
/// Scenario: four files are read in their order, in the reverse order, and interleaved with a second reading of each. The extractor is given each file's bytes and nothing else: no path, no name and no setting, so two paths that hold the same bytes are one input.
///
/// Expected behavior:
/// - every reading of a file gives the facts that its first reading gave;
/// - the facts of the four files differ, each from each.
#[test]
fn facts_are_pure_the_same_bytes_give_the_same_facts_in_any_order() {
    let forward = read_in(&[0, 1, 2, 3]);

    let backward = read_in(&[3, 2, 1, 0]);
    let interleaved = read_in(&[2, 0, 2, 3, 1, 0, 3, 1]);

    for (at, facts) in backward.iter().chain(&interleaved) {
        assert_eq!(facts, &forward[*at].1, "file {at}");
    }
    for (one, two) in [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)] {
        assert_ne!(forward[one].1, forward[two].1, "files {one} and {two}");
    }
}

/// The facts state the extractor's version and the content id of the bytes that were read, whatever their parse status.
///
/// Scenario: the same four files are read, and the extractor's version is asked.
///
/// Expected behavior:
/// - the extractor is version 16, and every file's facts state it;
/// - each file's content id is the SHA-256 of its bytes: for `import json` and a line feed, the digest `261a9112…07dfc` that `shasum` gives, written whole below.
#[test]
fn the_facts_state_the_extractor_and_the_content_id_of_the_bytes_read() {
    let read = FILES.map(extracted);

    assert_eq!(EXTRACTOR, Extractor::new(18));
    for (facts, file) in read.iter().zip(FILES) {
        assert_eq!(facts.header.extractor, EXTRACTOR, "{file:?}");
        assert_eq!(facts.header.content, ContentId::of(file), "{file:?}");
    }
    assert_eq!(
        read[0].header.content.to_string(),
        "261a9112a2918e2aba03e19a2f221a027ab4b6f9e946a6c39814f54e18e07dfc"
    );
}
